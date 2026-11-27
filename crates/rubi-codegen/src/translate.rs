//! Translation of one Rubi rule (`SetDelayed[Int[pattern, x_Symbol], rhs]`)
//! into Rust source.
//!
//! * The pattern becomes calls of `pat::*` (omnimatch builders). `x_` is the
//!   fixed `x`; `b_.` takes the default of its context (`0` in `Plus`, `1` in
//!   `Times` and in an exponent); `n_Integer`-style head tests become
//!   constraints; `F_[...]` becomes a wildcard head.
//! * The condition (`/;`) at the top of the right-hand side is split into its
//!   `And` conjuncts, each a `RuleConstraint` reading only the pattern
//!   variables it mentions, so the many-to-one matcher prunes with them.
//! * The right-hand side becomes a Rust expression of type `Basic`: every
//!   value is a `Basic` (booleans are `True`/`False`, lists are `Tuple`s);
//!   `With` is a block of `let`s, a nested `Condition` an early
//!   `Err(ConditionFailed)`, `And`/`Or`/`If` short-circuit as in Mathematica,
//!   a utility function `FooBarQ[...]` is a call of `u::foo_bar_q(&[...])?`.
//!
//! A rule that needs something not handled yet is skipped, with the reason;
//! the reasons are collected into the report.

use std::collections::{BTreeSet, HashSet};

use crate::fullform::FF;

/// The context of a translation: the utility functions that exist in
/// `rubi-core/src/utils` (by their Rust name).
pub struct Context {
    pub utils: HashSet<String>,
    /// The constraint functions of the current module, by their code: rules
    /// with the same condition share one function, so their constraints are
    /// the same omnimatch constraint (and share automaton states).
    pub shared: std::cell::RefCell<std::collections::HashMap<String, String>>,
}

impl Context {
    /// The name of the constraint function with `body` (`(b: &Binds) ->
    /// R<bool> { ... }`), and its definition when it is new in the module.
    fn constraint_fn(&self, body: String, added: &mut Vec<String>) -> (String, Option<String>) {
        let mut shared = self.shared.borrow_mut();
        if let Some(name) = shared.get(&body) {
            return (name.clone(), None);
        }
        let name = format!("c{}", shared.len() + 1);
        let item = format!("fn {name}{body}\n");
        shared.insert(body.clone(), name.clone());
        added.push(body);
        (name, Some(item))
    }
}

/// Forgets the constraint functions a rule added unless the rule is
/// translated (a skipped rule's items are not written).
struct Added<'a> {
    ctx: &'a Context,
    keys: Vec<String>,
    keep: bool,
}

impl Drop for Added<'_> {
    fn drop(&mut self) {
        if !self.keep {
            let mut shared = self.ctx.shared.borrow_mut();
            for k in &self.keys {
                shared.remove(k);
            }
        }
    }
}

/// A rule translated to Rust.
pub struct RustRule {
    /// Items (fns) of the rule.
    pub items: String,
    /// The `Rule { ... }` initializer.
    pub entry: String,
}

/// Why a rule could not be translated.
#[derive(Debug, Clone)]
pub enum Skip {
    NotIntRule,
    /// A utility function not ported yet (its Mathematica name).
    Missing(String),
    /// A form the translator does not handle yet.
    Form(String),
}

/// The Mathematica names of the active functions (`rubi_core::expr::FUNCTION_NAMES`).
pub const ACTIVE: &[&str] = &[
    "Log", "Sin", "Cos", "Tan", "Cot", "Sec", "Csc", "Sinh", "Cosh", "Tanh", "Coth", "Sech", "Csch", "ArcSin",
    "ArcCos", "ArcTan", "ArcCot", "ArcSec", "ArcCsc", "ArcSinh", "ArcCosh", "ArcTanh", "ArcCoth", "ArcSech",
    "ArcCsch", "Abs", "Sign", "Re", "Im", "Floor", "Ceiling", "Factorial", "Binomial", "Gamma", "LogGamma",
    "PolyGamma", "Erf", "Erfc", "Erfi", "FresnelS", "FresnelC", "ExpIntegralEi", "ExpIntegralE", "SinIntegral",
    "CosIntegral", "SinhIntegral", "CoshIntegral", "LogIntegral", "ProductLog", "PolyLog", "Zeta", "BesselJ",
    "BesselY", "BesselI", "BesselK", "EllipticF", "EllipticE", "EllipticPi", "AppellF1",
];

/// Rubi's inert trig functions (lowercase heads).
pub const INERT: &[&str] = &["sin", "cos", "tan", "cot", "sec", "csc"];

const RUST_KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
    "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super",
    "trait", "true", "type", "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become", "box",
    "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
];

/// The Rust name of a Mathematica function: `FreeQ` is `free_q`, `IGtQ` is
/// `i_gt_q`, `Mod` is `mod_`.
pub fn snake(name: &str) -> String {
    let chars: Vec<char> = name.trim_start_matches('$').chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c.is_uppercase() {
            let prev = if i > 0 { Some(chars[i - 1]) } else { None };
            let next = chars.get(i + 1).copied();
            let boundary = match prev {
                None => false,
                Some(p) => p.is_lowercase() || p.is_ascii_digit() || (p.is_uppercase() && next.is_some_and(|n| n.is_lowercase())),
            };
            if boundary {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        } else {
            out.push(c);
        }
    }
    if RUST_KEYWORDS.contains(&out.as_str()) {
        out.push('_');
    }
    out
}

