//! The scorecard: run the Rubi test suite (exported by
//! `tools/export_test_suite.py`) through the integrator.
//!
//! ```text
//! cargo run -p rubi-integrate --release --example scorecard -- \
//!     [--cases target/test-suite/cases.jsonl] [--filter t_1_algebraic_functions/t_1_1]
//!     [--limit 5] [--threads 8] [--max N] [--stride K] [--out target/test-suite] [--first-rule]
//!     [--resume] [--mem-gb 8]
//! ```
//!
//! Every case is classified: `parse` (sympy-extras-core cannot read it),
//! `budget` (step or time limit), `error`, `unevaluated` (no rule integrated
//! it), `wrong` (the derivative of the result differs from the integrand at a
//! random point), `unverified` (no reliable numeric value), or `correct`;
//! a correct result is also `optimal` when its leaf count is at most Rubi's.
//! A result with `Unintegrable`/`CannotIntegrate` is correct when Rubi's has
//! them too and the two agree (see `agrees_given_up`). A result with no
//! reliable numeric value is correct when it is Rubi's up to a constant or
//! its derivative simplifies to the integrand.
//! `--stride K` takes every K-th case (a sample of the whole suite);
//! `--first-rule` keeps the result of the first applicable rule, as Rubi
//! does (the default backtracks when a result is not clean; see
//! `Options::backtrack`).
//! All the mathematics is sympy-extras-core's. Writes `SCORECARD.md` and
//! `failures.tsv` in `--out`, and each outcome as it comes to
//! `outcomes.jsonl` there: `--resume` continues an interrupted run. Past
//! `--mem-gb` (default 8) of memory the run exits with status 3 (see the
//! watchdog in `main`); rerun it with `--resume`. The limit is of CPU time: a case that runs out
//! of (wall-clock) time while starved by the machine's load runs again.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use rubi_integrate::{default_rules, is_clean, rubi_integrate_with, Options, RubiError};
use serde_json::Value;
use sympy_extras_core::core::add::sub;
use sympy_extras_core::core::basic::Basic;
use sympy_extras_core::core::function::derivative;
use sympy_extras_core::core::parsing::parse;
use sympy_extras_core::core::printing::sstr;
use sympy_extras_core::numeric::reliable_complex;
use sympy_extras_core::numbers::rat;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Class {
    Correct,
    Unverified,
    Wrong,
    Unevaluated,
    Budget,
    Error,
    Parse,
}

const CLASSES: [Class; 7] =
    [Class::Correct, Class::Unverified, Class::Wrong, Class::Unevaluated, Class::Budget, Class::Error, Class::Parse];

struct Case {
    module: String,
    index: usize,
    integrand: String,
    variable: String,
    integral: String,
}

struct Outcome {
    class: Class,
    optimal: bool,
    result: String,
}

