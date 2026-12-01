//! The integrator: Rubi's rules on a many-to-one matcher, reduced depth first.
//!
//! `Int[f, x]` is converted to an omnimatch subject and matched against every
//! rule at once. The matches are tried in Rubi's priority order (the load
//! order of `Rubi.m`, then the rule number). A replacement evaluates eagerly,
//! as in Mathematica: an `Int[...]` on a right-hand side integrates at once
//! (through [`int`]), so a rule's result is final when its replacement
//! returns.
//!
//! As in the Python port, the search is a depth-first one with two
//! safeguards: a rule whose reduction re-enters an integrand already on the
//! current path fails with [`RubiError::Cycle`] (some Rubi rules are mutually
//! inverse), and a clean antiderivative (no `Int`, no `Unintegrable`) is
//! preferred over a residual one whichever rule comes first. A step budget
//! stops a run that does not converge.

use std::cell::RefCell;
use std::collections::HashMap;

use omnimatch::ManyToOneMatcher;
use std::ops::ControlFlow;
use sympy_extras_core::core::basic::{Basic, Head};
use sympy_extras_core::core::mul::mul;
use sympy_extras_core::core::symbol::Dummy;

use crate::error::{RubiError, R};
use crate::expr::{apply_undefined, from_replacement, sym, to_expr, undefined_name};
use crate::rule::{Binds, Rule};

/// The longest sum offered to the matcher as a whole (longer ones are
/// integrated term by term).
pub const MAX_SUM_TERMS: usize = 6;

/// A set of rules and its many-to-one matcher.
pub struct RuleSet {
    rules: Vec<&'static Rule>,
    matcher: ManyToOneMatcher<usize>,
}

impl RuleSet {
    /// The rule set of the given rules, in priority order; as Mathematica
    /// orders its definitions by specificity, the catch-all rules
    /// (`Int[u_, x_Symbol] := ...`, e.g. the `DeactivateTrig` dispatch) go after
    /// every other one, in their own order.
    pub fn new(rules: Vec<&'static Rule>) -> RuleSet {
        // Except `Int[u_, x] := IntSum[u, x] /; SumQ[u]` (1.4.1 rule 7): Rubi
        // integrates an expanded sum term by term before the rules that factor
        // a power of x out of it (1.4.1 rules 24-27, whose `EqQ[u, 1]` reads
        // an unbound `u` and so does not stop them on a sum); the test suite's
        // step counts show it
        let catch_all = |r: &&'static Rule| {
            let p = (r.pattern)();
            let sum_rule = r.module == "1.4.1 Algebraic function simplification" && r.number == 7;
            !sum_rule && p.operands().first().is_some_and(|f| f.is_wildcard())
        };
        let (general, specific): (Vec<&'static Rule>, Vec<&'static Rule>) = rules.into_iter().partition(catch_all);
        let rules: Vec<&'static Rule> = specific.into_iter().chain(general).collect();
        let mut matcher = ManyToOneMatcher::new();
        for (index, rule) in rules.iter().enumerate() {
            matcher.add_with_label(rule.omnimatch_pattern(), index);
        }
        RuleSet { rules, matcher }
    }

    /// The rules of `rules` from the modules whose name starts with one of
    /// `prefixes` (all of them for an empty list).
    pub fn of_modules(rules: Vec<&'static Rule>, prefixes: &[&str]) -> RuleSet {
        let rules = rules
            .into_iter()
            .filter(|r| prefixes.is_empty() || prefixes.iter().any(|p| r.module.starts_with(p)))
            .collect();
        RuleSet::new(rules)
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}

/// A rule set kept for the rest of the thread (leaked once).
pub fn leak(rules: RuleSet) -> &'static RuleSet {
    Box::leak(Box::new(rules))
}

/// What happened to a rule tried on an integrand (see [`Step`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Accepted,
    AcceptedFallback,
    Candidate,
    Rejected(String),
}

/// One rule tried during a run.
#[derive(Debug, Clone)]
pub struct Step {
    pub depth: usize,
    pub integrand: Basic,
    pub rule: String,
    pub status: Status,
}

