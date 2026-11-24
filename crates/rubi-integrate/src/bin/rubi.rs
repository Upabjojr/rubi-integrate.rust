//! `rubi`: integrate expressions by hand with all the Rubi rules.
//!
//! ```text
//! cargo run -p rubi-integrate --release --bin rubi -- [options] [integrand...]
//! ```
//!
//! Each integrand (sympy-extras-core syntax, e.g. `x**2*exp(x)`) is
//! integrated in turn; with no integrand, `rubi` reads one per line from the
//! standard input (an interactive session on a terminal), where `:help` lists
//! the commands that change the options.

use std::io::{self, BufRead, IsTerminal, Write};
use std::time::Instant;

use rubi_integrate::{default_rules, is_clean, rubi_integrate_with, sym, Options, Status};
use sympy_extras_core::core::add::sub;
use sympy_extras_core::core::basic::Basic;
use sympy_extras_core::core::function::derivative;
use sympy_extras_core::core::parsing::parse;
use sympy_extras_core::core::printing::sstr;
use sympy_extras_core::simplify::simplify::{simplify, Options as SOptions};
use sympy_extras_core::timeout::attempt_within;

const USAGE: &str = "\
usage: rubi [options] [integrand...]

options:
  -x, --var NAME     integration variable (default x)
  -t, --time SECS    time limit of each integration
  -b, --budget N     reduction-step budget (default 50000)
      --trace        print the rules applied
      --first-rule   keep the first applicable rule's result (Rubi's way;
                     the default tries later rules when a result is not clean)
  -c, --check        differentiate the result back and compare
  -h, --help         this help

With no integrand, read one per line from the standard input.";

const COMMANDS: &str = "\
commands:
  :x NAME        integration variable
  :time SECS     time limit (:time off removes it)
  :budget N      reduction-step budget
  :trace         toggle the trace
  :backtrack     toggle backtracking
  :check         toggle the derivative check
  :show          show the options
  :help          this help
  :quit          leave (also Ctrl-D)";

struct Settings {
    var: String,
    time: Option<f64>,
    budget: usize,
    trace: bool,
    backtrack: bool,
    check: bool,
}

impl Settings {
    fn show(&self) -> String {
        format!(
            "var {}, time {}, budget {}, trace {}, backtrack {}, check {}",
            self.var,
            self.time.map_or("off".to_string(), |t| format!("{t} s")),
            self.budget,
            on(self.trace),
            on(self.backtrack),
            on(self.check)
        )
    }
}

fn on(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

fn fail(msg: &str) -> ! {
    eprintln!("rubi: {msg}\n\n{USAGE}");
    std::process::exit(2)
}

fn main() {
    let mut s = Settings { var: "x".into(), time: None, budget: 50_000, trace: false, backtrack: true, check: false };
    let mut integrands = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = |name: &str| args.next().unwrap_or_else(|| fail(&format!("{name} needs a value")));
        match a.as_str() {
            "-x" | "--var" => s.var = value(&a),
            "-t" | "--time" => s.time = Some(value(&a).parse().unwrap_or_else(|_| fail("bad --time"))),
            "-b" | "--budget" => s.budget = value(&a).parse().unwrap_or_else(|_| fail("bad --budget")),
            "--trace" => s.trace = true,
            "--first-rule" => s.backtrack = false,
            "-c" | "--check" => s.check = true,
            "-h" | "--help" => {
                println!("{USAGE}");
                return;
            }
            "--" => integrands.extend(args.by_ref()),
            _ if a.starts_with('-') && a.len() > 1 && !a[1..].starts_with(|c: char| c.is_ascii_digit() || c == '(') => {
                fail(&format!("unknown option {a}"))
            }
            _ => integrands.push(a),
        }
    }

    let t = Instant::now();
    let rules = default_rules();
    eprintln!("{} rules, matcher built in {:.2?}", rules.len(), t.elapsed());

    if !integrands.is_empty() {
        let mut ok = true;
        for f in &integrands {
            ok &= integrate(f, &s);
        }
        std::process::exit(if ok { 0 } else { 1 });
    }

    let interactive = io::stdin().is_terminal();
    if interactive {
        eprintln!("{}\n:help lists the commands", s.show());
    }
    let mut lines = io::stdin().lock().lines();
    loop {
        if interactive {
            eprint!("Int> ");
            io::stderr().flush().ok();
        }
        let Some(Ok(line)) = lines.next() else { break };
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(cmd) = line.strip_prefix(':') {
            if !command(cmd, &mut s) {
                break;
            }
            continue;
        }
        integrate(line, &s);
    }
}

