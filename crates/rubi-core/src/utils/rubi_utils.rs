//! Rubi's utility functions called by the rules (`Subst`, `Simp`, `Dist`, `Rt`, `ExpandIntegrand`, `FreeFactors`, ...); the Python port's `utils/rubi_utils.py`.
#![allow(unused_imports)]

use crate::error::R;
use crate::error::RubiError;
use crate::expr::apply_undefined;
use crate::expr::undefined_name;
use sympy_extras_core::core::add::add;
use sympy_extras_core::core::add::sub;
use sympy_extras_core::core::assumptions::Predicate;
use sympy_extras_core::core::basic::Basic;
use sympy_extras_core::core::basic::Function;
use sympy_extras_core::core::basic::Head;
use sympy_extras_core::core::expr::PolynomialKind;
use sympy_extras_core::core::expr::as_numer_denom;
use sympy_extras_core::core::expr::is_true;
use sympy_extras_core::core::expr::polynomial_like;
use sympy_extras_core::core::function::derivative;
use sympy_extras_core::core::function::expand_method;
use sympy_extras_core::core::mul::div;
use sympy_extras_core::core::mul::mul;
use sympy_extras_core::core::power::pow;
use sympy_extras_core::core::relational::compare;
use sympy_extras_core::core::symbol::Dummy;
use sympy_extras_core::numbers::Int;
use sympy_extras_core::numbers::Rat;
use sympy_extras_core::numbers::gcd as int_gcd;
use sympy_extras_core::numbers::lcm as int_lcm;
use sympy_extras_core::polys::polytools::Poly;
use sympy_extras_core::polys::rationaltools::together as core_together;
use sympy_extras_core::simplify::simplify::Options;
use sympy_extras_core::simplify::simplify::simplify as core_simplify;


use super::base::*;
use super::constraints_wolfram::*;
use super::constraints_rubi::*;
use super::utility_functions::*;

/// `Subst[u, x, v]`: `u` with `v` for `x`. (Rubi's `Subst` also simplifies
/// the substituted forms; not yet.)
pub fn subst(a: &[Basic]) -> R<Basic> {
    if a.len() == 2 {
        return Err(RubiError::Unsupported("Subst with a rule".into()));
    }
    Ok(sympy_extras_core::core::subs::subs(&a[0], &a[1], &a[2])?)
}

/// `Simp[u, x]`: Rubi's normalization of a result (here: `u` as evaluated).
pub fn simp(a: &[Basic]) -> R<Basic> {
    Ok(a[0].clone())
}

/// `Dist[u, v, x]`: `u*v`, distributed over a sum `v` in Rubi.
pub fn dist(a: &[Basic]) -> R<Basic> {
    Ok(mul(&[a[0].clone(), a[1].clone()])?)
}

/// `Star[u, v]`: `u*v` (Rubi's display form of `Dist`).
pub fn star(a: &[Basic]) -> R<Basic> {
    Ok(mul(&[a[0].clone(), a[1].clone()])?)
}

/// `Rt[u, n]`: an `n`-th root of `u` (Rubi chooses a simpler one).
pub fn rt(a: &[Basic]) -> R<Basic> {
    Ok(pow(&a[0], &div(&Basic::one(), &a[1])?)?)
}

/// `Expon[u, x]`: the degree of `u` in `x`.
pub fn expon(a: &[Basic]) -> R<Basic> {
    exponent(&a[..2])
}

/// `Coeff[u, x, n]`: the coefficient of `x^n` in `u` (after `Expand`).
pub fn coeff(a: &[Basic]) -> R<Basic> {
    coefficient(a)
}

/// `FracPart[u]`: the fractional part of a number (0 otherwise; Rubi's own
/// definition for sums and products is not ported yet).
pub fn frac_part(a: &[Basic]) -> R<Basic> {
    let u = &a[0];
    match u.head() {
        Head::Rational { value, .. } => {
            let n = sympy_extras_core::numbers::numer(value);
            let d = sympy_extras_core::numbers::denom(value);
            let (q, _) = sympy_extras_core::numbers::div_rem_trunc(&n, &d);
            Ok(add(&[u.clone(), mul(&[int(-1), Basic::integer(q)])?])?)
        }
        _ if u.is_number_class() => Ok(Basic::zero()),
        _ => Ok(u.clone()),
    }
}