struct State {
    rules: &'static RuleSet,
    path: Vec<Basic>,
    steps: usize,
    budget: usize,
    memo: HashMap<Basic, Basic>,
    trace: Option<Vec<Step>>,
    backtrack: bool,
    /// Cycles cut so far: a result computed while none was cut does not
    /// depend on the path, so it is memoized even when not clean.
    cycles: usize,
}

thread_local! {
    static STATE: RefCell<Vec<State>> = const { RefCell::new(Vec::new()) };
}

/// The canonical integration variable of the rules.
pub fn x_symbol() -> Basic {
    sym("x")
}

/// `Int[f, x]`, unevaluated.
pub fn int_node(f: &Basic, x: &Basic) -> Basic {
    apply_undefined("Int", vec![f.clone(), x.clone()])
}

/// True if `e` is a finished antiderivative: no `Int`, no give-up marker, no
/// `zoo`/`nan`.
pub fn is_clean(e: &Basic) -> bool {
    match e.head() {
        Head::ComplexInfinity | Head::NaN => false,
        Head::Undefined(_) if matches!(undefined_name(e), Some("Int" | "Unintegrable" | "CannotIntegrate")) => false,
        _ => e.args().iter().all(is_clean),
    }
}

/// Options of a run of [`rubi_integrate_with`].
pub struct Options {
    pub rules: &'static RuleSet,
    pub budget: usize,
    pub trace: bool,
    /// Seconds for the whole run (cooperative: sympy-extras-core's
    /// `timeout`, checked at every reduction step and in its long loops);
    /// exceeding it is [`RubiError::Budget`].
    pub time_limit: Option<f64>,
    /// `true` (the default): when the result of the first applicable rule
    /// still has an unevaluated `Int`, the later matching rules are tried
    /// too, and a clean result is preferred (a search that can grow
    /// exponentially with the depth). `false` is Rubi's semantics: the first
    /// rule, in priority order, whose conditions hold is applied and its
    /// result kept. Backtracking scores higher while utilities are missing
    /// (35.4% vs 33.0% on the 2026-11-24 scorecard).
    pub backtrack: bool,
}

impl Options {
    /// The options of a run with `rules` (budget 50 000 steps, no trace).
    pub fn new(rules: &'static RuleSet) -> Options {
        Options { rules, budget: 50_000, trace: false, time_limit: None, backtrack: true }
    }
}

/// The antiderivative of `f` with respect to the symbol `x` by the rules of
/// `options`, `Int(f, x)` (unevaluated) when they do not integrate it; also
/// returns the trace when asked for.
pub fn rubi_integrate_with(f: &Basic, x: &Basic, options: Options) -> R<(Basic, Vec<Step>)> {
    crate::rule::constraint_cache::clear();
    let xc = x_symbol();
    // rename the variable to the rules' `x` (an `x` already in `f` goes to a dummy)
    let (f, back): (Basic, Option<(Basic, Basic)>) = if *x == xc {
        (f.clone(), None)
    } else {
        let dummy = Dummy::new("x", &[]).0;
        let f = subs1(&subs1(f, &xc, &dummy)?, x, &xc)?;
        (f, Some((x.clone(), dummy)))
    };
    // Rubi's semantics (the first applicable rule) first: it is fast and
    // usually right; backtracking (a search that can grow exponentially)
    // only when its result is not clean, in what is left of the time (the
    // first run gets half of it)
    let started = std::time::Instant::now();
    // backtracking from the start unless RUBI_FIRST_RULE_FIRST=1 (Rubi's
    // semantics first, then backtracking: 24 fewer correct of 704 on the
    // 2026-11-30 A/B scorecard, the backtracking left with half of the time)
    static FIRST: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if options.backtrack && !*FIRST.get_or_init(|| std::env::var("RUBI_FIRST_RULE_FIRST").is_ok()) {
        let (result, trace) = run_once(&f, &xc, &options, true, options.time_limit);
        let result = result?;
        let result = match back {
            None => result,
            Some((x, dummy)) => subs1(&subs1(&result, &xc, &x)?, &dummy, &xc)?,
        };
        return Ok((result, trace));
    }
    let first_limit = if options.backtrack { options.time_limit.map(|t| t / 2.0) } else { options.time_limit };
    let first = run_once(&f, &xc, &options, false, first_limit);
    let (result, trace) = match first {
        (Ok(r), t) if !options.backtrack || is_clean(&r) => (Ok(r), t),
        (first_result, first_trace) => {
            let rest = options.time_limit.map(|t| (t - started.elapsed().as_secs_f64()).max(0.0));
            match run_once(&f, &xc, &options, true, rest) {
                (Ok(r), t) if is_clean(&r) => (Ok(r), t),
                _ if first_result.is_ok() => (first_result, first_trace),
                second => second,
            }
        }
    };
    let result = result?;
    let result = match back {
        None => result,
        Some((x, dummy)) => subs1(&subs1(&result, &xc, &x)?, &dummy, &xc)?,
    };
    Ok((result, trace))
}

