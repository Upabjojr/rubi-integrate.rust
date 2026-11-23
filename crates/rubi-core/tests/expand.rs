//! `Expand` as Mathematica's: denominators and roots are not multiplied out.
use rubi_core::utils::expand_mma;
use sympy_extras_core::core::parsing::parse;
use sympy_extras_core::core::printing::sstr;

fn e(s: &str) -> String {
    sstr(&expand_mma(&parse(s, true).unwrap()).unwrap())
}

#[test]
fn keeps_denominators() {
    let p = |s: &str| sstr(&parse(s, true).unwrap());
    assert_eq!(e("1/(a + x)**2"), p("1/(a + x)**2"));
    assert_eq!(e("(x + 1)**2/(x + 2)"), p("x**2/(x + 2) + 2*x/(x + 2) + 1/(x + 2)"));
    assert_eq!(e("-b*d/((a + b*x)*(a*d - b*c)**2)"), p("-b*d/((a + b*x)*(a*d - b*c)**2)"));
    assert_eq!(e("(a + b*x)**2*sqrt(c + d*x)"), p("a**2*sqrt(c + d*x) + 2*a*b*x*sqrt(c + d*x) + b**2*x**2*sqrt(c + d*x)"));
    assert_eq!(e("sin((a + x)**2)*(1 + x)"), p("sin((a + x)**2) + x*sin((a + x)**2)"));
}

#[test]
fn distributes_over_monomial_denominators() {
    let p = |s: &str| sstr(&parse(s, true).unwrap());
    assert_eq!(e("(a + b*x)**2/x**6"), p("a**2/x**6 + 2*a*b/x**5 + b**2/x**4"));
}