/// The Rust variable of a Mathematica symbol.
/// The symbol of a name local to the rules (a `Module` local, a `Sum` index,
/// a free lowercase symbol). Mathematica keeps these in the ``Rubi` `` context,
/// so they never meet the user's symbols; here they get a leading `_`
/// (`Sum[..., {i, ...}]` would otherwise replace a user's `i` by the index).
fn rubi_symbol(name: &str) -> String {
    if name.starts_with(|c: char| c.is_ascii_lowercase()) {
        format!("sym({:?})", format!("_{name}"))
    } else {
        format!("sym({name:?})")
    }
}

fn var(name: &str) -> String {
    format!("v_{}", name.replace('$', "S_"))
}

fn is_integer(a: &str) -> bool {
    let digits = a.strip_prefix('-').unwrap_or(a);
    !digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit())
}

fn int_literal(a: &str) -> String {
    match a.parse::<i64>() {
        Ok(n) => format!("int({n})"),
        Err(_) => format!("big({a:?})"),
    }
}

// ─── patterns ───────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum Ctx {
    Plus,
    Times,
    Exponent,
    Other,
}

struct PatternInfo {
    /// The pattern variables (excluding `x`).
    vars: BTreeSet<String>,
    /// Head tests (`n_Integer`): (variable, head).
    head_tests: Vec<(String, String)>,
    /// Variables bound to a head (`F_[...]`).
    head_vars: BTreeSet<String>,
    /// Symbols bound outside the pattern (in a `MatchQ`: the rule's pattern
    /// variables and `With` locals), matched as the literal values.
    outer: HashSet<String>,
}

/// The value `(numerator, denominator)` (in lowest terms, denominator > 0)
/// of a numeric literal as the held FullForm writes it: an integer,
/// `Times[3, Power[2, -1]]`, `Power[4, -1]`, `Rational[p, q]`.
fn numeric_value(e: &FF) -> Option<(i128, i128)> {
    fn gcd(a: i128, b: i128) -> i128 {
        if b == 0 { a.abs() } else { gcd(b, a % b) }
    }
    fn norm(n: i128, d: i128) -> Option<(i128, i128)> {
        if d == 0 {
            return None;
        }
        let g = gcd(n, d).max(1);
        let s = if d < 0 { -1 } else { 1 };
        Some((s * n / g, s * d / g))
    }
    match e {
        FF::Atom(a) if is_integer(a) => a.parse::<i128>().ok().map(|n| (n, 1)),
        FF::Atom(_) | FF::Str(_) => None,
        FF::Node(_, args) => match e.head_name()? {
            "Rational" if args.len() == 2 => {
                let (p, _) = numeric_value(&args[0])?;
                let (q, _) = numeric_value(&args[1])?;
                norm(p, q)
            }
            "Times" => args.iter().try_fold((1i128, 1i128), |(n, d), a| {
                let (p, q) = numeric_value(a)?;
                norm(n.checked_mul(p)?, d.checked_mul(q)?)
            }),
            "Power" if args.len() == 2 => {
                let (b, bd) = numeric_value(&args[0])?;
                let (k, 1) = numeric_value(&args[1])? else { return None };
                let k32 = u32::try_from(k.unsigned_abs()).ok().filter(|&k| k <= 64)?;
                let (n, d) = (b.checked_pow(k32)?, bd.checked_pow(k32)?);
                if k >= 0 { norm(n, d) } else { norm(d, n) }
            }
            _ => None,
        },
    }
}

/// The pattern literal of the number `n/d`.
fn number_pattern(n: i128, d: i128) -> String {
    if d == 1 {
        match i64::try_from(n) {
            Ok(n) => format!("pat::int({n})"),
            Err(_) => format!("pat::lit(big({:?}))", n.to_string()),
        }
    } else {
        format!("pat::lit(rat(int({n}), int({d})).expect(\"rational\"))")
    }
}

/// Mathematica's evaluation of `Power[Power[u, r], k]` (or `Power[Sqrt[u], k]`)
/// with a rational `r` and an integer `k`: `Power[u, r*k]`, the form a subject
/// has (`1/Sqrt[u]` is `u^(-1/2)`). The rules are written held, unevaluated.
fn fold_power(p: &FF) -> Option<FF> {
    let FF::Node(head, args) = p else { return None };
    if !p.is("Power") || args.len() != 2 {
        return None;
    }
    let (k, 1) = numeric_value(&args[1])? else { return None };
    let inner = &args[0];
    let (u, (rn, rd)) = match inner.head_name()? {
        "Sqrt" if inner.args().len() == 1 => (&inner.args()[0], (1, 2)),
        "Power" if inner.args().len() == 2 => (&inner.args()[0], numeric_value(&inner.args()[1])?),
        _ => return None,
    };
    let (en, ed) = numeric_value(&FF::Node(
        Box::new(FF::Atom("Rational".into())),
        vec![FF::Atom(k.checked_mul(rn)?.to_string()), FF::Atom(rd.to_string())],
    ))?;
    let exponent = if (en, ed) == (1, 1) {
        return Some(u.clone());
    } else if ed == 1 {
        FF::Atom(en.to_string())
    } else {
        FF::Node(Box::new(FF::Atom("Rational".into())), vec![FF::Atom(en.to_string()), FF::Atom(ed.to_string())])
    };
    Some(FF::Node(head.clone(), vec![u.clone(), exponent]))
}

