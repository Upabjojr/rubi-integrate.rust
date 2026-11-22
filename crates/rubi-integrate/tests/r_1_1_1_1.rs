//! The rules of `1.1.1.1 (a+b x)^m` alone (the Python port's
//! `tests/test_integrals_r_1_1_1_1.py`).

mod common;

use common::{check, p};
use rubi_integrate::{rules_of_modules, RuleSet};

fn rules() -> &'static RuleSet {
    thread_local! {
        static RULES: &'static RuleSet = rules_of_modules(&["1.1.1.1 "]);
    }
    RULES.with(|r| *r)
}

#[test]
fn rule_1_log() {
    assert_eq!(check(rules(), "1/x"), p("log(x)"));
}

#[test]
fn rule_2_powers() {
    for f in ["x**2", "x**5", "sqrt(x)", "x**(-1/2)", "x**n", "x**(2/3)", "x**(-2)"] {
        check(rules(), f);
    }
}

#[test]
fn rule_3_reciprocal_of_linear() {
    for f in ["1/(1 + 2*x)", "1/(3 + 5*x)", "1/(a + b*x)"] {
        check(rules(), f);
    }
}

#[test]
fn rule_4_powers_of_linear() {
    for f in ["(1 + 2*x)**2", "(3 + 5*x)**3", "sqrt(a + b*x)", "(a + b*x)**m", "(2 + 3*x)**(-1/2)", "(a + b*x)**(-2)"] {
        check(rules(), f);
    }
}
