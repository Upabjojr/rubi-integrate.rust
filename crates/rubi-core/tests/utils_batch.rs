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

/// `DeactivateTrig` = `UnifyInertTrigFunction[FixInertTrigFunction[...]]`:
/// the inert forms Rubi's rules are written for (the results print the inert
/// functions, e.g. `tan(x - pi/2)`, which active functions would evaluate).
#[test]
fn deactivate_fix_and_unify_inert_trig() {
    let x = p("x");
    let d = |s: &str| sstr(&deactivate_trig(&[p(s), x.clone()]).unwrap());
    // Fix: tan^m (a + b cos)^n -> cot^-m (...); Unify 1.1.3: (g cot)^p (a + b cos)^m
    assert_eq!(d("tan(x)**2/(a*cos(x) + a)"), "1/((-a*sin(x - pi/2) + a)*tan(x - pi/2)**2)");
    // Unify 1.1.1 and 1.1.2
    assert_eq!(d("(a + b*cos(x))**3"), "(a + b*sin(x + pi/2))**3");
    assert_eq!(d("sin(x)**2*(a + b*cos(x))**3"), "(a - b*sin(x - pi/2))**3*cos(x - pi/2)**2");
    // Unify 3.1.4: (g tan)^p (a + b sec)^m
    assert_eq!(d("tan(c + d*x)**4/(a*sec(c + d*x) + a)"), "cot(c + d*x + pi/2)**4/(a*csc(c + d*x + pi/2) + a)");
    // Unify 2.1.1
    assert_eq!(d("(a + b*cot(x))**2"), "(a - b*tan(x + pi/2))**2");
    // Fix: u*cos[v]^n*w with w a power of a tan sum -> sec[v]^-n*u*w
    assert_eq!(d("cos(c + d*x)/(I*a*tan(c + d*x) + a)"), "1/((I*a*tan(c + d*x) + a)*sec(c + d*x))");
    // Fix: csc[v]^n*w with w a power of a sin binomial or trinomial -> sin[v]^-n*w
    assert_eq!(d("csc(c + d*x)/(a*sin(c + d*x) + a)"), "1/((a*sin(c + d*x) + a)*sin(c + d*x))");
    assert_eq!(d("csc(x)**3/(a + b*sin(x) + c*sin(x)**2)"), "1/((a + b*sin(x) + c*sin(x)**2)*sin(x)**3)");
    // Fix: cot[v]^m (a + b (c sin[w])^p)^n -> tan[v]^-m (...)
    assert_eq!(d("cot(x)**3*sqrt(a + b*sin(x))"), "sqrt(a + b*sin(x))/tan(x)**3");
    // Fix: sec[v]^m sec[w]^n -> cos[v]^-m cos[w]^-n
    assert_eq!(d("sec(2*x)**2*sec(x)**3"), "1/(cos(x)**3*cos(2*x)**2)");
    // Fix: tan[v]^m (a sin[v] + b cos[v])^n -> sin[v]^m cos[v]^-m (...)
    assert_eq!(d("tan(x)/(a*sin(x) + b*cos(x))"), "sin(x)/((a*sin(x) + b*cos(x))*cos(x))");
    // Fix then Unify 1.2.1: sec (a + b cos)^n -> cos^-1 (...) -> sin(x + pi/2)^-1 (...)
    assert_eq!(d("sec(x)*sqrt(a + b*cos(x))"), "sqrt(a + b*sin(x + pi/2))/sin(x + pi/2)");
    // no clause: left alone
    assert_eq!(d("cos(x)*sin(x)"), "cos(x)*sin(x)");
    // DeactivateTrig[(c + d x)^m (a + b trig)^n]: the trig function alone
    assert_eq!(d("x**2*(a + b*cos(c + d*x))**2"), "x**2*(a + b*sin(c + d*x + pi/2))**2");
    // free factors pulled out
    assert_eq!(d("3*a*cos(x)**5"), "3*a*sin(x + pi/2)**5");
}