/// The evaluation Mathematica gives a held pattern before matching: an
/// integer power of a product is the product of the powers
/// (`1/(Sqrt[u]*Sqrt[v])` is `u^(-1/2)*v^(-1/2)`), an integer power of a
/// rational power folds ([`fold_power`]), and nested sums and products
/// flatten. A subject always has that form.
fn evaluate_held(p: &FF) -> FF {
    let FF::Node(head, args) = p else { return p.clone() };
    if matches!(p.head_name(), Some("Pattern" | "Optional" | "Blank" | "Condition" | "PatternTest")) {
        return p.clone();
    }
    let args: Vec<FF> = args.iter().map(evaluate_held).collect();
    let name = p.head_name();
    if name == Some("Power") && args.len() == 2 && args[0].is("Times") {
        if let Some((_, 1)) = numeric_value(&args[1]) {
            let factors = args[0].args().iter().map(|f| FF::Node(head.clone(), vec![f.clone(), args[1].clone()])).collect();
            return evaluate_held(&FF::Node(Box::new(FF::Atom("Times".into())), factors));
        }
    }
    if let Some(flat @ ("Times" | "Plus")) = name {
        if args.iter().any(|a| a.is(flat)) {
            let ops = args.into_iter().flat_map(|a| if a.is(flat) { a.args().to_vec() } else { vec![a] }).collect();
            return FF::Node(head.clone(), ops);
        }
    }
    let node = FF::Node(head.clone(), args);
    fold_power(&node).map(|f| evaluate_held(&f)).unwrap_or(node)
}