/// `IntPart[u]`: the integer part of a number (truncated).
pub fn int_part(a: &[Basic]) -> R<Basic> {
    let u = &a[0];
    match u.head() {
        Head::Rational { value, .. } => {
            let n = sympy_extras_core::numbers::numer(value);
            let d = sympy_extras_core::numbers::denom(value);
            Ok(Basic::integer(sympy_extras_core::numbers::div_rem_trunc(&n, &d).0))
        }
        _ => Ok(Basic::zero()),
    }
}

/// `Unintegrable[u, x]`: Rubi's give-up marker (left unevaluated).
pub fn unintegrable(a: &[Basic]) -> R<Basic> {
    Ok(apply_undefined("Unintegrable", a.to_vec()))
}

/// `CannotIntegrate[u, x]`.
pub fn cannot_integrate(a: &[Basic]) -> R<Basic> {
    Ok(apply_undefined("CannotIntegrate", a.to_vec()))
}

/// `IntHide[u, x]`: `Int[u, x]` (Rubi hides the steps).
pub fn int_hide(a: &[Basic]) -> R<Basic> {
    super::int(a)
}

/// `RemoveContent[u, x]`: `u` without its `x`-free content (it only changes
/// a logarithm by a constant; first version: `u` itself).
pub fn remove_content(a: &[Basic]) -> R<Basic> {
    Ok(a[0].clone())
}

/// `BinomialDegree[u, x]`.
pub fn binomial_degree(a: &[Basic]) -> R<Basic> {
    match binomial_parts(&a[0], &a[1])? {
        Some((_, _, n)) => Ok(n),
        None => Err(RubiError::Type("BinomialDegree of a non-binomial".into())),
    }
}

/// `FreeFactors[u, x]`: the product of the factors of `u` free of `x`.
pub fn free_factors(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    if u.is_mul() {
        return Ok(mul(&u.args().iter().filter(|f| is_free(f, x)).cloned().collect::<Vec<_>>())?);
    }
    Ok(if is_free(u, x) { u.clone() } else { Basic::one() })
}

/// `NonfreeFactors[u, x]`: the product of the factors of `u` not free of `x`.
pub fn nonfree_factors(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    if u.is_mul() {
        return Ok(mul(&u.args().iter().filter(|f| !is_free(f, x)).cloned().collect::<Vec<_>>())?);
    }
    Ok(if is_free(u, x) { Basic::one() } else { u.clone() })
}

/// `FreeTerms[u, x]`.
pub fn free_terms(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    if u.is_add() {
        return Ok(add(&u.args().iter().filter(|f| is_free(f, x)).cloned().collect::<Vec<_>>())?);
    }
    Ok(if is_free(u, x) { u.clone() } else { Basic::zero() })
}

/// `NonfreeTerms[u, x]`.
pub fn nonfree_terms(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    if u.is_add() {
        return Ok(add(&u.args().iter().filter(|f| !is_free(f, x)).cloned().collect::<Vec<_>>())?);
    }
    Ok(if is_free(u, x) { Basic::zero() } else { u.clone() })
}

pub fn numeric_factor(a: &[Basic]) -> R<Basic> {
    numeric_factor_of(&a[0])
}

/// `NonnumericFactors[u]`.
pub fn nonnumeric_factors(a: &[Basic]) -> R<Basic> {
    let u = &a[0];
    if rational(u).is_some() {
        return Ok(Basic::one());
    }
    let n = numeric_factor_of(u)?;
    if u.is_add() {
        return expand_expr(&div(u, &n)?);
    }
    Ok(div(u, &n)?)
}

/// `PowerOfLinearQ`-style helpers are not ported yet; `Divides[y, u, x]`:
/// `u/y` free of `x` (its value), else `False`.
pub fn divides(a: &[Basic]) -> R<Basic> {
    let (y, u, x) = (&a[0], &a[1], &a[2]);
    let v = simplify_small(&div(u, y)?)?;
    Ok(if is_free(&v, x) { v } else { boolean(false) })
}