/// The printed form of `a` is that of `expected` (parsed and printed), or
/// `expected` itself (a form the parser would rewrite, e.g. `2*(1 + x)`).
thread_local! { static MISMATCHES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

fn chk(a: &Basic, expected: &str) {
    if std::env::var("CHK_ALL").is_ok() { eprintln!("GOT {}", sstr(a)); return; }
    let got = sstr(a);
    if got != expected && got != sstr(&p(expected)) {
        eprintln!("MISMATCH\n  got: {got}\n want: {}", sstr(&p(expected)));
        MISMATCHES.with(|m| m.set(m.get() + 1));
    }
}

/// `ExpandIntegrand[u, x]`, clause by clause (Rubi's order; the expected
/// forms worked out from the definitions in IntegrationUtilityFunctions.m).
#[test]
fn expand_integrand_clauses() {
    let x = p("x");
    let e = |s: &str| expand_integrand(&[p(s), x.clone()]).unwrap();
    let e3 = |u: &str, v: &str| expand_integrand(&[p(u), p(v), x.clone()]).unwrap();
    // u^p with u a sum: Expand, then ExpandCleanup
    chk(&e("(1 + x)**3"), "x**3 + 3*x**2 + 3*x + 1");
    // (a + b x^n)^p, n < 0: x^(n p) (b + a x^-n)^p, then PolynomialDivide
    chk(&e("1/(a + b/x**2)"), "1/a - b/(a*(b + a*x**2))");
    // (a + b F^u)^p (c + d F^v)^q: in x = F^v
    chk(&e("exp(2*x)/(a + b*exp(x))"), "a**2/(b**2*(a + b*exp(x))) - a/b**2 + exp(x)/b");
    // (a + b x)^m F^(e (c + d x)^n)/(g + h x) with b c - a d == 0
    chk(&e("(1 + x)**2*exp(1 + x)/(3 + x)"), "4*exp(1 + x)/(3 + x) + (1 + x)*exp(1 + x) - 2*exp(1 + x)");
    // x^m (e + f x)^p F^(b (c + d x)): ExpandLinearProduct for 0 < m <= p
    chk(&e("x*(2 + 3*x)**2*exp(x)"), "(2 + 3*x)**3*exp(x)/3 - 2*(2 + 3*x)**2*exp(x)/3");
    // ... and ExpandIntegrand[F, x^m (e + f x)^p] for p < 0
    chk(&e("x**2*exp(3 + 2*x)/(5 + x)"), "x*exp(3 + 2*x) - 5*exp(3 + 2*x) + 25*exp(3 + 2*x)/(5 + x)");
    // u F^(e (c + d x)): F distributed over the polynomial (n = 1), else unchanged
    chk(&e("(1 + x)**2*exp(x)"), "x**2*exp(x) + 2*x*exp(x) + exp(x)");
    chk(&e("x**2*exp(x**2)"), "x**2*exp(x**2)");
    // u (a + b x)^m Log[...]
    chk(&e("x**2*log(x)/(1 + x)"), "x*log(x) - log(x) + log(x)/(1 + x)");
    // F[u]^m (a + b G[u])^n with F[u] G[u] == 1
    chk(&e("csc(x)**3/(a + b*sin(x))"), "1/(a*sin(x)**3) - b/(a**2*sin(x)**2) + b**2/(a**3*sin(x)) - b**3/(a**3*(a + b*sin(x)))");
    // u (a + b Log[(e + f x)])^n and u (a + b ArcSin[c + d x])^n: in powers of the linear
    chk(&e("x**2*log(1 + x)**2"), "(x + 1)**2*log(x + 1)**2 - 2*(x + 1)*log(x + 1)**2 + log(x + 1)**2");
    chk(&e("x**2*asin(1 + 2*x)**2"), "(1 + 2*x)**2*asin(1 + 2*x)**2/4 - (1 + 2*x)*asin(1 + 2*x)**2/2 + asin(1 + 2*x)**2/4");
    // (a + b x)^m/(c + d x), symbolic and rational coefficients
    chk(&e("(a + b*x)**3/(c + d*x)"), "b*(a + b*x)**2/d + b*(a*d - b*c)*(a + b*x)/d**2 + b*(a*d - b*c)**2/d**3 + (a*d - b*c)**3/(d**3*(c + d*x))");
    chk(&e("(2 + 3*x)**3/(1 + x)"), "27*x**2 + 27*x + 9 - 1/(1 + x)");
    // u (a + b x)^m: the shorter of ExpandLinearProduct and the expansion
    chk(&e("(a + b*x)**5*(c + d*x)**2"), "d**2*(a + b*x)**7/b**2 + 2*d*(b*c - a*d)*(a + b*x)**6/b**2 + (a**2*d**2 - 2*a*b*c*d + b**2*c**2)*(a + b*x)**5/b**2");
    chk(&e("x**2*(1 + x)"), "x**3 + x**2");
    chk(&e("x**3*(1 + x)**(1/3)"), "(1 + x)**(10/3) - 3*(1 + x)**(7/3) + 3*(1 + x)**(4/3) - (1 + x)**(1/3)");
    // u v^n (a + b x)^m: PolynomialQuotientRemainder[u, v^-n]
    chk(&e("x**2/((1 + x)*sqrt(2 + x))"), "sqrt(2 + x) - 3/sqrt(2 + x) + 1/((1 + x)*sqrt(2 + x))");
    // 1/(a + b u^n), n even: Rt[-a/b, 2] = Sqrt[-a]/Sqrt[b]
    chk(&e("1/(a + b*x**2)"), "sqrt(-a)/(2*a*(sqrt(-a) - sqrt(b)*x)) + sqrt(-a)/(2*a*(sqrt(-a) + sqrt(b)*x))");
    // (a + b u)^m (c + d u), m < 0
    chk(&e("(2 + 3*sin(x))/(1 + sin(x))**3"), "3/(1 + sin(x))**2 - 1/(1 + sin(x))**3");
    // 1/(a + b u^n): n terms; Rt[-a/b, 3] = -a^(1/3)/b^(1/3)
    chk(
        &e("1/(a + b*x**3)"),
        "-1/(3*a**(2/3)*(-a**(1/3) - b**(1/3)*x)) - 1/(3*a**(2/3)*(-a**(1/3) - (-1)**(2/3)*b**(1/3)*x)) - 1/(3*a**(2/3)*(-a**(1/3) + (-1)**(1/3)*b**(1/3)*x))",
    );
    // (c + d u^m)/(a + b u^n): with a = b = c = d = 1 the term k = 3 vanishes
    chk(&e("(1 + x)/(1 + x**3)"), "(-1 + (-1)**(2/3))/(3*(-1)**(1/3)*x - 3) + (-1 - (-1)**(1/3))/(-3*(-1)**(2/3)*x - 3)");
    // (a + b u^n + c u^2n)^p: the two roots of the quadratic
    chk(
        &e("1/(a + b*sin(x) + c*sin(x)**2)"),
        "2*c/(sqrt(b**2 - 4*a*c)*(b - sqrt(b**2 - 4*a*c) + 2*c*sin(x))) - 2*c/(sqrt(b**2 - 4*a*c)*(b + sqrt(b**2 - 4*a*c) + 2*c*sin(x)))",
    );
    // (d + e u^n)/(a + b u^n + c u^2n)
    chk(
        &e("(d + e*x)/(a + b*x + c*x**2)"),
        "(e + (2*c*d - b*e)/sqrt(b**2 - 4*a*c))/(b - sqrt(b**2 - 4*a*c) + 2*c*x) + (e - (2*c*d - b*e)/sqrt(b**2 - 4*a*c))/(b + sqrt(b**2 - 4*a*c) + 2*c*x)",
    );
    // (c + d u^n)/(a + b u^2n) with n = 1/2 (u = x, n2 = 1 by default)
    chk(
        &e("(c + d*sqrt(x))/(a + b*x)"),
        "-(c - d*sqrt(-a)/sqrt(b))/(2*sqrt(b)*sqrt(-a)*(sqrt(x) + sqrt(-a)/sqrt(b))) - (c + d*sqrt(-a)/sqrt(b))/(2*sqrt(b)*sqrt(-a)*(-sqrt(x) + sqrt(-a)/sqrt(b)))",
    );
    // u/v with polynomials: PolynomialDivide
    chk(&e("(x**4 + 1)/(x**2 + x + 1)"), "x**2 - x + (x + 1)/(x**2 + x + 1)");
    // u (a x)^p: ExpandToSum with MergeMonomials
    chk(&e("(1 + x)**2*(a*x)**(2/3)"), "(a*x)**(2/3) + 2*(a*x)**(5/3)/a + (a*x)**(8/3)/a**2");
    // u v^p, p not an integer: v^p distributed over the expansion of u
    chk(&e("(1 + x)**2*(1 + x**2)**(1/3)"), "x**2*(1 + x**2)**(1/3) + 2*x*(1 + x**2)**(1/3) + (1 + x**2)**(1/3)");
    // ExpandExpression: partial fractions in a kernel (sin), Rubi's 4.1.9 #16
    chk(
        &e("1/(sin(x)**3*(a + b*sin(x)))"),
        "1/(a*sin(x)**3) - b/(a**2*sin(x)**2) + b**2/(a**3*sin(x)) - b**3/(a**3*(a + b*sin(x)))",
    );
    // u^m/(a + b u^n), 0 < m < n: ExpandBinomial (n/g odd, PosQ[a/b])
    chk(
        &e("sin(x)**2/(a + b*sin(x)**3)"),
        "1/(3*b**(2/3)*(a**(1/3) + b**(1/3)*sin(x))) + 1/(3*b**(2/3)*((-1)**(2/3)*a**(1/3) + b**(1/3)*sin(x))) + 1/(3*b**(2/3)*(-(-1)**(1/3)*a**(1/3) + b**(1/3)*sin(x)))",
    );
    // no clause: u
    chk(&e("x/(x + sqrt(1 + x**2))"), "x/(x + sqrt(1 + x**2))");
    // ExpandIntegrand[u, v, x]: the Log clause keeps A/x + B/(d + e x) together
    chk(&e3("log(c*x)", "1/(x*(d + e*x))"), "log(c*x)/(x*(d + e*x))");
    // ... else u distributed over the expansion of v
    chk(&e3("log(c*x)**2", "x**2/(1 + x)"), "x*log(c*x)**2 - log(c*x)**2 + log(c*x)**2/(1 + x)");
    assert_eq!(MISMATCHES.with(|m| m.get()), 0);
}

#[test]
fn expansion_helpers() {
    let x = p("x");
    // PolynomialDivide: the remainder's x-free factors and lowest power taken out
    chk(&polynomial_divide(&[p("x**3 + 2*x**2"), p("x**2 + 1"), x.clone()]).unwrap(), "x + (-x - 2)/(x**2 + 1) + 2");
    // ExpandToSum[u, v, x]: u merged with the monomials of v
    chk(&expand_to_sum(&[p("sqrt(x)"), p("(1 + x)**2"), x.clone()]).unwrap(), "sqrt(x) + 2*x**(3/2) + x**(5/2)");
    // ExpandExpression: Apart, then ExpandCleanup
    chk(&expand_expression(&[p("1/(x*(1 + x))"), x.clone()]).unwrap(), "1/x - 1/(1 + x)");
    // ExpandLinearProduct[v, u, a, b, x]
    chk(&expand_linear_product(&[p("exp(x)"), p("x**2"), p("1"), p("1"), x]).unwrap(), "(x + 1)**2*exp(x) - 2*(x + 1)*exp(x) + exp(x)");
    assert_eq!(MISMATCHES.with(|m| m.get()), 0);
}

#[test]
fn reciprocal_trig_powers() {
    let x = p("x");
    // Mathematica's Csc[x]^2 for Sin[x]^-2: deactivated as csc[x]^2
    let r = deactivate_trig(&[p("x/sin(x)**2"), x.clone()]).unwrap();
    assert_eq!(sstr(&r), sstr(&mul_inert(&x, "csc", &x, 2)));
    // a non-integer power stays a power of sin
    let r = deactivate_trig(&[p("1/sqrt(sin(x))"), x.clone()]).unwrap();
    assert!(sstr(&r).contains("sin"), "{}", sstr(&r));
}

fn mul_inert(c: &Basic, name: &str, v: &Basic, n: i64) -> Basic {
    use sympy_extras_core::core::{mul::mul, power::pow};
    let f = rubi_core::expr::apply_undefined(name, vec![v.clone()]);
    mul(&[c.clone(), pow(&f, &Basic::int(n)).unwrap()]).unwrap()
}

#[test]
fn trig_reduce_of_hyperbolic_powers() {
    // Mathematica's TrigReduce: Sinh[x]^2 = (Cosh[2 x] - 1)/2
    same(&expand_trig_reduce(&[p("sinh(x)**2"), p("x")]).unwrap(), "cosh(2*x)/2 - 1/2");
    same(&expand_trig_reduce(&[p("sinh(a + b*x)*cosh(c + d*x)"), p("x")]).unwrap(), "sinh(a + c + b*x + d*x)/2 + sinh(a - c + b*x - d*x)/2");
    same(&expand_trig_reduce(&[p("1/x"), p("sin(I*x)**2"), p("x")]).unwrap(), "1/(2*x) - cosh(2*x)/(2*x)");
}

#[test]
fn poly_q_of_a_free_symbol() {
    let x = p("x");
    for s in ["_u", "u", "a"] {
        let v = rubi_core::expr::sym(s);
        assert!(truth(&poly_q(&[v.clone(), x.clone()]).unwrap()), "PolyQ[{s}, x]");
    }
}