fn pattern_code(p: &FF, ctx: Ctx, info: &mut PatternInfo) -> Result<String, Skip> {
    if let FF::Node(..) = p {
        if let Some((n, d)) = numeric_value(p) {
            return Ok(number_pattern(n, d));
        }
        let evaluated = evaluate_held(p);
        if evaluated != *p {
            return pattern_code(&evaluated, ctx, info);
        }
    }
    match p {
        FF::Atom(a) if is_integer(a) => match a.parse::<i64>() {
            Ok(n) => Ok(format!("pat::int({n})")),
            Err(_) => Ok(format!("pat::lit(big({a:?}))")),
        },
        FF::Atom(a) => Ok(match a.as_str() {
            "x" => "pat::x()".into(),
            "E" | "Pi" | "I" => format!("pat::lit({})", constant(a).expect("constant")),
            _ if info.outer.contains(a.as_str()) => format!("pat::lit({}.clone())", var(a)),
            _ if a.contains('.') => return Err(Skip::Form("real number in pattern".into())),
            _ => format!("pat::symbol({a:?})"),
        }),
        FF::Str(_) => Err(Skip::Form("string in pattern".into())),
        FF::Node(head, args) => {
            // Derivative[n][f][x]: the bridge's Derivative[n, f, x]
            if let Some((n, f, y)) = derivative_parts(p) {
                let ops = [pattern_code(n, Ctx::Other, info)?, pattern_code(f, Ctx::Other, info)?, pattern_code(y, Ctx::Other, info)?];
                return Ok(format!("pat::call(\"Derivative\", vec![{}])", ops.join(", ")));
            }
            if let FF::Node(..) = head.as_ref() {
                // F_[args]: a wildcard head
                if let Some(name) = head.pattern_name() {
                    if head.args().get(1).is_some_and(|b| b.is("Blank") && b.args().is_empty()) {
                        info.head_vars.insert(name.to_string());
                        let ops = args.iter().map(|a| pattern_code(a, Ctx::Other, info)).collect::<Result<Vec<_>, _>>()?;
                        return Ok(format!("pat::wild_head({name:?}, vec![{}])", ops.join(", ")));
                    }
                }
                return Err(Skip::Form(format!("compound pattern head {head}")));
            }
            let name = p.head_name().expect("atomic head");
            match name {
                "Pattern" => {
                    let var_name = args[0].atom().ok_or_else(|| Skip::Form("pattern name".into()))?;
                    let blank = &args[1];
                    if !blank.is("Blank") {
                        return Err(Skip::Form(format!("pattern {p}")));
                    }
                    if var_name == "x" {
                        return Ok("pat::x()".into());
                    }
                    if let Some(h) = blank.args().first() {
                        let h = h.atom().ok_or_else(|| Skip::Form("blank head".into()))?;
                        info.head_tests.push((var_name.to_string(), h.to_string()));
                    }
                    info.vars.insert(var_name.to_string());
                    Ok(format!("pat::dot({var_name:?})"))
                }
                "Optional" => {
                    let inner = &args[0];
                    let var_name = inner.pattern_name().ok_or_else(|| Skip::Form(format!("optional {p}")))?;
                    if !inner.args()[1].is("Blank") {
                        return Err(Skip::Form(format!("optional {p}")));
                    }
                    if let Some(h) = inner.args()[1].args().first() {
                        let h = h.atom().ok_or_else(|| Skip::Form("blank head".into()))?;
                        info.head_tests.push((var_name.to_string(), h.to_string()));
                    }
                    let default = match args.get(1) {
                        Some(d) => pattern_code(d, Ctx::Other, info)?,
                        None => match ctx {
                            Ctx::Plus => "pat::int(0)".into(),
                            Ctx::Times | Ctx::Exponent => "pat::int(1)".into(),
                            Ctx::Other => return Err(Skip::Form(format!("optional without default: {p}"))),
                        },
                    };
                    info.vars.insert(var_name.to_string());
                    Ok(format!("pat::opt({var_name:?}, {default})"))
                }
                "Plus" | "Times" => {
                    let c = if name == "Plus" { Ctx::Plus } else { Ctx::Times };
                    let mut ops = Vec::new();
                    for a in args {
                        // `Complex[0, fz_]` (a factor `I*fz`, `fz` a real number): `I`
                        // and `fz` as two factors, `fz` defaulting to 1 (as `I` is
                        // `Complex[0, 1]`)
                        if c == Ctx::Times && a.is("Complex") && a.args().len() == 2 && a.args()[0].atom() == Some("0") {
                            if let Some(fz) = a.args()[1].pattern_name().filter(|_| a.args()[1].args()[1].is("Blank") && a.args()[1].args()[1].args().is_empty()) {
                                info.head_tests.push((fz.to_string(), "RealNumber".to_string()));
                                info.vars.insert(fz.to_string());
                                ops.push("pat::lit(i_())".to_string());
                                ops.push(format!("pat::opt({fz:?}, pat::int(1))"));
                                continue;
                            }
                        }
                        ops.push(pattern_code(a, c, info)?);
                    }
                    Ok(format!("pat::{}(vec![{}])", name.to_lowercase(), ops.join(", ")))
                }
                "Power" => {
                    let base = pattern_code(&args[0], Ctx::Other, info)?;
                    let exp = pattern_code(&args[1], Ctx::Exponent, info)?;
                    Ok(format!("pat::power({base}, {exp})"))
                }
                "Sqrt" => {
                    let base = pattern_code(&args[0], Ctx::Other, info)?;
                    Ok(format!("pat::power({base}, pat::lit(half()))"))
                }
                "Exp" => {
                    let e = pattern_code(&args[0], Ctx::Exponent, info)?;
                    Ok(format!("pat::power(pat::lit(e_()), {e})"))
                }
                "Complex" => {
                    let (re, im) = (args[0].atom().unwrap_or("?"), args[1].atom().unwrap_or("?"));
                    if !is_integer(re) || !is_integer(im) {
                        return Err(Skip::Form(format!("complex {p}")));
                    }
                    Ok(format!("pat::lit(complex({}, {}).expect(\"complex\"))", int_literal(re), int_literal(im)))
                }
                "Condition" | "PatternTest" | "Alternatives" | "Derivative" | "Rational" => {
                    Err(Skip::Form(format!("{name} in pattern")))
                }
                _ => {
                    let ops = args.iter().map(|a| pattern_code(a, Ctx::Other, info)).collect::<Result<Vec<_>, _>>()?;
                    Ok(format!("pat::call({name:?}, vec![{}])", ops.join(", ")))
                }
            }
        }
    }
}

/// `(n, f, x)` of `Derivative[n][f][x]`.
fn derivative_parts(e: &FF) -> Option<(&FF, &FF, &FF)> {
    let FF::Node(h1, xs) = e else { return None };
    let FF::Node(h2, fs) = h1.as_ref() else { return None };
    if !h2.is("Derivative") || h2.args().len() != 1 || fs.len() != 1 || xs.len() != 1 {
        return None;
    }
    Some((&h2.args()[0], &fs[0], &xs[0]))
}

/// The pattern in the form of an evaluated expression: the parser of the
/// Rubi sources leaves `1/x` as `Times[1, Power[x, -1]]`, and a literal `1`
/// factor would never match (`Times[u]` is `u`).
fn normalize_pattern(p: &FF) -> FF {
    match p {
        FF::Node(head, args) => {
            let args: Vec<FF> = args.iter().map(normalize_pattern).collect();
            if p.is("Times") {
                let kept: Vec<FF> = args.into_iter().filter(|a| a.atom() != Some("1")).collect();
                return match kept.len() {
                    0 => FF::Atom("1".into()),
                    1 => kept.into_iter().next().expect("one factor"),
                    _ => FF::Node(head.clone(), kept),
                };
            }
            FF::Node(Box::new(normalize_pattern(head)), args)
        }
        other => other.clone(),
    }
}

