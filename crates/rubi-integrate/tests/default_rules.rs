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

#[test]
fn quotients_of_quadratics() {
    // Expon[Px, x, Min] is the lowest exponent: 1.4.1 rule 24 must not pull
    // x^2 out of a + b*x + c*x^2
    for f in ["(1 + 2*x + 3*x**2)/(1 + x + x**2)", "(f + g*x + h*x**2)/(a + b*x + c*x**2)"] {
        check(default_rules(), f);
    }
}

#[test]
fn derivatives_of_unknown_functions() {
    use sympy_extras_core::core::function::derivative_node;
    use sympy_extras_core::core::mul::mul;
    let x = rubi_integrate::sym("x");
    let f = rubi_core::expr::apply_undefined("f", vec![x.clone()]);
    // f''(x) -> f'(x); f(x)*f'(x) -> f(x)^2/2 (Rubi leaves x*f'(x) alone)
    let second = derivative_node(&f, &[(x.clone(), 2)]);
    let (r, _) = rubi_integrate::rubi_integrate_with(&second, &x, rubi_integrate::Options::new(default_rules())).unwrap();
    assert_eq!(r, derivative_node(&f, &[(x.clone(), 1)]));
    let first = mul(&[f.clone(), derivative_node(&f, &[(x.clone(), 1)])]).unwrap();
    let (r, _) = rubi_integrate::rubi_integrate_with(&first, &x, rubi_integrate::Options::new(default_rules())).unwrap();
    let back = sympy_extras_core::core::function::derivative(&r, &x).unwrap();
    let diff = sympy_extras_core::core::add::sub(&back, &first).unwrap();
    let diff = sympy_extras_core::simplify::simplify::simplify(&diff, &Default::default()).unwrap();
    assert_eq!(diff, sympy_extras_core::core::basic::Basic::zero(), "Int(f(x)*f'(x)) = {r:?}");
}