/// One run of the rules on `f` (already in the rules' `x`).
fn run_once(f: &Basic, xc: &Basic, options: &Options, backtrack: bool, time_limit: Option<f64>) -> (R<Basic>, Vec<Step>) {
    let state = State {
        rules: options.rules,
        path: Vec::new(),
        steps: 0,
        budget: options.budget,
        memo: HashMap::new(),
        trace: if options.trace { Some(Vec::new()) } else { None },
        backtrack,
        cycles: 0,
    };
    STATE.with(|s| s.borrow_mut().push(state));
    let mut outcome: Option<R<Basic>> = None;
    let timed = sympy_extras_core::timeout::attempt_within(time_limit, || {
        outcome = Some(int(f, xc));
        Ok(())
    });
    let result = match (timed, outcome) {
        (Ok(Some(())), Some(r)) => r,
        _ => Err(RubiError::Budget),
    };
    let state = STATE.with(|s| s.borrow_mut().pop()).expect("integration state");
    (result, state.trace.unwrap_or_default())
}

fn subs1(e: &Basic, old: &Basic, new: &Basic) -> R<Basic> {
    Ok(sympy_extras_core::core::subs::subs(e, old, new)?)
}

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> T {
    STATE.with(|s| {
        let mut stack = s.borrow_mut();
        let state = stack.last_mut().expect("Int evaluated outside rubi_integrate");
        f(state)
    })
}

/// `RUBI_TRACE_LIVE=1`: print each step as it happens (a run that exhausts
/// its budget returns no trace).
fn live_trace() -> bool {
    static LIVE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *LIVE.get_or_init(|| std::env::var("RUBI_TRACE_LIVE").is_ok())
}

fn record(state: &mut State, integrand: &Basic, rule: String, status: Status) {
    let depth = state.path.len();
    if let Some(trace) = state.trace.as_mut() {
        if live_trace() {
            eprintln!("{}{:?} {} on {}", "  ".repeat(depth), status, rule, sympy_extras_core::core::printing::sstr(integrand));
        }
        trace.push(Step { depth, integrand: integrand.clone(), rule, status });
    }
}