/// The Rust expression of a Mathematica constant, if `a` is one.
fn constant(a: &str) -> Option<String> {
    Some(
        match a {
            "E" => "e_()",
            "Pi" => "pi()",
            "I" => "i_()",
            "True" => "tru()",
            "False" => "fls()",
            "Null" => "null()",
            "Infinity" => "infinity()",
            "ComplexInfinity" => "complex_infinity()",
            "EulerGamma" => "euler_gamma()",
            _ => return None,
        }
        .to_string(),
    )
}

// ─── right-hand sides ───────────────────────────────────────────────────────

/// The symbols in scope while emitting an expression.
#[derive(Clone)]
struct Scope {
    /// Pattern variables and `With`/`Module` locals, bound to `v_name`.
    locals: HashSet<String>,
    /// Pattern variables bound to a head (`F` of `F_[...]`).
    heads: HashSet<String>,
}

struct Emitter<'a> {
    ctx: &'a Context,
}

impl Emitter<'_> {
    fn list(&self, args: &[FF], scope: &Scope) -> Result<String, Skip> {
        let items = args.iter().map(|a| self.emit(a, scope)).collect::<Result<Vec<_>, _>>()?;
        Ok(items.join(", "))
    }

    /// `e` in a boolean context, as a Rust `bool` (`And`/`Or`/`Not` stay
    /// Rust's short-circuiting operators, without a round trip through `Basic`).
    fn truth(&self, e: &FF, scope: &Scope) -> Result<String, Skip> {
        let n = e.args().len();
        match e.head_name() {
            Some("And") => {
                let parts = e.args().iter().map(|a| self.truth(a, scope)).collect::<Result<Vec<_>, _>>()?;
                Ok(format!("({})", parts.join(" && ")))
            }
            Some("Or") => {
                let parts = e.args().iter().map(|a| self.truth(a, scope)).collect::<Result<Vec<_>, _>>()?;
                Ok(format!("({})", parts.join(" || ")))
            }
            Some("Not") if n == 1 => Ok(format!("!{}", self.truth(&e.args()[0], scope)?)),
            _ => match e.atom() {
                Some("True") => Ok("true".into()),
                Some("False") => Ok("false".into()),
                _ => Ok(format!("truth(&{})", self.emit(e, scope)?)),
            },
        }
    }

    /// `With[{a = u, b = v}, body]` (`With` evaluates its values in the outer scope).
    fn with(&self, bindings: &FF, body: &FF, scope: &Scope, module: bool) -> Result<String, Skip> {
        if !bindings.is("List") {
            return Err(Skip::Form(format!("With bindings {bindings}")));
        }
        let mut inner = scope.clone();
        let mut lets = Vec::new();
        for b in bindings.args() {
            if b.is("Set") {
                let name = b.args()[0].atom().ok_or_else(|| Skip::Form(format!("With binding {b}")))?;
                let value = self.emit(&b.args()[1], scope)?;
                lets.push(format!("let {}{} = {value};", if module { "mut " } else { "" }, var(name)));
                inner.locals.insert(name.to_string());
            } else if let (true, Some(name)) = (module, b.atom()) {
                lets.push(format!("let mut {} = {};", var(name), rubi_symbol(name)));
                inner.locals.insert(name.to_string());
            } else {
                return Err(Skip::Form(format!("With binding {b}")));
            }
        }
        Ok(format!("{{ {} {} }}", lets.join(" "), self.emit(body, &inner)?))
    }

    /// `MatchQ[u, pattern]` / `MatchQ[u, pattern /; cond]`: the pattern's
    /// variables are local to it; the rule's own variables are literals.
    fn match_q(&self, subject: &FF, p: &FF, scope: &Scope) -> Result<String, Skip> {
        let (pattern, cond) = if p.is("Condition") && p.args().len() == 2 { (&p.args()[0], Some(&p.args()[1])) } else { (p, None) };
        let mut info = PatternInfo {
            vars: BTreeSet::new(),
            head_tests: Vec::new(),
            head_vars: BTreeSet::new(),
            outer: scope.locals.clone(),
        };
        let code = pattern_code(&normalize_pattern(pattern), Ctx::Other, &mut info)?;
        let mut inner = scope.clone();
        inner.locals.extend(info.vars.iter().cloned());
        inner.locals.extend(info.head_vars.iter().cloned());
        inner.heads.extend(info.head_vars.iter().cloned());
        let mut checks = Vec::new();
        for (v, h) in &info.head_tests {
            let check = match h.as_str() {
                "Symbol" => "symbol_q",
                "Integer" => "integer_q",
                "Rational" => "fraction_q",
                "RealNumber" => "rational_q",
                other => return Err(Skip::Form(format!("head test {other}"))),
            };
            checks.push(format!("truth(&u::{check}(&[{}.clone()])?)", var(v)));
        }
        if let Some(c) = cond {
            checks.push(self.truth(c, &inner)?);
        }
        if checks.is_empty() {
            checks.push("true".into());
        }
        let lets: String = info.vars.iter().chain(info.head_vars.iter()).map(|v| format!("let {} = b.get({v:?})?; ", var(v))).collect();
        Ok(format!(
            "match_q(&{}, || {code}, |b: &Binds| -> R<bool> {{ {lets}Ok({}) }})?",
            self.emit(subject, scope)?,
            checks.join(" && ")
        ))
    }

    fn emit(&self, e: &FF, scope: &Scope) -> Result<String, Skip> {
        match e {
            FF::Atom(a) if is_integer(a) => Ok(int_literal(a)),
            FF::Atom(a) if a.contains('.') => Err(Skip::Form("real number".into())),
            FF::Atom(a) => {
                if scope.locals.contains(a.as_str()) {
                    return Ok(format!("{}.clone()", var(a)));
                }
                if a == "x" {
                    return Ok("x()".into());
                }
                if let Some(c) = constant(a) {
                    return Ok(c);
                }
                // a bare head (`Sin` in `MemberQ[{Sin, Cos}, F]`) or a free symbol
                Ok(rubi_symbol(a))
            }
            FF::Str(s) => Ok(format!("string({s:?})")),
            FF::Node(head, args) => {
                if let Some((k, f, y)) = derivative_parts(e) {
                    return Ok(format!(
                        "build(\"Derivative\", vec![{}, {}, {}])?",
                        self.emit(k, scope)?,
                        self.emit(f, scope)?,
                        self.emit(y, scope)?
                    ));
                }
                let name = match head.as_ref() {
                    FF::Atom(name) => name.as_str(),
                    _ => return Err(Skip::Form(format!("compound head {head}"))),
                };
                let n = args.len();
                match name {
                    "Plus" => Ok(format!("plus(&[{}])?", self.list(args, scope)?)),
                    // `p/q` of integers, as the parser leaves it: a rational literal
                    "Times"
                        if n == 2
                            && args[0].atom().is_some_and(is_integer)
                            && args[1].is("Power")
                            && args[1].args()[0].atom().is_some_and(is_integer)
                            && args[1].args()[1].atom() == Some("-1") =>
                    {
                        Ok(format!("rat({}, {})?", int_literal(args[0].atom().unwrap()), int_literal(args[1].args()[0].atom().unwrap())))
                    }
                    "Times" => Ok(format!("times(&[{}])?", self.list(args, scope)?)),
                    "Power" if n == 2 => {
                        Ok(format!("power(&{}, &{})?", self.emit(&args[0], scope)?, self.emit(&args[1], scope)?))
                    }
                    "Sqrt" if n == 1 => Ok(format!("power(&{}, &half())?", self.emit(&args[0], scope)?)),
                    "Exp" if n == 1 => Ok(format!("power(&e_(), &{})?", self.emit(&args[0], scope)?)),
                    "List" => Ok(format!("list(vec![{}])", self.list(args, scope)?)),
                    "And" => {
                        let parts = args.iter().map(|a| self.truth(a, scope)).collect::<Result<Vec<_>, _>>()?;
                        Ok(format!("boolean({})", parts.join(" && ")))
                    }
                    "Or" => {
                        let parts = args.iter().map(|a| self.truth(a, scope)).collect::<Result<Vec<_>, _>>()?;
                        Ok(format!("boolean({})", parts.join(" || ")))
                    }
                    "Not" if n == 1 => Ok(format!("boolean(!{})", self.truth(&args[0], scope)?)),
                    "If" if n == 2 || n == 3 => {
                        let c = self.truth(&args[0], scope)?;
                        let a = self.emit(&args[1], scope)?;
                        let b = if n == 3 { self.emit(&args[2], scope)? } else { "null()".into() };
                        Ok(format!("(if {c} {{ {a} }} else {{ {b} }})"))
                    }
                    "Condition" if n == 2 => {
                        let c = self.truth(&args[1], scope)?;
                        let a = self.emit(&args[0], scope)?;
                        Ok(format!("{{ if !{c} {{ return Err(RubiError::ConditionFailed); }} {a} }}"))
                    }
                    "With" if n == 2 => self.with(&args[0], &args[1], scope, false),
                    "Module" if n == 2 => self.with(&args[0], &args[1], scope, true),
                    "Set" if n == 2 => {
                        let target = args[0].atom().ok_or_else(|| Skip::Form(format!("Set {e}")))?;
                        if !scope.locals.contains(target) {
                            return Err(Skip::Form(format!("Set of a non-local {target}")));
                        }
                        let v = var(target);
                        Ok(format!("{{ {v} = {}; {v}.clone() }}", self.emit(&args[1], scope)?))
                    }
                    "CompoundExpression" => {
                        let mut parts = Vec::new();
                        for (i, a) in args.iter().enumerate() {
                            let code = self.emit(a, scope)?;
                            if i + 1 < n {
                                parts.push(format!("let _ = {code};"));
                            } else {
                                parts.push(code);
                            }
                        }
                        Ok(format!("{{ {} }}", parts.join(" ")))
                    }
                    "Complex" if n == 2 => {
                        Ok(format!("complex({}, {})?", self.emit(&args[0], scope)?, self.emit(&args[1], scope)?))
                    }
                    "Int" => Ok(format!("u::int(&[{}])?", self.list(args, scope)?)),
                    "MatchQ" if n == 2 => self.match_q(&args[0], &args[1], scope),
                    "Sum" if n == 2 && args[1].is("List") && matches!(args[1].args().len(), 2 | 3) => {
                        let it = args[1].args();
                        let k = it[0].atom().ok_or_else(|| Skip::Form(format!("Sum index {e}")))?;
                        let (lo, hi) = if it.len() == 3 {
                            (self.emit(&it[1], scope)?, self.emit(&it[2], scope)?)
                        } else {
                            ("int(1)".to_string(), self.emit(&it[1], scope)?)
                        };
                        let mut inner = scope.clone();
                        inner.locals.insert(k.to_string());
                        let body = self.emit(&args[0], &inner)?;
                        // Sum binds k dynamically (as Block): a value computed
                        // earlier with the symbol k (a Module local) gets the index too
                        Ok(format!(
                            "sum_over(&{lo}, &{hi}, |{v}: Basic| -> R<Basic> {{ let index = {v}.clone(); replace_all(&{body}, vec![({s}, index)]) }})?",
                            v = var(k),
                            s = rubi_symbol(k)
                        ))
                    }
                    "ReplaceAll" if n == 2 => {
                        let rules: Vec<&FF> = if args[1].is("List") { args[1].args().iter().collect() } else { vec![&args[1]] };
                        let mut pairs = Vec::new();
                        for r in rules {
                            if !(r.is("Rule") || r.is("RuleDelayed")) || r.args().len() != 2 {
                                return Err(Skip::Form(format!("ReplaceAll rule {r}")));
                            }
                            pairs.push(format!("({}, {})", self.emit(&r.args()[0], scope)?, self.emit(&r.args()[1], scope)?));
                        }
                        Ok(format!("replace_all(&{}, vec![{}])?", self.emit(&args[0], scope)?, pairs.join(", ")))
                    }
                    "Pattern" | "Blank" | "Optional" | "Rule" | "RuleDelayed" | "ReplaceAll" | "Function" | "Slot"
                    | "Block" | "Do" | "For" | "While" | "Catch" | "Throw" | "Hold" | "HoldForm" => {
                        Err(Skip::Form(name.to_string()))
                    }
                    _ if scope.heads.contains(name) => {
                        Ok(format!("apply_head(&{}, vec![{}])?", var(name), self.list(args, scope)?))
                    }
                    _ if INERT.contains(&name) => Ok(format!("inert({name:?}, vec![{}])", self.list(args, scope)?)),
                    _ => {
                        let rust = snake(name);
                        if self.ctx.utils.contains(&rust) {
                            Ok(format!("u::{rust}(&[{}])?", self.list(args, scope)?))
                        } else if ACTIVE.contains(&name) {
                            Ok(format!("build({name:?}, vec![{}])?", self.list(args, scope)?))
                        } else {
                            Err(Skip::Missing(name.to_string()))
                        }
                    }
                }
            }
        }
    }
}