/// `ExpandToSum[u, x]`: `u` as a sum of monomials of `x`;
/// `ExpandToSum[u, v, x]`: `u` times that sum, distributed.
pub fn expand_to_sum(a: &[Basic]) -> R<Basic> {
    if a.len() == 3 {
        let (u, v, x) = (&a[0], &a[1], &a[2]);
        let w = expand_to_sum(&[v.clone(), x.clone()])?;
        return distribute(u, &w, x);
    }
    let (u, x) = (&a[0], &a[1]);
    if let Some(c) = poly_coefficients(u, x)?.or(poly_coefficients(&together_expr(u)?, x)?) {
        let terms = c
            .iter()
            .enumerate()
            .map(|(k, ck)| mul(&[ck.clone(), pow(x, &Basic::int(k as i64))?]).map_err(RubiError::from))
            .collect::<R<Vec<_>>>()?;
        return Ok(add(&terms)?);
    }
    if let Some((p, q, n)) = binomial_parts(u, x)? {
        return Ok(add(&[p, mul(&[q, pow(x, &n)?])?])?);
    }
    expand_expr(u)
}

/// `ExpandIntegrand[u, x]`: `u` as a sum of simpler terms;
/// `ExpandIntegrand[u, v, x]`: `u` times the expansion of `v`, distributed.
///
/// First version: Mathematica's `Expand`, then partial fractions for a
/// rational function of `x` (Rubi's special cases are not ported yet).
pub fn expand_integrand(a: &[Basic]) -> R<Basic> {
    if a.len() == 3 {
        let (u, v, x) = (&a[0], &a[1], &a[2]);
        let w = expand_integrand(&[v.clone(), x.clone()])?;
        return distribute(u, &w, x);
    }
    let (u, x) = (&a[0], &a[1]);
    let e = expand_expr(u)?;
    if e.is_add() {
        return Ok(e);
    }
    if is_rational_function(u, x) {
        let (_, d) = sympy_extras_core::core::expr::as_numer_denom(u)?;
        if d.has(x) {
            if let Ok(p) = sympy_extras_core::polys::partfrac::apart(u, Some(x), false) {
                return Ok(p);
            }
        }
    }
    Ok(e)
}

/// `Together` then `Simplify` (Rubi's `TogetherSimplify`).
pub fn together_simplify(a: &[Basic]) -> R<Basic> {
    simplify_small(&together_expr(&a[0])?)
}

/// `Numer[u]` / `Denom[u]` (Rubi's `Numerator`/`Denominator`).
pub fn numer(a: &[Basic]) -> R<Basic> {
    Ok(as_numer_denom(&a[0])?.0)
}

pub fn denom(a: &[Basic]) -> R<Basic> {
    Ok(as_numer_denom(&a[0])?.1)
}

/// `TrinomialDegree[u, x]`.
pub fn trinomial_degree(a: &[Basic]) -> R<Basic> {
    match trinomial_parts(&a[0], &a[1])? {
        Some(p) => Ok(p[3].clone()),
        None => Err(crate::error::RubiError::Type("TrinomialDegree of a non-trinomial".into())),
    }
}

/// `SimplifyIntegrand[u, x]`: `Simplify[u]` when that is simpler (Rubi also
/// normalizes the signs of the leading terms; not yet).
pub fn simplify_integrand(a: &[Basic]) -> R<Basic> {
    let u = &a[0];
    let v = simplify_small(u)?;
    Ok(if leaf_count_of(&v) <= leaf_count_of(u) { v } else { u.clone() })
}

/// `PolynomialDivide[u, v, x]`: `quotient + remainder/v`.
pub fn polynomial_divide(a: &[Basic]) -> R<Basic> {
    let q = crate::utils::polynomial_quotient(a)?;
    let r = crate::utils::polynomial_remainder(a)?;
    Ok(add(&[q, div(&r, &a[1])?])?)
}

// ─── trig activation (Rubi's inert trig functions) ──────────────────────────