/// `Int[f, x]`: the integral of `f` by the rules, `Int(f, x)` unevaluated when
/// no rule integrates it. Called by the right-hand sides of the rules.
pub fn int(f: &Basic, x: &Basic) -> R<Basic> {
    if *x != x_symbol() {
        // Rubi rules always integrate in their own `x`
        return Err(RubiError::Unsupported(format!("Int in the variable {x:?}")));
    }
    if !f.has(x) {
        return Ok(mul(&[f.clone(), x.clone()])?);
    }
    if let Some(done) = with_state(|s| s.memo.get(f).cloned()) {
        return Ok(done);
    }
    if with_state(|s| s.path.contains(f)) {
        with_state(|s| s.cycles += 1);
        return Err(RubiError::Cycle);
    }
    let over = with_state(|s| {
        s.steps += 1;
        s.steps > s.budget
    });
    if over || sympy_extras_core::timeout::check().is_err() {
        return Err(RubiError::Budget);
    }

    // constant factors out first (as the Python port's preprocessing)
    if f.is_mul() {
        let (free, dep): (Vec<Basic>, Vec<Basic>) = f.args().iter().cloned().partition(|a| !a.has(x));
        if !free.is_empty() {
            let core = mul(&dep)?;
            let r = int(&core, x)?;
            return Ok(mul(&[mul(&free)?, r])?);
        }
    }

    // a long sum goes term by term at once: Rubi's rules for sums (product
    // rule, quotient rule, ...) only fit a few terms, and matching a sum of
    // hundreds of terms (an expanded polynomial) against the commutative
    // patterns enumerates combinatorially many matchings
    if f.is_add() && f.args().len() > MAX_SUM_TERMS {
        let terms: Vec<Basic> = f.args().iter().map(|t| int(t, x)).collect::<R<_>>()?;
        return Ok(sympy_extras_core::core::add::add(&terms)?);
    }

    let cycles_before = with_state(|s| s.cycles);
    with_state(|s| s.path.push(f.clone()));
    let result = reduce(f, x);
    with_state(|s| s.path.pop());
    let mut result = result?;

    // a sum the rules do not integrate as a whole goes term by term
    if !is_clean(&result) && f.is_add() {
        let terms: Vec<Basic> = f.args().iter().map(|t| int(t, x)).collect::<R<_>>()?;
        let split = sympy_extras_core::core::add::add(&terms)?;
        if is_clean(&split) || undefined_name(&result) == Some("Int") {
            result = split;
        }
    }
    // an unclean result is memoized too when no cycle was cut while
    // computing it (backtracking would otherwise recompute it on every path)
    if is_clean(&result) || with_state(|s| s.cycles == cycles_before) {
        with_state(|s| s.memo.insert(f.clone(), result.clone()));
    }
    Ok(result)
}

/// Try the matching rules on `Int[f, x]`, in priority order.
fn reduce(f: &Basic, x: &Basic) -> R<Basic> {
    let unevaluated = int_node(f, x);
    let subject = match to_expr(&unevaluated) {
        Ok(s) => s,
        Err(_) => return Ok(unevaluated),
    };
    let rules: &'static RuleSet = with_state(|s| s.rules);
    let started = profile::enabled().then(std::time::Instant::now);
    // the substitutions become `Basic` bindings only when their rule is
    // tried: usually the first match (in priority order) is the result
    let mut matches: Vec<(usize, omnimatch::Substitution)> = Vec::new();
    let _ = rules.matcher.for_each_match(&subject, &mut |&index, subst| {
        matches.push((index, subst));
        ControlFlow::Continue(())
    });
    rules.matcher.clear();
    matches.sort_by_key(|(index, _)| *index);
    if let Some(t) = started {
        profile::add_match(t.elapsed(), matches.len());
    }

    let mut fallback: Option<(Basic, String)> = None;
    for (index, subst) in matches {
        let converted = profile::enabled().then(std::time::Instant::now);
        let mut binds = Binds::default();
        let mut ok = true;
        for (name, value) in subst.iter() {
            match from_replacement(value) {
                Ok(v) => {
                    binds.0.insert(name.clone(), v);
                }
                Err(_) => {
                    ok = false;
                    break;
                }
            }
        }
        if let Some(t) = converted {
            profile::add_convert(t.elapsed());
        }
        if !ok {
            continue;
        }
        let rule = rules.rules[index];
        let applied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (rule.replacement)(&binds)))
            .unwrap_or_else(|_| Err(RubiError::Type(format!("panic in {}", rule.label()))));
        match applied {
            Ok(r) if is_clean(&r) => {
                with_state(|s| record(s, f, rule.label(), Status::Accepted));
                return Ok(r);
            }
            Ok(r) if !with_state(|s| s.backtrack) => {
                // Rubi: the first applicable rule wins, clean or not
                with_state(|s| record(s, f, rule.label(), Status::Accepted));
                return Ok(r);
            }
            Ok(r) => {
                with_state(|s| record(s, f, rule.label(), Status::Candidate));
                if fallback.is_none() {
                    fallback = Some((r, rule.label()));
                }
            }
            Err(RubiError::Budget) => return Err(RubiError::Budget),
            Err(e) => with_state(|s| record(s, f, rule.label(), Status::Rejected(e.to_string()))),
        }
    }
    match fallback {
        Some((r, label)) => {
            with_state(|s| record(s, f, label, Status::AcceptedFallback));
            Ok(r)
        }
        None => Ok(unevaluated),
    }
}