/// Run a `:` command; `false` to quit.
fn command(cmd: &str, s: &mut Settings) -> bool {
    let mut words = cmd.split_whitespace();
    let name = words.next().unwrap_or("");
    let arg = words.next();
    match (name, arg) {
        ("q" | "quit" | "exit", _) => return false,
        ("x" | "var", Some(v)) => s.var = v.to_string(),
        ("time", Some("off")) => s.time = None,
        ("time", Some(v)) => match v.parse() {
            Ok(t) => s.time = Some(t),
            Err(_) => eprintln!("bad time {v}"),
        },
        ("budget", Some(v)) => match v.parse() {
            Ok(b) => s.budget = b,
            Err(_) => eprintln!("bad budget {v}"),
        },
        ("trace", _) => s.trace = !s.trace,
        ("backtrack", _) => s.backtrack = !s.backtrack,
        ("check", _) => s.check = !s.check,
        ("show", _) => {}
        ("help" | "h" | "?", _) => {
            eprintln!("{COMMANDS}");
            return true;
        }
        _ => {
            eprintln!("unknown command :{cmd} (:help lists them)");
            return true;
        }
    }
    eprintln!("{}", s.show());
    true
}

/// Integrate `text` and print the result; `false` when it is not integrated
/// (or fails the check).
fn integrate(text: &str, s: &Settings) -> bool {
    let f = match parse(text, true) {
        Ok(f) => f,
        Err(e) => {
            println!("Int({text}): parse error {e:?}");
            return false;
        }
    };
    let x = sym(&s.var);
    let options = Options {
        trace: s.trace,
        time_limit: s.time,
        backtrack: s.backtrack,
        budget: s.budget,
        ..Options::new(default_rules())
    };
    let t = Instant::now();
    let (r, steps) = match rubi_integrate_with(&f, &x, options) {
        Ok(r) => r,
        Err(e) => {
            println!("Int({text}, {}): error {e}    [{:.2?}]", s.var, t.elapsed());
            return false;
        }
    };
    let clean = is_clean(&r);
    println!(
        "Int({text}, {}) = {}    [{:.2?}{}]",
        s.var,
        sstr(&r),
        t.elapsed(),
        if clean { "" } else { ", not integrated" }
    );
    for step in steps.iter().filter(|st| st.status != Status::Candidate) {
        println!("  {}{:?} {} on {}", "  ".repeat(step.depth), step.status, step.rule, sstr(&step.integrand));
    }
    if s.check && clean {
        return check(&f, &r, &x, s.time);
    }
    clean
}

/// Print whether `r` differentiates back to `f` (simplifying within `time`).
fn check(f: &Basic, r: &Basic, x: &Basic, time: Option<f64>) -> bool {
    let t = Instant::now();
    let diff = attempt_within(time, || simplify(&sub(&derivative(r, x)?, f)?, &SOptions::default()));
    match diff {
        Ok(None) => {
            println!("  check: out of time    [{:.2?}]", t.elapsed());
            false
        }
        Ok(Some(d)) if d == Basic::zero() => {
            println!("  check: d/d{} matches    [{:.2?}]", sstr(x), t.elapsed());
            true
        }
        Ok(Some(d)) => {
            println!("  check: d/d{} - integrand = {}    [{:.2?}]", sstr(x), sstr(&d), t.elapsed());
            false
        }
        Err(e) => {
            println!("  check: error {e:?}");
            false
        }
    }
}
