//! The scorecard: run the Rubi test suite (exported by
//! `tools/export_test_suite.py`) through the integrator.
//!
//! ```text
//! cargo run -p rubi-integrate --release --example scorecard -- \
//!     [--cases target/test-suite/cases.jsonl] [--filter t_1_algebraic_functions/t_1_1]
//!     [--limit 5] [--threads 8] [--max N] [--stride K] [--out target/test-suite]
//! ```
//!
//! Every case is classified: `parse` (sympy-extras-core cannot read it),
//! `budget` (step or time limit), `error`, `unevaluated` (no rule integrated
//! it), `wrong` (the derivative of the result differs from the integrand at a
//! random point), `unverified` (no reliable numeric value), or `correct`;
//! a correct result is also `optimal` when its leaf count is at most Rubi's.
//! `--stride K` takes every K-th case (a sample of the whole suite).
//! All the mathematics is sympy-extras-core's. Writes `SCORECARD.md` and
//! `failures.tsv` in `--out`. The limit is of CPU time: a case that runs out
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
    let options = Options { time_limit: Some(limit), ..Options::new(default_rules()) };
    let r = match rubi_integrate_with(&f, &x, options) {
        Ok((r, _)) => r,
        Err(RubiError::Budget) => return Outcome { class: Class::Budget, optimal: false, result: String::new() },
        Err(e) => return Outcome { class: Class::Error, optimal: false, result: e.to_string() },
    };
    let shown = sstr(&r);
    if !is_clean(&r) {
        return Outcome { class: Class::Unevaluated, optimal: false, result: shown };
    }
    // d/dx r - f at two random points (within the time limit too)
    let check = sympy_extras_core::timeout::attempt_within(Some(limit), || {
        let d = sub(&derivative(&r, &x)?, &f)?;
        Ok(vanishes(&d, &f))
    });
    let class = match check {
        Ok(Some(Some(true))) => Class::Correct,
        Ok(Some(Some(false))) => Class::Wrong,
        _ => Class::Unverified,
    };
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
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let outcomes: Mutex<Vec<Option<Outcome>>> = Mutex::new((0..cases.len()).map(|_| None).collect());
    let start = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| {
                let _ = default_rules(); // the matcher of this thread
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    if i >= cases.len() {
                        break;
                    }
                    let verbose = std::env::var("RUBI_VERBOSE").is_ok();
                    let t = Instant::now();
                    if verbose {
                        eprintln!("start {i} {}", cases[i].integrand);
                    }
                    let o = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run_cpu(&cases[i], limit, &retried)))
                        .unwrap_or(Outcome { class: Class::Error, optimal: false, result: "panic".into() });
                    if verbose {
                        eprintln!("done {i} {:?} {:.2?}", o.class, t.elapsed());
                    }
                    outcomes.lock().expect("outcomes")[i] = Some(o);
                    let n = done.fetch_add(1, Ordering::SeqCst) + 1;
                    if n % 500 == 0 {
                        eprintln!("  {n}/{} ({:.0?})", cases.len(), start.elapsed());
                    }
                }
            });
        }
    });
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
    fs::create_dir_all(&out).expect("output directory");
    fs::write(format!("{out}/SCORECARD.md"), &md).expect("write SCORECARD.md");
    fs::write(format!("{out}/failures.tsv"), tsv).expect("write failures.tsv");
    println!("{md}");
}
