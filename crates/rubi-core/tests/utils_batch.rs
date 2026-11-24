//! Utility functions ported for the rules they blocked: generalized
//! binomials/trinomials, FunctionOfLinear, PowerVariableExpn, ...
use rubi_core::utils::base::{list as mk_list, truth};
use rubi_core::utils::*;
use sympy_extras_core::core::basic::Basic;
use sympy_extras_core::core::parsing::parse;
use sympy_extras_core::core::printing::sstr;

fn p(s: &str) -> Basic {
    parse(s, true).unwrap()
}

fn same(a: &Basic, b: &str) {
    assert_eq!(sstr(a), sstr(&p(b)));
}

fn same_list(a: &Basic, items: &[&str]) {
    assert_eq!(sstr(a), sstr(&mk_list(items.iter().map(|s| p(s)).collect())));
}

#[test]
fn generalized_binomial_and_trinomial() {
    let x = p("x");
    assert!(truth(&generalized_binomial_q(&[p("a*x**2 + b*x**5"), x.clone()]).unwrap()));
    assert!(truth(&generalized_binomial_q(&[p("x*(a + b*x**3)"), x.clone()]).unwrap()));
    assert!(!truth(&generalized_binomial_q(&[p("a + b*x + c*x**2"), x.clone()]).unwrap()));
    assert!(truth(&generalized_trinomial_q(&[p("a*x + b*x**3 + c*x**5"), x.clone()]).unwrap()));
    assert!(!truth(&generalized_trinomial_q(&[p("a*x + b*x**3 + c*x**4"), x]).unwrap()));
}

#[test]
fn powers_of_linears() {
    let x = p("x");
    assert!(truth(&power_of_linear_match_q(&[p("(a + b*x)**3"), x.clone()]).unwrap()));
    assert!(truth(&power_of_linear_match_q(&[p("2 + 3*x"), x.clone()]).unwrap()));
    assert!(!truth(&power_of_linear_match_q(&[p("(1 + x**2)**3"), x.clone()]).unwrap()));
    same(&normalize_power_of_linear(&[p("x**2 + 2*x + 1"), x]).unwrap(), "(x + 1)**2");
}

#[test]
fn small_helpers() {
    let x = p("x");
    assert!(truth(&polynomial_in_q(&[p("x**4 + 3*x**2 + 1"), p("x**2"), x.clone()]).unwrap()));
    assert!(!truth(&polynomial_in_q(&[p("x**3 + 1"), p("x**2"), x.clone()]).unwrap()));
    let abc = mk_list(vec![p("a"), p("b"), p("c")]);
    same(&part(&[abc.clone(), p("2")]).unwrap(), "b");
    same(&part(&[abc, p("-1")]).unwrap(), "c");
    same(&quotient(&[p("7"), p("2")]).unwrap(), "3");
    same(&subst_power(&[p("x**2 + sin(x)"), x.clone(), p("3")]).unwrap(), "x**6 + sin(x**3)");
    same(&poly_gcd(&[p("2*(x**2 - 1)"), p("4*(x - 1)"), x]).unwrap(), "x - 1");
}

#[test]
fn function_of_linear_substitution() {
    let x = p("x");
    // sin(2 + 3*x)*(2 + 3*x)**2 = f(2 + 3*x) with f = sin(x)*x**2
    let r = function_of_linear(&[p("sin(2 + 3*x)*(2 + 3*x)**2"), x.clone()]).unwrap();
    same_list(&r, &["x**2*sin(x)", "2", "3"]);
    // x itself is no substitution
    assert!(!truth(&function_of_linear(&[p("sin(x)"), x]).unwrap()));
}

