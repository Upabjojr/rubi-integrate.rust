//! `cargo run -p rubi-integrate --example integrate -- "x*exp(x)" "1/(1 + x**2)"`:
//! integrate each argument (SymPy syntax) in `x` with all the rules
//! (`RUBI_TRACE=1` prints the steps, `RUBI_TIME=10` limits each run to 10 s,
//! `RUBI_FIRST_RULE=1` clears `Options::backtrack`).

use std::time::Instant;

use rubi_integrate::{default_rules, rubi_integrate_with, sym, Options, Status};
use sympy_extras_core::core::parsing::parse;
use sympy_extras_core::core::printing::sstr;

fn main() {
    let x = sym("x");
    let trace = std::env::var("RUBI_TRACE").is_ok();
    let t = Instant::now();
    let rules = default_rules();
    eprintln!("{} rules, matcher built in {:.2?}", rules.len(), t.elapsed());
    for text in std::env::args().skip(1) {
        let f = parse(&text, true).expect("parse");
        let t = Instant::now();
        // RUBI_TIME=<seconds> limits each run; RUBI_FIRST_RULE=1 keeps the
        // first applicable rule; RUBI_PROFILE=1 reports the matcher's share
        let time_limit = std::env::var("RUBI_TIME").ok().and_then(|s| s.parse().ok());
        let backtrack = std::env::var("RUBI_FIRST_RULE").is_err();
        let options = Options { trace, time_limit, backtrack, ..Options::new(rules) };
        match rubi_integrate_with(&f, &x, options) {
            Ok((r, steps)) => {
                println!("Int({text}) = {}    [{:.2?}]", sstr(&r), t.elapsed());
                for s in steps.iter().filter(|s| s.status != Status::Candidate) {
                    println!("  {}{:?} {} on {}", "  ".repeat(s.depth), s.status, s.rule, sstr(&s.integrand));
                }
            }
            Err(e) => println!("Int({text}): error {e}"),
        }
        if rubi_core::integrate::profile::enabled() {
            let (m, calls, n, c) = rubi_core::integrate::profile::totals();
            println!("  profile: {calls} reduce calls, {n} matches, {m:.2?} matching, {c:.2?} converting, of {:.2?}", t.elapsed());
            let (ct, cn, cc) = rubi_core::integrate::profile::constraint_totals();
            println!("  constraints: {cn} checks ({cc} cached), {ct:.2?}");
            for (rule, t, c) in rubi_core::integrate::profile::slowest_rules(12) {
                println!("    {t:>10.2?} {c:>6} {rule}");
            }
        }
    }
}