/// Opt-in counters of the time spent finding the matching rules (set
/// `RUBI_PROFILE` in the environment): matching does not recurse into
/// `Int`, so its total is exclusive of the rule bodies.
pub mod profile {
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::Duration;

    static MATCH_NS: AtomicU64 = AtomicU64::new(0);
    static CALLS: AtomicU64 = AtomicU64::new(0);
    static MATCHES: AtomicU64 = AtomicU64::new(0);
    static CONVERT_NS: AtomicU64 = AtomicU64::new(0);

    pub fn enabled() -> bool {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var("RUBI_PROFILE").is_ok())
    }

    pub(crate) fn add_match(t: Duration, n: usize) {
        MATCH_NS.fetch_add(t.as_nanos() as u64, Ordering::Relaxed);
        CALLS.fetch_add(1, Ordering::Relaxed);
        MATCHES.fetch_add(n as u64, Ordering::Relaxed);
    }

    static CONSTRAINT_NS: AtomicU64 = AtomicU64::new(0);
    static CONSTRAINTS: AtomicU64 = AtomicU64::new(0);
    static CACHED: AtomicU64 = AtomicU64::new(0);

    /// A constraint check of the matcher (`cached`: its value was known).
    pub(crate) fn add_constraint(t: Duration, cached: bool) {
        CONSTRAINT_NS.fetch_add(t.as_nanos() as u64, Ordering::Relaxed);
        CONSTRAINTS.fetch_add(1, Ordering::Relaxed);
        if cached {
            CACHED.fetch_add(1, Ordering::Relaxed);
        }
    }

    thread_local! {
        static BY_RULE: std::cell::RefCell<std::collections::HashMap<String, (Duration, u64)>> = Default::default();
    }

    /// The time of a computed (not cached) constraint check of a rule.
    pub(crate) fn add_rule_check(label: &str, t: Duration) {
        BY_RULE.with(|m| {
            let mut m = m.borrow_mut();
            let e = m.entry(label.to_string()).or_default();
            e.0 += t;
            e.1 += 1;
        });
    }

    /// The `n` rules whose computed constraint checks took longest:
    /// `(rule, time, checks)`.
    pub fn slowest_rules(n: usize) -> Vec<(String, Duration, u64)> {
        let mut v: Vec<(String, Duration, u64)> =
            BY_RULE.with(|m| m.borrow().iter().map(|(k, (t, c))| (k.clone(), *t, *c)).collect());
        v.sort_by(|a, b| b.1.cmp(&a.1));
        v.truncate(n);
        v
    }

    /// `(time in constraint checks, checks, of which cached)` so far.
    pub fn constraint_totals() -> (Duration, u64, u64) {
        (
            Duration::from_nanos(CONSTRAINT_NS.load(Ordering::Relaxed)),
            CONSTRAINTS.load(Ordering::Relaxed),
            CACHED.load(Ordering::Relaxed),
        )
    }

    pub(crate) fn add_convert(t: Duration) {
        CONVERT_NS.fetch_add(t.as_nanos() as u64, Ordering::Relaxed);
    }

    /// `(time in the matcher, reduce calls, matches found, time converting
    /// the tried matches to Basic)` so far.
    pub fn totals() -> (Duration, u64, u64, Duration) {
        (
            Duration::from_nanos(MATCH_NS.load(Ordering::Relaxed)),
            CALLS.load(Ordering::Relaxed),
            MATCHES.load(Ordering::Relaxed),
            Duration::from_nanos(CONVERT_NS.load(Ordering::Relaxed)),
        )
    }
}