/// The conjuncts of a condition.
fn conjuncts(c: &FF) -> Vec<FF> {
    if c.is("And") {
        c.args().iter().flat_map(conjuncts).collect()
    } else {
        vec![c.clone()]
    }
}

/// The local symbols (`v_name`) a piece of code reads, among `names`.
fn mentioned(e: &FF, names: &BTreeSet<String>) -> Vec<String> {
    let mut atoms = Vec::new();
    e.atoms(&mut atoms);
    let set: BTreeSet<String> = atoms.into_iter().filter(|a| names.contains(a)).collect();
    set.into_iter().collect()
}

fn bind_lines(vars: &[String], heads: &BTreeSet<String>) -> String {
    let _ = heads;
    vars.iter().map(|v| format!("let {} = b.get({v:?})?;", var(v))).collect::<Vec<_>>().join(" ")
}

/// Translate rule `number` (`lhs := rhs`) to Rust items named `r{number}`, ...
pub fn translate_rule(lhs: &FF, rhs: &FF, number: usize, ctx: &Context) -> Result<RustRule, Skip> {
    // Int[integrand, x_Symbol]
    if !lhs.is("Int") || lhs.args().len() != 2 || lhs.args()[1].pattern_name() != Some("x") {
        return Err(Skip::NotIntRule);
    }
    let mut info = PatternInfo { vars: BTreeSet::new(), head_tests: Vec::new(), head_vars: BTreeSet::new(), outer: HashSet::new() };
    let pattern = pattern_code(&normalize_pattern(&lhs.args()[0]), Ctx::Other, &mut info)?;
    let mut all_vars = info.vars.clone();
    all_vars.extend(info.head_vars.iter().cloned());

    let scope = Scope {
        locals: all_vars.iter().cloned().collect(),
        heads: info.head_vars.iter().cloned().collect(),
    };
    let emitter = Emitter { ctx };

    // the top-level condition becomes the constraints
    let (body, condition) = if rhs.is("Condition") && rhs.args().len() == 2 {
        (&rhs.args()[0], Some(&rhs.args()[1]))
    } else {
        (rhs, None)
    };

    let mut items = String::new();
    let mut constraints = Vec::new();
    let mut added = Added { ctx, keys: Vec::new(), keep: false };
    for (v, h) in &info.head_tests {
        let check = match h.as_str() {
            "Symbol" => "symbol_q",
            "Integer" => "integer_q",
            "Rational" => "fraction_q",
            "RealNumber" => "rational_q",
            other => return Err(Skip::Form(format!("head test {other}"))),
        };
        let body = format!("(b: &Binds) -> R<bool> {{ let {} = b.get({v:?})?; Ok(truth(&u::{check}(&[{}.clone()])?)) }}", var(v), var(v));
        let (name, item) = ctx.constraint_fn(body, &mut added.keys);
        items.push_str(&item.unwrap_or_default());
        constraints.push(format!("RuleConstraint {{ vars: &[{v:?}], check: {name} }}"));
    }
    if let Some(c) = condition {
        for conj in conjuncts(c) {
            let vars = mentioned(&conj, &all_vars);
            let code = emitter.truth(&conj, &scope)?;
            let body = format!("(b: &Binds) -> R<bool> {{ {} Ok({code}) }}", bind_lines(&vars, &info.head_vars));
            let (name, item) = ctx.constraint_fn(body, &mut added.keys);
            items.push_str(&item.unwrap_or_default());
            let names = vars.iter().map(|v| format!("{v:?}")).collect::<Vec<_>>().join(", ");
            constraints.push(format!("RuleConstraint {{ vars: &[{names}], check: {name} }}"));
        }
    }

    let body_code = emitter.emit(body, &scope)?;
    let vars: Vec<String> = mentioned(body, &all_vars);
    items.push_str(&format!("fn p{number}() -> Expr {{ pat::int_x({pattern}) }}\n"));
    items.push_str(&format!(
        "fn r{number}(b: &Binds) -> R<Basic> {{ {} Ok({body_code}) }}\n",
        bind_lines(&vars, &info.head_vars)
    ));
    let entry = format!(
        "Rule {{ module: MODULE, number: {number}, pattern: p{number}, constraints: &[{}], replacement: r{number} }}",
        constraints.join(", ")
    );
    added.keep = true;
    Ok(RustRule { items, entry })
}