/// The inert (lowercase) trig heads and the active functions they stand for.
pub const INERT_TRIG: &[(&str, sympy_extras_core::core::basic::Function)] = &[
    ("sin", sympy_extras_core::core::basic::Function::Sin),
    ("cos", sympy_extras_core::core::basic::Function::Cos),
    ("tan", sympy_extras_core::core::basic::Function::Tan),
    ("cot", sympy_extras_core::core::basic::Function::Cot),
    ("sec", sympy_extras_core::core::basic::Function::Sec),
    ("csc", sympy_extras_core::core::basic::Function::Csc),
];

/// `ActivateTrig[u]`: the inert `sin`, `cos`, ... of `u` made active.
pub fn activate(u: &Basic) -> R<Basic> {
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    let args: Vec<Basic> = u.args().iter().map(activate).collect::<R<_>>()?;
    if let Some(name) = crate::expr::undefined_name(u) {
        if let Some((_, f)) = INERT_TRIG.iter().find(|(n, _)| *n == name) {
            return Ok(sympy_extras_core::functions::apply_function(*f, &args)?);
        }
        return Ok(crate::expr::apply_undefined(name, args));
    }
    if args.as_slice() == u.args() {
        return Ok(u.clone());
    }
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

pub fn activate_trig(a: &[Basic]) -> R<Basic> {
    activate(&a[0])
}

/// `ReduceInertTrig[func, v]`: `func[v]` (Rubi also reduces a multiple of
/// `Pi` in `v`; not yet).
fn reduce_inert_trig(func: &str, v: Basic) -> Basic {
    crate::expr::apply_undefined(func, vec![v])
}

/// `DeactivateTrig[u, x]`: the trig functions of linear arguments made inert
/// (`sin`, ...), the hyperbolic ones as circular ones of `I` times their
/// argument (`Sinh[v]` is `-I sin[I v]`, ...). Rubi's `FixInertTrigFunction`
/// and `UnifyInertTrigFunction` normalizations are not ported yet.
pub fn deactivate_trig(a: &[Basic]) -> R<Basic> {
    unify_inert_trig(&deactivate(&a[0], &a[1])?)
}

fn has_inert(u: &Basic, name: &str) -> bool {
    crate::expr::undefined_name(u) == Some(name) || u.args().iter().any(|v| has_inert(v, name))
}

/// The core of Rubi's `UnifyInertTrigFunction`: an integrand in the
/// co-functions only is written in the functions the inert rules are for,
/// `cos[v]` as `sin[v + Pi/2]`, `sec[v]` as `csc[v + Pi/2]`, `cot[v]` as
/// `-tan[v + Pi/2]` (Rubi's 75 special cases are not ported yet).
pub fn unify_inert_trig(u: &Basic) -> R<Basic> {
    let mut u = u.clone();
    for (co, to, sign) in [("cos", "sin", 1), ("sec", "csc", 1), ("cot", "tan", -1)] {
        if has_inert(&u, co) && !has_inert(&u, to) {
            u = shift_inert(&u, co, to, sign)?;
        }
    }
    Ok(u)
}

fn shift_inert(u: &Basic, co: &str, to: &str, sign: i64) -> R<Basic> {
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    let args: Vec<Basic> = u.args().iter().map(|v| shift_inert(v, co, to, sign)).collect::<R<_>>()?;
    match crate::expr::undefined_name(u) {
        Some(n) if n == co => {
            let v = add(&[args[0].clone(), div(&Basic::pi(), &Basic::int(2))?])?;
            Ok(mul(&[Basic::int(sign), crate::expr::apply_undefined(to, vec![v])])?)
        }
        Some(n) => Ok(crate::expr::apply_undefined(n, args)),
        None if args.as_slice() == u.args() => Ok(u.clone()),
        None => Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?),
    }
}