fn arg(name: &str) -> Option<String> {
    let args: Vec<String> = std::env::args().collect();
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

fn leaf_count(e: &Basic) -> usize {
    rubi_core::utils::leaf_count_of(e)
}

/// The values of a point: `x` and every other free symbol get distinct
/// rationals (two sets of points).
fn point(e: &Basic, set: usize) -> Vec<(Basic, Basic)> {
    const A: [(i64, i64); 12] =
        [(7, 10), (3, 2), (5, 3), (2, 7), (11, 5), (4, 9), (13, 6), (3, 11), (9, 4), (6, 13), (17, 8), (5, 12)];
    const B: [(i64, i64); 12] =
        [(3, 10), (7, 4), (4, 3), (5, 9), (13, 7), (2, 5), (11, 6), (7, 11), (5, 2), (9, 13), (15, 8), (7, 12)];
    let table = if set == 0 { &A } else { &B };
    let mut syms: Vec<Basic> = e.free_symbols().into_iter().collect();
    syms.sort_by(|p, q| sstr(p).cmp(&sstr(q)));
    syms.iter()
        .enumerate()
        .map(|(i, s)| {
            let (p, q) = table[i % table.len()];
            (s.clone(), Basic::from_rational(rat(p, q)))
        })
        .collect()
}

/// `Some(true)` when `d` vanishes numerically at both points, `Some(false)`
/// when it does not at one of them, `None` when no value is reliable.
fn vanishes(d: &Basic, f: &Basic) -> Option<bool> {
    let mut decided = None;
    for set in 0..2 {
        let values = point(&sympy_extras_core::core::add::add(&[d.clone(), f.clone()]).ok()?, set);
        let (Some((dr, di)), Some((fr, fi))) = (reliable_complex(d, 15, &values), reliable_complex(f, 15, &values)) else {
            continue;
        };
        let scale = 1.0 + (fr * fr + fi * fi).sqrt();
        if !((dr * dr + di * di).sqrt() <= 1e-7 * scale) {
            return Some(false);
        }
        decided = Some(true);
    }
    decided
}

/// The give-up markers `Unintegrable[u, v]` and `CannotIntegrate[u, v]` of
/// `e` (an `Int` left over is no marker: `None`).
fn markers(e: &Basic, out: &mut Vec<Basic>) -> Option<()> {
    match rubi_core::expr::undefined_name(e) {
        Some("Unintegrable" | "CannotIntegrate") if e.args().len() == 2 => {
            if !out.contains(e) {
                out.push(e.clone());
            }
            Some(())
        }
        Some("Int") => None,
        _ => e.args().iter().try_for_each(|a| markers(a, out)),
    }
}

/// A result `r` with give-up markers agrees with Rubi's `e`, which has
/// them too: the markers of the same integrand (`u dv/dx`) become one
/// symbol, whose coefficient in `r - e` vanishes, and what is left of `r - e`
/// has a vanishing derivative.
fn agrees_given_up(r: &Basic, e: &Basic, x: &Basic) -> Option<bool> {
    use sympy_extras_core::core::subs::subs;
    let mut found = Vec::new();
    markers(r, &mut found)?;
    markers(e, &mut found)?;
    let integrand = |m: &Basic| -> Option<Basic> {
        let (u, v) = (&m.args()[0], &m.args()[1]);
        sympy_extras_core::core::mul::mul(&[u.clone(), derivative(v, x).ok()?]).ok()
    };
    let mut groups: Vec<(Basic, Basic)> = Vec::new(); // (integrand, symbol)
    let mut d = sub(r, e).ok()?;
    for m in &found {
        let k = integrand(m)?;
        let symbol = match groups.iter().find(|(g, _)| sub(&k, g).ok().and_then(|z| vanishes(&z, g)) == Some(true)) {
            Some((_, s)) => s.clone(),
            None => {
                let s = rubi_integrate::sym(&format!("given_up_{}", groups.len()));
                groups.push((k, s.clone()));
                s
            }
        };
        d = subs(&d, m, &symbol).ok()?;
    }
    let one = Basic::one();
    for (_, s) in &groups {
        if vanishes(&derivative(&d, s).ok()?, &one)? == false {
            return Some(false);
        }
    }
    let mut rest = d;
    for (_, s) in &groups {
        rest = subs(&rest, s, &Basic::zero()).ok()?;
    }
    vanishes(&derivative(&rest, x).ok()?, &one)
}

/// The CPU time of this thread, in seconds (Linux `/proc/thread-self/stat`,
/// clock ticks of 10 ms); `None` elsewhere.
fn thread_cpu() -> Option<f64> {
    let stat = fs::read_to_string("/proc/thread-self/stat").ok()?;
    let fields: Vec<&str> = stat.rsplit_once(')')?.1.split_whitespace().collect();
    let ticks: f64 = fields.get(11)?.parse::<f64>().ok()? + fields.get(12)?.parse::<f64>().ok()?;
    Some(ticks / 100.0)
}

/// `run` with a CPU-time budget: sympy-extras-core's deadlines are wall
/// clock, so on a loaded machine a case can run out of time with little CPU
/// used. Such a case runs again with its limit stretched by the wall/CPU
/// ratio (at most 4 times), so that results do not depend on the load.
fn run_cpu(case: &Case, limit: f64, retried: &AtomicUsize) -> Outcome {
    let (t, c) = (Instant::now(), thread_cpu());
    let o = run(case, limit);
    if o.class != Class::Budget {
        return o;
    }
    let (Some(c0), Some(c1)) = (c, thread_cpu()) else { return o };
    let (wall, cpu) = (t.elapsed().as_secs_f64(), (c1 - c0).max(0.01));
    if cpu >= 0.8 * limit {
        return o;
    }
    retried.fetch_add(1, Ordering::SeqCst);
    run(case, limit * (wall / cpu).min(4.0))
}

fn run(case: &Case, limit: f64) -> Outcome {
    let parsed = (|| -> Option<(Basic, Basic, Option<Basic>)> {
        let f = parse(&case.integrand, true).ok()?;
        let x = parse(&case.variable, true).ok()?;
        Some((f, x, parse(&case.integral, true).ok()))
    })();
    let Some((f, x, expected)) = parsed else {
        return Outcome { class: Class::Parse, optimal: false, result: String::new() };
    };
    let backtrack = !std::env::args().any(|a| a == "--first-rule");
    let options = Options { time_limit: Some(limit), backtrack, ..Options::new(default_rules()) };
    let r = match rubi_integrate_with(&f, &x, options) {
        Ok((r, _)) => r,
        Err(RubiError::Budget) => return Outcome { class: Class::Budget, optimal: false, result: String::new() },
        Err(e) => return Outcome { class: Class::Error, optimal: false, result: e.to_string() },
    };
    let shown = sstr(&r);
    if !is_clean(&r) {
        // Rubi gives up too: the same give-up markers are a correct result
        if let Some(e) = expected.as_ref().filter(|e| !is_clean(e)) {
            let check = sympy_extras_core::timeout::attempt_within(Some(limit), || Ok(agrees_given_up(&r, e, &x)));
            if let Ok(Some(Some(true))) = check {
                let optimal = leaf_count(&r) <= leaf_count(e);
                return Outcome { class: Class::Correct, optimal, result: shown };
            }
        }
        return Outcome { class: Class::Unevaluated, optimal: false, result: shown };
    }
    // d/dx r - f at two random points (within the time limit too)
    let check = sympy_extras_core::timeout::attempt_within(Some(limit), || {
        let d = sub(&derivative(&r, &x)?, &f)?;
        Ok(vanishes(&d, &f))
    });
    let mut class = match check {
        Ok(Some(Some(true))) => Class::Correct,
        Ok(Some(Some(false))) => Class::Wrong,
        _ => Class::Unverified,
    };
    // sympy-extras-core's numeric hyper sums too few terms near |z| = 1 (5
    // digits at z = 0.84) and still calls the value reliable: no verdict
    // of `wrong` from a hypergeometric value
    if class == Class::Wrong && (shown.contains("hyper(") || shown.contains("appellf1(")) {
        class = Class::Unverified;
    }
    if class != Class::Correct && expected.as_ref().is_some_and(|e| sstr(e) == shown) {
        class = Class::Correct;
    }
    if class != Class::Correct {
        // no reliable numeric value (hypergeometric functions, ...): Rubi's
        // own result up to a constant, or a derivative simplifying to zero
        let symbolic = sympy_extras_core::timeout::attempt_within(Some(limit), || {
            let simplify = |e: &Basic| sympy_extras_core::simplify::simplify::simplify(e, &Default::default());
            if let Some(e) = &expected {
                if *e == r || !simplify(&sub(&r, e)?)?.has(&x) {
                    return Ok(true);
                }
            }
            Ok(simplify(&sub(&derivative(&r, &x)?, &f)?)? == Basic::zero())
        });
        if let Ok(Some(true)) = symbolic {
            class = Class::Correct;
        }
    }
    let optimal = class == Class::Correct && expected.is_some_and(|e| leaf_count(&r) <= leaf_count(&e));
    Outcome { class, optimal, result: shown }
}

fn main() {
    let cases_path = arg("--cases").unwrap_or_else(|| "target/test-suite/cases.jsonl".into());
    let filter = arg("--filter").unwrap_or_default();
    let limit: f64 = arg("--limit").and_then(|s| s.parse().ok()).unwrap_or(5.0);
    let threads: usize = arg("--threads")
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(4, |n| n.get()));
    let max: usize = arg("--max").and_then(|s| s.parse().ok()).unwrap_or(usize::MAX);
    let out = arg("--out").unwrap_or_else(|| "target/test-suite".into());

    // rule panics are caught (the rule does not apply); keep the log quiet
    if std::env::var("RUBI_VERBOSE").is_err() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let stride: usize = arg("--stride").and_then(|s| s.parse().ok()).unwrap_or(1).max(1);
    let text = fs::read_to_string(&cases_path).unwrap_or_else(|e| panic!("{cases_path}: {e} (run tools/export_test_suite.py)"));
    let cases: Vec<Case> = text
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|v| v["module"].as_str().is_some_and(|m| m.starts_with(&filter)))
        .step_by(stride)
        .take(max)
        .map(|v| Case {
            module: v["module"].as_str().unwrap_or("").to_string(),
            index: v["index"].as_u64().unwrap_or(0) as usize,
            integrand: v["integrand"].as_str().unwrap_or("").to_string(),
            variable: v["variable"].as_str().unwrap_or("x").to_string(),
            integral: v["integral"].as_str().unwrap_or("").to_string(),
        })
        .collect();
    eprintln!("{} cases, {threads} threads, {limit} s each", cases.len());

    let retried = AtomicUsize::new(0);
    fs::create_dir_all(&out).expect("output directory");
    let journal_path = format!("{out}/outcomes.jsonl");
    let suspects_path = format!("{out}/suspects");
    // `--resume` keeps the outcomes of an earlier, interrupted run
    let mut known: Vec<Option<Outcome>> = (0..cases.len()).map(|_| None).collect();
    let resume = std::env::args().any(|a| a == "--resume");
    if resume {
        for v in fs::read_to_string(&journal_path).unwrap_or_default().lines().filter_map(|l| serde_json::from_str::<Value>(l).ok()) {
            let i = v["i"].as_u64().unwrap_or(u64::MAX) as usize;
            let class = CLASSES.iter().find(|k| format!("{k:?}") == v["class"].as_str().unwrap_or(""));
            if let (Some(slot), Some(class)) = (known.get_mut(i), class) {
                let (optimal, result) = (v["optimal"].as_bool().unwrap_or(false), v["result"].as_str().unwrap_or("").to_string());
                *slot = Some(Outcome { class: *class, optimal, result });
            }
        }
    } else {
        let _ = fs::remove_file(&journal_path);
        let _ = fs::remove_file(&suspects_path);
    }
    let journal = Mutex::new(fs::OpenOptions::new().create(true).append(true).open(&journal_path).expect("journal"));
    let record = |i: usize, o: &Outcome| {
        let line = serde_json::json!({"i": i, "class": format!("{:?}", o.class), "optimal": o.optimal, "result": o.result});
        use std::io::Write as _;
        let mut f = journal.lock().expect("journal");
        let _ = writeln!(f, "{line}");
        let _ = f.flush();
    };
    // The memory watchdog: when the process grows past `--mem-gb`, the cases
    // in flight are written to `suspects` and the run exits with status 3;
    // `--resume` then runs each suspect alone, so the one that blows up alone
    // is recorded as a `budget` case with result "memory".
    let mem_cap: f64 = arg("--mem-gb").and_then(|s| s.parse().ok()).unwrap_or(8.0);
    let in_flight: Mutex<Vec<Option<(usize, Instant)>>> = Mutex::new(vec![None; threads.max(1)]);
    // a case that ignores its time limit (some sympy-extras-core loop without
    // a deadline check) is stopped the same way, as a `budget` case "stuck"
    let stuck_after = std::time::Duration::from_secs_f64(40.0 * limit);
    let suspects: Vec<usize> = if resume {
        fs::read_to_string(&suspects_path).unwrap_or_default().split_whitespace().filter_map(|s| s.parse::<usize>().ok()).filter(|&i| i < cases.len() && known[i].is_none()).collect()
    } else {
        Vec::new()
    };
    let suspects: &[usize] = &suspects;
    let serial = std::sync::atomic::AtomicBool::new(!suspects.is_empty());
    let finished = std::sync::atomic::AtomicBool::new(false);
    let pending: Vec<usize> = suspects.iter().copied().chain((0..cases.len()).filter(|i| known[*i].is_none() && !suspects.contains(i))).collect();
    eprintln!("{} cases to run ({} known, {} suspects run alone first)", pending.len(), cases.len() - pending.len(), suspects.len());
    let outcomes: Mutex<Vec<Option<Outcome>>> = Mutex::new(known);
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let start = Instant::now();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            while !finished.load(Ordering::SeqCst) {
                std::thread::sleep(std::time::Duration::from_millis(500));
                let rss = fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split_whitespace().nth(1)?.parse::<f64>().ok()).unwrap_or(0.0) * 4096.0 / 1e9;
                let stuck: Vec<usize> =
                    in_flight.lock().expect("in flight").iter().flatten().filter(|(_, t)| t.elapsed() > stuck_after).map(|(i, _)| *i).collect();
                if !stuck.is_empty() {
                    for &i in &stuck {
                        eprintln!("stuck: case {i} ({}) ran past {stuck_after:?}", cases[i].integrand);
                        record(i, &Outcome { class: Class::Budget, optimal: false, result: "stuck".into() });
                    }
                    let rest: Vec<String> = suspects.iter().filter(|i| !stuck.contains(i)).map(|i| i.to_string()).collect();
                    let _ = fs::write(&suspects_path, rest.join(" "));
                    std::process::exit(3);
                }
                if rss <= mem_cap {
                    continue;
                }
                let flight: Vec<usize> = in_flight.lock().expect("in flight").iter().flatten().map(|(i, _)| *i).collect();
                if flight.is_empty() {
                    eprintln!("memory: {rss:.1} GB with no case in flight; raise --mem-gb");
                    std::process::exit(4);
                }
                if serial.load(Ordering::SeqCst) {
                    // a suspect alone: it is the culprit
                    for &i in &flight {
                        eprintln!("memory: case {i} ({}) reached {rss:.1} GB alone", cases[i].integrand);
                        record(i, &Outcome { class: Class::Budget, optimal: false, result: "memory".into() });
                    }
                    let rest: Vec<String> = suspects.iter().filter(|i| !flight.contains(i)).map(|i| i.to_string()).collect();
                    let _ = fs::write(&suspects_path, rest.join(" "));
                } else {
                    eprintln!("memory: {rss:.1} GB with cases {flight:?} in flight; rerun with --resume");
                    let all: Vec<String> = suspects.iter().chain(&flight).map(|i| i.to_string()).collect();
                    let _ = fs::write(&suspects_path, all.join(" "));
                }
                std::process::exit(3);
            }
        });
        let workers: Vec<_> = (0..threads)
            .map(|slot| {
                let (in_flight, outcomes, next, done, pending, serial, record, retried) = (&in_flight, &outcomes, &next, &done, &pending, &serial, &record, &retried);
                let cases = &cases;
                scope.spawn(move || {
                    let _ = default_rules(); // the matcher of this thread
                    loop {
                        // the suspects run one at a time, on the first thread
                        if serial.load(Ordering::SeqCst) && slot != 0 {
                            std::thread::sleep(std::time::Duration::from_millis(100));
                            continue;
                        }
                        let k = next.fetch_add(1, Ordering::SeqCst);
                        if k >= pending.len() {
                            break;
                        }
                        let i = pending[k];
                        in_flight.lock().expect("in flight")[slot] = Some((i, Instant::now()));
                        let verbose = std::env::var("RUBI_VERBOSE").is_ok();
                        let t = Instant::now();
                        if verbose {
                            eprintln!("start {i} {}", cases[i].integrand);
                        }
                        let o = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_cpu(&cases[i], limit, retried)))
                            .unwrap_or(Outcome { class: Class::Error, optimal: false, result: "panic".into() });
                        if verbose {
                            eprintln!("done {i} {:?} {:.2?}", o.class, t.elapsed());
                        }
                        record(i, &o);
                        in_flight.lock().expect("in flight")[slot] = None;
                        outcomes.lock().expect("outcomes")[i] = Some(o);
                        if k + 1 >= suspects.len() {
                            serial.store(false, Ordering::SeqCst);
                        }
                        let n = done.fetch_add(1, Ordering::SeqCst) + 1;
                        if n % 500 == 0 {
                            eprintln!("  {n}/{} ({:.0?})", pending.len(), start.elapsed());
                        }
                    }
                })
            })
            .collect();
        for w in workers {
            let _ = w.join();
        }
        finished.store(true, Ordering::SeqCst);
    });
    let _ = fs::remove_file(&suspects_path);
    let outcomes: Vec<Outcome> = outcomes.into_inner().expect("outcomes").into_iter().map(|o| o.expect("run")).collect();

    // the summary, by section (the first two levels of the module path)
    let section = |m: &str| m.split('/').take(2).collect::<Vec<_>>().join("/");
    let mut table: BTreeMap<String, ([usize; 7], usize, usize)> = BTreeMap::new();
    for (c, o) in cases.iter().zip(&outcomes) {
        for key in [section(&c.module), "TOTAL".to_string()] {
            let row = table.entry(key).or_insert(([0; 7], 0, 0));
            row.0[CLASSES.iter().position(|k| *k == o.class).expect("class")] += 1;
            row.1 += o.optimal as usize;
            row.2 += 1;
        }
    }
    let mut md = format!(
        "# Scorecard\n\n{} cases of the Rubi test suite, {limit} s of CPU each ({:.0?} with {threads} threads; {} budget cases starved by the load ran again with a longer wall-clock limit).\n\n| section | cases | correct | optimal | unverified | wrong | unevaluated | budget | error | parse |\n|---|---|---|---|---|---|---|---|---|---|\n",
        cases.len(),
        start.elapsed(),
        retried.load(Ordering::SeqCst)
    );
    let pct = |n: usize, d: usize| if d == 0 { 0.0 } else { 100.0 * n as f64 / d as f64 };
    let total = table.remove("TOTAL");
    for (name, (k, opt, n)) in table.iter().chain(total.as_ref().map(|t| ("TOTAL".to_string(), t.clone())).iter().map(|(a, b)| (a, b))) {
        let _ = writeln!(
            md,
            "| {name} | {n} | {} ({:.1}%) | {opt} | {} | {} | {} | {} | {} | {} |",
            k[0],
            pct(k[0], *n),
            k[1],
            k[2],
            k[3],
            k[4],
            k[5],
            k[6]
        );
    }
    let mut tsv = String::from("module\tindex\tclass\tintegrand\tresult\texpected\n");
    for (c, o) in cases.iter().zip(&outcomes) {
        if o.class != Class::Correct {
            let _ = writeln!(tsv, "{}\t{}\t{:?}\t{}\t{}\t{}", c.module, c.index, o.class, c.integrand, o.result, c.integral);
        }
    }
    fs::write(format!("{out}/SCORECARD.md"), &md).expect("write SCORECARD.md");
    fs::write(format!("{out}/failures.tsv"), tsv).expect("write failures.tsv");
    println!("{md}");
}
