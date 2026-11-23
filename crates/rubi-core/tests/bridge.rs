//! The bridge between Mathematica heads and sympy-extras-core functions.
use rubi_core::expr::{build, from_expr, sym, to_expr};
use sympy_extras_core::core::basic::{Function, Head};

#[test]
fn gamma_with_two_arguments_is_upper_gamma() {
    let g = build("Gamma", vec![sym("a"), sym("z")]).unwrap();
    assert!(matches!(g.head(), Head::Function(Function::UpperGamma)));
    // and it converts back to Mathematica's Gamma[a, z] for matching
    let back = from_expr(&to_expr(&g).unwrap()).unwrap();
    assert_eq!(back, g);
    let one = build("Gamma", vec![sym("a")]).unwrap();
    assert!(matches!(one.head(), Head::Function(Function::Gamma)));
}
