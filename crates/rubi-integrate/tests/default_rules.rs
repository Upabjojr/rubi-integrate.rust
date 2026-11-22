//! Integrals through the whole rule set (every result is checked by
//! differentiating it back).

mod common;

use common::check;
use rubi_integrate::default_rules;

#[test]
fn algebraic() {
    for f in ["x**2", "1/(a + b*x)", "x**3*(a + b*x)**7", "1/((a + b*x)*(c + d*x))", "1/(1 + x**2)", "x/(1 + x**2)"] {
        check(default_rules(), f);
    }
}

#[test]
fn exponentials_and_logarithms() {
    for f in ["exp(x)", "x*exp(x)", "log(x)"] {
        check(default_rules(), f);
    }
}