#[test]
fn power_variable() {
    let x = p("x");
    // x**2*sin(x**2) is a function of x**2 (m = 0): {x*sin(x), 2, 1}
    let r = power_variable_expn(&[p("x**2*sin(x**2)"), p("0"), x.clone()]).unwrap();
    same_list(&r, &["x*sin(x)", "2", "1"]);
    // x*f(x**2) with m = 1: the degrees 1 and 2 have gcd 1
    assert!(!truth(&power_variable_expn(&[p("x**2*sin(x**2)"), p("1"), x.clone()]).unwrap()));
    assert!(!truth(&power_variable_expn(&[p("x**2*sin(x**2)"), p("1/2"), x]).unwrap()));
}

#[test]
fn inverse_and_tan_tests() {
    let x = p("x");
    same(&inverse_function_of_linear(&[p("x*atan(1 + 2*x)**2"), x.clone()]).unwrap(), "atan(2*x + 1)");
    assert!(!truth(&inverse_function_of_linear(&[p("x*sin(x)"), x.clone()]).unwrap()));
    assert!(!truth(&try_pure_tan_subst(&[p("atan(2*tan(3*x + 1))"), x.clone()]).unwrap()));
    assert!(truth(&try_pure_tan_subst(&[p("atan(x)"), x]).unwrap()));
}

#[test]
fn euler_and_log() {
    let x = p("x");
    assert!(truth(&euler_integrand_q(&[p("(x + sqrt(x**2 + x + 1))**(-1)"), x.clone()]).unwrap()));
    assert!(!truth(&euler_integrand_q(&[p("x**2"), x.clone()]).unwrap()));
    let r = function_of_log(&[p("log(3*x**2)**2 + 1"), x.clone()]).unwrap();
    same_list(&r, &["x**2 + 1", "3*x**2", "2"]);
    assert!(!truth(&function_of_log(&[p("x*log(x)"), x]).unwrap()));
}

#[test]
fn inverse_function_and_euler_substitutions() {
    let x = p("x");
    // x*asin(2*x + 1) with x for asin(2*x + 1): (sin(x) - 1)/2*x
    let r = subst_for_inverse_function(&[p("x*asin(2*x + 1)"), p("asin(2*x + 1)"), x.clone()]).unwrap();
    same(&r, "x*(sin(x)/2 - 1/2)");
    // 1/sqrt(x**2 + x + 1): Euler's substitution 2 (c > 0)
    let r = function_of_square_root_of_quadratic(&[p("1/sqrt(x**2 + x + 1)"), x.clone()]).unwrap();
    same(&part(&[r.clone(), p("3")]).unwrap(), "2");
    same(&part(&[r, p("2")]).unwrap(), "x + sqrt(x**2 + x + 1)");
    // a binomial is not
    assert!(!truth(&function_of_square_root_of_quadratic(&[p("x/sqrt(1 + x**2)"), x]).unwrap()));
}

#[test]
fn lowest_exponent() {
    let x = p("x");
    let min = rubi_core::expr::sym("Min");
    same(&expon(&[p("a + b*x + c*x**2"), x.clone(), min.clone()]).unwrap(), "0");
    same(&expon(&[p("b*x**2 + c*x**3"), x.clone(), min]).unwrap(), "2");
    same(&expon(&[p("b*x**2 + c*x**3"), x]).unwrap(), "3");
}

#[test]
fn content_removed() {
    let x = p("x");
    same(&remove_content(&[p("6*a*(2 + 4*x)"), x.clone()]).unwrap(), "2*x + 1");
    same(&remove_content(&[p("b**2*x + b**3"), x]).unwrap(), "b + x");
}

#[test]
fn normal_forms() {
    let x = p("x");
    // the lead-term sign cannot go into the odd power of a sum
    // (sympy-extras-core takes it out again): unchanged
    same(&normalize_integrand(&[p("-(a - b*x)**3*x"), x.clone()]).unwrap(), "-x*(a - b*x)**3");
    // a monomial factor out of a sum of monomials
    same(&normalize_integrand(&[p("1/(x**2 + x**3)"), x.clone()]).unwrap(), "1/(x**2*(x + 1))");
    // SimplifyIntegrand keeps a simpler form
    same(&simplify_integrand(&[p("(x**2 - 1)/(x - 1)"), x]).unwrap(), "x + 1");
}