pub fn deactivate(u: &Basic, x: &Basic) -> R<Basic> {
    use sympy_extras_core::core::basic::Function as F;
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    if let Head::Function(f) = u.head() {
        let arg = &u.args()[0];
        let linear = u.args().len() == 1 && poly_degree(arg, x)? == Some(1);
        if linear {
            let circular = INERT_TRIG.iter().find(|(_, g)| g == f).map(|(n, _)| *n);
            if let Some(name) = circular {
                let v = expand_to_sum(&[arg.clone(), x.clone()])?;
                return Ok(reduce_inert_trig(name, v));
            }
            let i = Basic::imaginary_unit();
            let v = || expand_to_sum(&[mul(&[i.clone(), arg.clone()])?, x.clone()]);
            let minus_i = mul(&[Basic::int(-1), i.clone()])?;
            let hyperbolic = match f {
                F::Sinh => Some((minus_i.clone(), "sin")),
                F::Cosh => Some((Basic::one(), "cos")),
                F::Tanh => Some((minus_i.clone(), "tan")),
                F::Coth => Some((i.clone(), "cot")),
                F::Sech => Some((Basic::one(), "sec")),
                F::Csch => Some((i.clone(), "csc")),
                _ => None,
            };
            if let Some((c, name)) = hyperbolic {
                return Ok(mul(&[c, reduce_inert_trig(name, v()?)])?);
            }
        }
    }
    let args: Vec<Basic> = u.args().iter().map(|v| deactivate(v, x)).collect::<R<_>>()?;
    if args.as_slice() == u.args() {
        return Ok(u.clone());
    }
    if let Some(name) = crate::expr::undefined_name(u) {
        return Ok(crate::expr::apply_undefined(name, args));
    }
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `ExpandTrig[u, x]` and `ExpandTrig[u, v, x]`.
pub fn expand_trig(a: &[Basic]) -> R<Basic> {
    if a.len() == 3 {
        let w = expand_trig(&a[1..])?;
        let z = activate(&a[0])?;
        if w.is_add() {
            let terms: Vec<Basic> = w.args().iter().map(|t| mul(&[z.clone(), t.clone()])).collect::<Result<_, _>>()?;
            return Ok(add(&terms)?);
        }
        return Ok(mul(&[z, w])?);
    }
    activate(&expand_integrand(a)?)
}

/// `ExpandTrigReduce[u, x]`: `Expand[TrigReduce[u]]` (products and powers of
/// sines and cosines as sums); `ExpandTrigReduce[u, v, x]`: `u` times that of `v`.
pub fn expand_trig_reduce(a: &[Basic]) -> R<Basic> {
    if a.len() == 3 {
        let w = expand_trig_reduce(&a[1..])?;
        if w.is_add() {
            let terms: Vec<Basic> = w.args().iter().map(|t| mul(&[a[0].clone(), t.clone()])).collect::<Result<_, _>>()?;
            return Ok(add(&terms)?);
        }
        return Ok(mul(&[a[0].clone(), w])?);
    }
    let reduced = sympy_extras_core::simplify::fu::sincos_to_sum(&activate(&a[0])?)?;
    expand_expr(&reduced)
}

/// Rubi's `KnownTrigIntegrandQ[list, u, x]`: `u` is one of the trig
/// integrands the rules for the inert functions `list` integrate directly.
fn known_trig_integrand(list: &[&str], u: &Basic, x: &Basic) -> R<Basic> {
    use crate::rule::pat::{lit, opt, plus, power, times, wild_head};
    let pint = crate::rule::pat::int;
    if *u == int(1) {
        return Ok(tru());
    }
    let xv = x.clone();
    let arg = || plus(vec![opt("e", pint(0)), times(vec![opt("f", pint(1)), lit(xv.clone())])]);
    let fun = || wild_head("func", vec![arg()]);
    let lin = |a: &str, b: &str| plus(vec![opt(a, pint(0)), times(vec![opt(b, pint(1)), fun()])]);
    let base_m = || power(lin("a", "b"), opt("m", pint(1)));
    let quad_ac = || plus(vec![opt("A", pint(0)), times(vec![opt("C", pint(1)), power(fun(), pint(2))])]);
    let quad_abc = || {
        plus(vec![
            opt("A", pint(0)),
            times(vec![opt("B", pint(1)), fun()]),
            times(vec![opt("C", pint(1)), power(fun(), pint(2))]),
        ])
    };
    let cond = |vars: &'static [&'static str]| {
        let xv = x.clone();
        move |b: &crate::rule::Binds| -> R<bool> {
            let func = b.get("func")?;
            let name = sympy_extras_core::core::printing::sstr(&func);
            if !list.contains(&name.as_str()) {
                return Ok(false);
            }
            for v in vars {
                if !is_free(&b.get(v)?, &xv) {
                    return Ok(false);
                }
            }
            Ok(true)
        }
    };
    let tries: [(Box<dyn Fn() -> omnimatch::Expr>, &'static [&'static str]); 6] = [
        (Box::new(base_m), &["a", "b", "e", "f", "m"]),
        (Box::new(|| times(vec![base_m(), lin("A", "B")])), &["a", "b", "e", "f", "A", "B", "m"]),
        (Box::new(quad_ac), &["e", "f", "A", "C"]),
        (Box::new(quad_abc), &["e", "f", "A", "B", "C"]),
        (Box::new(|| times(vec![base_m(), quad_ac()])), &["a", "b", "e", "f", "A", "C", "m"]),
        (Box::new(|| times(vec![base_m(), quad_abc()])), &["a", "b", "e", "f", "A", "B", "C", "m"]),
    ];
    for (p, vars) in tries {
        if truth(&match_q(u, p, cond(vars))?) {
            return Ok(tru());
        }
    }
    Ok(fls())
}

