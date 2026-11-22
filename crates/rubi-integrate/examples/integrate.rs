//! `cargo run -p rubi-integrate --example integrate -- "x*exp(x)" "1/(1 + x**2)"`:
//! integrate each argument (SymPy syntax) in `x` with all the rules.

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
        let options = Options { trace, ..Options::new(rules) };
        match rubi_integrate_with(&f, &x, options) {
            Ok((r, steps)) => {
                println!("Int({text}) = {}    [{:.2?}]", sstr(&r), t.elapsed());
                for s in steps.iter().filter(|s| s.status != Status::Candidate) {
                    println!("  {}{:?} {} on {}", "  ".repeat(s.depth), s.status, s.rule, sstr(&s.integrand));
                }
            }
            Err(e) => println!("Int({text}): error {e}"),
        }
    }
}
