//! Rubi's FunctionOf* predicates.
use rubi_core::utils::{function_of_exponential, function_of_exponential_function, function_of_exponential_q, function_of_q};
use rubi_core::utils::base::truth;
use sympy_extras_core::core::parsing::parse;
use sympy_extras_core::core::printing::sstr;

fn p(s: &str) -> sympy_extras_core::core::basic::Basic {
    parse(s, true).unwrap()
}

#[test]
fn exponential() {
    let (u, x) = (p("exp(2*x)/(1 + exp(x))"), p("x"));
    assert!(truth(&function_of_exponential_q(&[u.clone(), x.clone()]).unwrap()));
    assert_eq!(sstr(&function_of_exponential(&[u.clone(), x.clone()]).unwrap()), sstr(&p("exp(x)")));
    assert_eq!(sstr(&function_of_exponential_function(&[u, x.clone()]).unwrap()), sstr(&p("x**2/(x + 1)")));
    // no explicit exponential
    assert!(!truth(&function_of_exponential_q(&[p("sinh(x)"), x.clone()]).unwrap()));
    assert!(!truth(&function_of_exponential_q(&[p("x*exp(x)"), x]).unwrap()));
}

#[test]
fn function_of_trig() {
    let x = p("x");
    // sin(x)^2 + csc(x) and cos(2*x) are functions of sin(x) (Rubi: an even
    // multiple of the angle under cos); sin(x)^2*cos(x) is not (the lone cos(x))
    assert!(truth(&function_of_q(&[p("sin(x)"), p("sin(x)**2 + csc(x)"), x.clone()]).unwrap()));
    assert!(truth(&function_of_q(&[p("sin(x)"), p("cos(2*x)"), x.clone()]).unwrap()));
    assert!(!truth(&function_of_q(&[p("sin(x)"), p("sin(x)**2*cos(x)"), x.clone()]).unwrap()));
    assert!(truth(&function_of_q(&[p("tan(x)"), p("tan(x)**2 + 1"), x.clone()]).unwrap()));
    assert!(!truth(&function_of_q(&[p("sin(x)"), p("x*sin(x)"), x.clone()]).unwrap()));
    // (a + b*x)^3 is a function of a + b*x
    assert!(truth(&function_of_q(&[p("a + b*x"), p("(a + b*x)**3"), x]).unwrap()));
}