/// `KnownSineIntegrandQ[u, x]`.
pub fn known_sine_integrand_q(a: &[Basic]) -> R<Basic> {
    known_trig_integrand(&["sin", "cos"], &a[0], &a[1])
}

/// `KnownTangentIntegrandQ[u, x]`.
pub fn known_tangent_integrand_q(a: &[Basic]) -> R<Basic> {
    known_trig_integrand(&["tan"], &a[0], &a[1])
}

/// `KnownCotangentIntegrandQ[u, x]`.
pub fn known_cotangent_integrand_q(a: &[Basic]) -> R<Basic> {
    known_trig_integrand(&["cot"], &a[0], &a[1])
}

/// `KnownSecantIntegrandQ[u, x]`.
pub fn known_secant_integrand_q(a: &[Basic]) -> R<Basic> {
    known_trig_integrand(&["sec", "csc"], &a[0], &a[1])
}

fn each_item(u: &Basic, f: &dyn Fn(&Basic) -> R<bool>) -> R<Basic> {
    for v in items(u) {
        if !f(&v)? {
            return Ok(fls());
        }
    }
    Ok(tru())
}

/// `TrinomialMatchQ[u, x]`: `u` matches `a + b*x^n + c*x^(2n)`.
pub fn trinomial_match_q(a: &[Basic]) -> R<Basic> {
    use crate::rule::pat::{lit, opt, plus, power, times};
    let pint = crate::rule::pat::int;
    let x = a[1].clone();
    each_item(&a[0], &|u| {
        let xp = x.clone();
        let p = move || {
            plus(vec![
                opt("a", pint(0)),
                times(vec![opt("b", pint(1)), power(lit(xp.clone()), opt("n", pint(1)))]),
                times(vec![opt("c", pint(1)), power(lit(xp.clone()), opt("j", pint(1)))]),
            ])
        };
        let x = x.clone();
        let r = match_q(u, p, move |b| {
            for v in ["a", "b", "c", "n"] {
                if !is_free(&b.get(v)?, &x) {
                    return Ok(false);
                }
            }
            is_zero(&sub(&b.get("j")?, &mul(&[int(2), b.get("n")?])?)?)
        })?;
        Ok(truth(&r))
    })
}

/// `MonomialQ[u, x]`: `u` matches `a*x^n`.
pub fn monomial_q(a: &[Basic]) -> R<Basic> {
    use crate::rule::pat::{lit, opt, power, times};
    let pint = crate::rule::pat::int;
    let x = a[1].clone();
    each_item(&a[0], &|u| {
        let xp = x.clone();
        let p = move || times(vec![opt("a", pint(1)), power(lit(xp.clone()), opt("n", pint(1)))]);
        let x = x.clone();
        let r = match_q(u, p, move |b| Ok(is_free(&b.get("a")?, &x) && is_free(&b.get("n")?, &x)))?;
        Ok(truth(&r))
    })
}
