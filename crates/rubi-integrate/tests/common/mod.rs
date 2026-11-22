//! Shared helpers of the integration tests.
#![allow(dead_code)]

use rubi_integrate::{is_clean, rubi_integrate_with, sym, Options, RuleSet};
use sympy_extras_core::core::add::sub;
use sympy_extras_core::core::basic::Basic;
use sympy_extras_core::core::function::derivative;
use sympy_extras_core::core::parsing::parse;
use sympy_extras_core::simplify::simplify::{simplify, Options as SOptions};

pub fn p(text: &str) -> Basic {
    parse(text, true).unwrap_or_else(|e| panic!("parse {text}: {e:?}"))
}

/// Integrate `f` (SymPy syntax) with `rules`; the antiderivative must be
/// clean and differentiate back to `f`.
pub fn check(rules: &'static RuleSet, f: &str) -> Basic {
    let x = sym("x");
    let integrand = p(f);
    let (r, _) = rubi_integrate_with(&integrand, &x, Options::new(rules))
        .unwrap_or_else(|e| panic!("Int({f}): {e}"));
    assert!(is_clean(&r), "Int({f}) not integrated: {r:?}");
    let back = derivative(&r, &x).unwrap();
    let diff = simplify(&sub(&back, &integrand).unwrap(), &SOptions::default()).unwrap();
    assert_eq!(diff, Basic::zero(), "Int({f}) = {r:?}: the derivative differs by {diff:?}");
    r
}