/// A helper predicate defined in a rule file (`IntLinearQ[a_, b_, ..., x_] :=
/// ...`): its Rust name, its arity and the body of a closure computing it from
/// `a: &[Basic]`.
pub fn translate_helper(lhs: &FF, rhs: &FF, ctx: &Context) -> Result<(String, usize, String), Skip> {
    let name = lhs.head_name().ok_or_else(|| Skip::Form("helper head".into()))?;
    let mut params = Vec::new();
    for p in lhs.args() {
        let n = p.pattern_name().ok_or_else(|| Skip::Form(format!("helper parameter {p}")))?;
        if !p.args()[1].is("Blank") {
            return Err(Skip::Form(format!("helper parameter {p}")));
        }
        params.push(n.to_string());
    }
    let scope = Scope { locals: params.iter().filter(|p| *p != "x").cloned().collect(), heads: HashSet::new() };
    let body = Emitter { ctx }.emit(rhs, &scope)?;
    let lets: String = params
        .iter()
        .enumerate()
        .filter(|(_, p)| *p != "x")
        .map(|(i, p)| format!("let {} = a[{i}].clone(); ", var(p)))
        .collect();
    Ok((snake(name), params.len(), format!("{lets}Ok({body})")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_names() {
        assert_eq!(snake("FreeQ"), "free_q");
        assert_eq!(snake("IGtQ"), "i_gt_q");
        assert_eq!(snake("PolyLog"), "poly_log");
        assert_eq!(snake("Mod"), "mod_");
        assert_eq!(snake("D"), "d");
        assert_eq!(snake("ExpandToSum"), "expand_to_sum");
        assert_eq!(snake("Hypergeometric2F1"), "hypergeometric2_f1");
    }

    fn node(h: &str, args: Vec<FF>) -> FF {
        FF::Node(Box::new(FF::Atom(h.into())), args)
    }

    fn atom(a: &str) -> FF {
        FF::Atom(a.into())
    }

    #[test]
    fn held_numbers_fold() {
        // 3/2 as the held FullForm writes it
        let three_halves = node("Times", vec![atom("3"), node("Power", vec![atom("2"), atom("-1")])]);
        assert_eq!(numeric_value(&three_halves), Some((3, 2)));
        assert_eq!(numeric_value(&node("Power", vec![atom("-4"), atom("-1")])), Some((-1, 4)));
        assert_eq!(numeric_value(&node("Times", vec![atom("a"), atom("2")])), None);
        // 1/Sqrt[u] is u^(-1/2)
        let u = node("Sin", vec![atom("x")]);
        let folded = fold_power(&node("Power", vec![node("Sqrt", vec![u.clone()]), atom("-1")])).unwrap();
        assert_eq!(folded.args()[0], u);
        assert_eq!(numeric_value(&folded.args()[1]), Some((-1, 2)));
        // (u^(1/3))^3 is u; a symbolic exponent stays
        let cube_root = node("Power", vec![u.clone(), node("Power", vec![atom("3"), atom("-1")])]);
        assert_eq!(fold_power(&node("Power", vec![cube_root, atom("3")])), Some(u.clone()));
        assert_eq!(fold_power(&node("Power", vec![node("Sqrt", vec![u]), atom("n")])), None);
    }
}
