//! Rubi's predicates (`EqQ`, `IGtQ`, `PosQ`, `PolyQ`, `BinomialQ`, `SimplerQ`, ...); the Python port's `utils/constraints_rubi.py`. Each returns `True` or `False`.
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
use sympy_extras_core::numbers::denom;
use sympy_extras_core::numbers::gcd as int_gcd;
use sympy_extras_core::numbers::lcm as int_lcm;
use sympy_extras_core::numbers::numer;
use sympy_extras_core::polys::polytools::Poly;
use sympy_extras_core::polys::rationaltools::together as core_together;
use sympy_extras_core::simplify::simplify::Options;
use sympy_extras_core::simplify::simplify::simplify as core_simplify;


use super::base::*;
use super::constraints_wolfram::*;
use super::rubi_utils::*;
use super::utility_functions::*;

pub fn sum_q(a: &[Basic]) -> R<Basic> {
    b(a[0].is_add())
}

pub fn nonsum_q(a: &[Basic]) -> R<Basic> {
    b(!a[0].is_add())
}

pub fn product_q(a: &[Basic]) -> R<Basic> {
    b(a[0].is_mul())
}

pub fn power_q(a: &[Basic]) -> R<Basic> {
    b(a[0].is_pow())
}

/// `IntegersQ[m, n, ...]`.
pub fn integers_q(a: &[Basic]) -> R<Basic> {
    integer_q(a)
}

/// `RationalQ[m, n, ...]`: explicit rationals (integers included).
pub fn rational_q(a: &[Basic]) -> R<Basic> {
    b(a.iter().flat_map(items).all(|u| rational_value(&u).is_some()))
}

/// `FractionQ[m, n, ...]`: explicit non-integer rationals.
pub fn fraction_q(a: &[Basic]) -> R<Basic> {
    b(a.iter().flat_map(items).all(|u| rational_value(&u).is_some_and(|v| !v.is_int())))
}

/// `HalfIntegerQ[m, n, ...]`: rationals of denominator 2.
pub fn half_integer_q(a: &[Basic]) -> R<Basic> {
    b(a.iter().flat_map(items).all(|u| {
        rational_value(&u).is_some_and(|v| sympy_extras_core::numbers::denom(v) == sympy_extras_core::numbers::Int::from(2))
    }))
}

/// `EqQ[u, v]`: `u - v` is zero.
pub fn eq_q(a: &[Basic]) -> R<Basic> {
    // Rubi has `EqQ[u]` typos (for `EqQ[u, 0]`); Mathematica leaves them
    // unevaluated, so the condition fails
    arity(a, 2, "EqQ")?;
    b(eq(&a[0], &a[1])?)
}

/// `NeQ[u, v]`.
pub fn ne_q(a: &[Basic]) -> R<Basic> {
    arity(a, 2, "NeQ")?;
    b(!eq(&a[0], &a[1])?)
}

/// `GtQ[u, v]` (`GtQ[u, v, w]`: `u > v > w`).
pub fn gt_q(a: &[Basic]) -> R<Basic> {
    chain(a, &[1])
}

pub fn lt_q(a: &[Basic]) -> R<Basic> {
    chain(a, &[-1])
}

pub fn ge_q(a: &[Basic]) -> R<Basic> {
    chain(a, &[0, 1])
}

pub fn le_q(a: &[Basic]) -> R<Basic> {
    chain(a, &[-1, 0])
}

/// `IGtQ[u, n]`: `u` an integer greater than `n`.
pub fn i_gt_q(a: &[Basic]) -> R<Basic> {
    b(is_integer(&a[0]) && order(&a[0], &a[1], &[1])?)
}

pub fn i_lt_q(a: &[Basic]) -> R<Basic> {
    b(is_integer(&a[0]) && order(&a[0], &a[1], &[-1])?)
}

pub fn i_ge_q(a: &[Basic]) -> R<Basic> {
    b(is_integer(&a[0]) && order(&a[0], &a[1], &[0, 1])?)
}

pub fn i_le_q(a: &[Basic]) -> R<Basic> {
    b(is_integer(&a[0]) && order(&a[0], &a[1], &[-1, 0])?)
}

/// `LinearQ[u, x]`: a polynomial of degree 1 in `x` (on a list, every element).
pub fn linear_q(a: &[Basic]) -> R<Basic> {
    let x = &a[1];
    for u in items(&a[0]) {
        if poly_degree(&u, x)? != Some(1) {
            return b(false);
        }
    }
    b(true)
}

/// `PolyQ[u, x]`, `PolyQ[u, x, n]`, `PolyQ[u, x^v]`, `PolyQ[u, x^v, n]`.
pub fn poly_q(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let (w, var) = if matches!(x.head(), Head::Symbol(_)) {
        let w = if poly_degree(u, x)?.is_some() { u.clone() } else { together_expr(u)? };
        (w, x.clone())
    } else if x.is_pow() && matches!(x.args()[0].head(), Head::Symbol(_)) && !x.args()[1].has(&x.args()[0]) {
        match in_power_variable(u, x)? {
            Some(found) => found,
            None => match in_power_variable(&together_expr(u)?, x)? {
                Some(found) => found,
                None => return b(false),
            },
        }
    } else {
        return b(false);
    };
    let Some(deg) = poly_degree(&w, &var)? else { return b(false) };
    match a.get(2) {
        None => b(true),
        Some(n) => {
            let c = poly_coefficients(&w, &var)?.unwrap_or_default();
            let lead_nonzero = c.last().is_some_and(|l| *l != Basic::zero());
            b(Basic::int(deg) == *n && lead_nonzero)
        }
    }
}

/// `ProperPolyQ[u, x]`.
pub fn proper_poly_q(a: &[Basic]) -> R<Basic> {
    if !truth(&poly_q(&a[..2])?) {
        return b(false);
    }
    let c = crate::utils::coefficient(&[a[0].clone(), a[1].clone(), Basic::zero()])?;
    b(!is_zero(&c)?)
}

/// `BinomialQ[u, x]`, `BinomialQ[u, x, n]` (on a list, every element).
pub fn binomial_q(a: &[Basic]) -> R<Basic> {
    let x = &a[1];
    for u in items(&a[0]) {
        match binomial_parts(&u, x)? {
            None => return b(false),
            Some((_, _, n)) => {
                if let Some(want) = a.get(2) {
                    if n != *want {
                        return b(false);
                    }
                }
            }
        }
    }
    b(true)
}

/// `QuadraticQ[u, x]`.
pub fn quadratic_q(a: &[Basic]) -> R<Basic> {
    let x = &a[1];
    for u in items(&a[0]) {
        if !truth(&poly_q(&[u.clone(), x.clone(), Basic::int(2)])?) {
            return b(false);
        }
        let c = poly_coefficients(&u, x)?.or(poly_coefficients(&together_expr(&u)?, x)?).unwrap_or_default();
        if c.len() == 3 && c[0] == Basic::zero() && c[1] == Basic::zero() {
            return b(false);
        }
    }
    b(true)
}

/// `LinearMatchQ[u, x]`: `u` has the form `a + b x` (a, b free of x).
pub fn linear_match_q(a: &[Basic]) -> R<Basic> {
    let x = &a[1];
    b(items(&a[0]).iter().all(|u| {
        let terms: Vec<Basic> = if u.is_add() { u.args().to_vec() } else { vec![u.clone()] };
        let dep: Vec<&Basic> = terms.iter().filter(|t| t.has(x)).collect();
        dep.len() == 1 && linear_monomial(dep[0], x)
    }))
}

/// `QuadraticMatchQ[u, x]`: `a + b x + c x^2` or `a + c x^2`.
pub fn quadratic_match_q(a: &[Basic]) -> R<Basic> {
    let x = &a[1];
    b(items(&a[0]).iter().all(|u| {
        let terms: Vec<Basic> = if u.is_add() { u.args().to_vec() } else { vec![u.clone()] };
        let dep: Vec<&Basic> = terms.iter().filter(|t| t.has(x)).collect();
        match dep.as_slice() {
            [s] => square_monomial(s, x),
            [p, q] => (linear_monomial(p, x) && square_monomial(q, x)) || (linear_monomial(q, x) && square_monomial(p, x)),
            _ => false,
        }
    }))
}

/// `LinearPairQ[u, v, x]`.
pub fn linear_pair_q(a: &[Basic]) -> R<Basic> {
    let (u, v, x) = (&a[0], &a[1], &a[2]);
    let lin = |e: &Basic| -> R<bool> { Ok(poly_degree(e, x)? == Some(1)) };
    if !(lin(u)? && lin(v)? && u != x) {
        return b(false);
    }
    let c = |e: &Basic, k: i64| crate::utils::coefficient(&[e.clone(), x.clone(), Basic::int(k)]);
    let det = sub(&mul(&[c(u, 0)?, c(v, 1)?])?, &mul(&[c(u, 1)?, c(v, 0)?])?)?;
    b(is_zero(&det)?)
}

/// `RationalFunctionQ[u, x]`.
pub fn rational_function_q(a: &[Basic]) -> R<Basic> {
    b(is_rational_function(&a[0], &a[1]))
}

/// `PosQ[u]`: `u` is not 0 and has a positive form.
pub fn pos_q(a: &[Basic]) -> R<Basic> {
    b(is_pos(&a[0])?)
}

/// `NegQ[u]`.
pub fn neg_q(a: &[Basic]) -> R<Basic> {
    b(!is_pos(&a[0])? && !is_zero(&a[0])?)
}

/// `SimplerQ[u, v]`: `u` is simpler than `v`.
pub fn simpler_q(a: &[Basic]) -> R<Basic> {
    b(simpler(&a[0], &a[1])?)
}

/// `SumSimplerQ[u, v]`: `u + v` is simpler than `u`.
pub fn sum_simpler_q(a: &[Basic]) -> R<Basic> {
    let (u, v) = (&a[0], &a[1]);
    if let (Some(uu), Some(vv)) = (rational(u), rational(v)) {
        let zero = Rat::from(0);
        if *vv == zero {
            return b(false);
        }
        if *vv > zero {
            return b(*uu < Rat::from(-1));
        }
        return b(*uu >= -vv.clone());
    }
    b(sum_simpler_aux(&expand_expr(u)?, &expand_expr(v)?)?)
}

pub fn inverse_function_q(a: &[Basic]) -> R<Basic> {
    b(is_inverse_function(&a[0]))
}

/// `InverseFunctionFreeQ[u, x]`.
pub fn inverse_function_free_q(a: &[Basic]) -> R<Basic> {
    b(inverse_function_free(&a[0], &a[1]))
}

/// `IntegralFreeQ[u]`: no `Int` in `u`.
pub fn integral_free_q(a: &[Basic]) -> R<Basic> {
    fn free(u: &Basic) -> bool {
        undefined_name(u) != Some("Int") && u.args().iter().all(free)
    }
    b(free(&a[0]))
}

/// `ComplexFreeQ[u]`: no explicit complex number in `u`.
pub fn complex_free_q(a: &[Basic]) -> R<Basic> {
    fn free(u: &Basic) -> bool {
        !matches!(u.head(), Head::ImaginaryUnit) && u.args().iter().all(free)
    }
    b(free(&a[0]))
}

/// `IndependentQ[u, x]` (`FreeQ`).
pub fn independent_q(a: &[Basic]) -> R<Basic> {
    b(is_free(&a[0], &a[1]))
}

/// `BinomialMatchQ[u, x]`: `u` has the form `a + b x^n` (a, b, n free of x).
pub fn binomial_match_q(a: &[Basic]) -> R<Basic> {
    let x = &a[1];
    let monomial = |t: &Basic| -> bool {
        let is_power = |f: &Basic| f == x || (f.is_pow() && f.args()[0] == *x && !f.args()[1].has(x));
        if is_power(t) {
            return true;
        }
        t.is_mul() && {
            let dep: Vec<&Basic> = t.args().iter().filter(|f| f.has(x)).collect();
            dep.len() == 1 && is_power(dep[0])
        }
    };
    b(items(&a[0]).iter().all(|u| {
        let terms: Vec<Basic> = if u.is_add() { u.args().to_vec() } else { vec![u.clone()] };
        let dep: Vec<&Basic> = terms.iter().filter(|t| t.has(x)).collect();
        dep.len() == 1 && monomial(dep[0])
    }))
}

/// `TrinomialQ[u, x]`.
pub fn trinomial_q(a: &[Basic]) -> R<Basic> {
    let x = &a[1];
    for u in items(&a[0]) {
        if trinomial_parts(&u, x)?.is_none() || truth(&quadratic_q(&[u.clone(), x.clone()])?) {
            return b(false);
        }
        if u.is_pow() && u.args()[1] == Basic::int(2) && binomial_parts(&u.args()[0], x)?.is_some() {
            return b(false);
        }
    }
    b(true)
}

/// `AlgebraicFunctionQ[u, x, flag]`.
pub fn algebraic_function_q(a: &[Basic]) -> R<Basic> {
    let flag = a.get(2).is_some_and(truth);
    b(algebraic(&a[0], &a[1], flag))
}

/// `TrigQ[u]`: `u` is (an application of) a trig function.
pub fn trig_q(a: &[Basic]) -> R<Basic> {
    b(head_in(&a[0], TRIG))
}

/// `HyperbolicQ[u]`.
pub fn hyperbolic_q(a: &[Basic]) -> R<Basic> {
    b(head_in(&a[0], HYPERBOLIC))
}

/// `InertTrigQ[f, g, h]`: each argument is an inert trig function (or its head).
pub fn inert_trig_q(a: &[Basic]) -> R<Basic> {
    b(a.iter().all(is_inert_trig))
}

/// `InertTrigFreeQ[u]`: no inert trig function in `u`.
pub fn inert_trig_free_q(a: &[Basic]) -> R<Basic> {
    fn free(u: &Basic) -> bool {
        !is_inert_trig(u) && u.args().iter().all(free)
    }
    b(free(&a[0]))
}

/// `FractionalPowerFactorQ[u]`.
pub fn fractional_power_factor_q(a: &[Basic]) -> R<Basic> {
    b(fractional_power_factor(&a[0]))
}

/// `NiceSqrtQ[u]`.
pub fn nice_sqrt_q(a: &[Basic]) -> R<Basic> {
    let u = &a[0];
    if is_rational_number(u) {
        return b(crate::utils::gt_q(&[u.clone(), Basic::zero()]).map(|v| truth(&v))?);
    }
    b(!fractional_power_factor(&rt(&[u.clone(), Basic::int(2)])?))
}

/// `SimplerSqrtQ[u, v]`: `Rt[u, 2]` is simpler than `Rt[v, 2]`.
pub fn simpler_sqrt_q(a: &[Basic]) -> R<Basic> {
    let (u, v) = (&a[0], &a[1]);
    if lt0(v)? && !lt0(u)? {
        return b(true);
    }
    if lt0(u)? && !lt0(v)? {
        return b(false);
    }
    let su = rt(&[u.clone(), Basic::int(2)])?;
    let sv = rt(&[v.clone(), Basic::int(2)])?;
    if is_integer(&su) {
        return b(if is_integer(&sv) { lt_decided(&su, &sv)? } else { true });
    }
    if is_integer(&sv) {
        return b(false);
    }
    if is_rational_number(&su) {
        return b(if is_rational_number(&sv) { lt_decided(&su, &sv)? } else { true });
    }
    if is_rational_number(&sv) {
        return b(false);
    }
    let (lu, lv) = (leaf_count_of(&su), leaf_count_of(&sv));
    if is_pos(u)? {
        return b(if is_pos(v)? { lu < lv } else { true });
    }
    if is_pos(v)? {
        return b(false);
    }
    if lu != lv {
        return b(lu < lv);
    }
    b(v.compare(u) > 0)
}

// ─── trig ───────────────────────────────────────────────────────────────────

fn trig_or_hyperbolic_of_linear(u: &Basic, x: &Basic) -> R<Option<bool>> {
    use sympy_extras_core::core::basic::Function as F;
    const CIRC: &[F] = &[F::Sin, F::Cos, F::Tan, F::Cot, F::Sec, F::Csc];
    const HYP: &[F] = &[F::Sinh, F::Cosh, F::Tanh, F::Coth, F::Sech, F::Csch];
    if let Head::Function(f) = u.head() {
        if u.args().len() == 1 && poly_degree(&u.args()[0], x)? == Some(1) {
            if CIRC.contains(f) {
                return Ok(Some(true));
            }
            if HYP.contains(f) {
                return Ok(Some(false));
            }
        }
    }
    Ok(None)
}

/// `AlgebraicTrigFunctionQ[u, x]`.
pub fn algebraic_trig_function_q(a: &[Basic]) -> R<Basic> {
    b(algebraic_trig(&a[0], &a[1])?)
}

fn algebraic_trig(u: &Basic, x: &Basic) -> R<bool> {
    if u.args().is_empty() || trig_or_hyperbolic_of_linear(u, x)?.is_some() {
        return Ok(true);
    }
    if u.is_pow() && !u.args()[1].has(x) {
        return algebraic_trig(&u.args()[0], x);
    }
    if u.is_mul() || u.is_add() {
        for v in u.args() {
            if !algebraic_trig(v, x)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(false)
}

/// The value of `FunctionOfTrig[u, v, x]`: `Null` (no trig met yet), the
/// common linear argument, or `False`.
#[derive(Clone)]
enum OfTrig {
    Null,
    Arg(Basic),
    False,
}

fn function_of_trig_aux(u: &Basic, v: OfTrig, x: &Basic) -> R<OfTrig> {
    if u.args().is_empty() {
        return Ok(if u == x { OfTrig::False } else { v });
    }
    if let Some(circular) = trig_or_hyperbolic_of_linear(u, x)? {
        let arg = if circular { u.args()[0].clone() } else { mul(&[Basic::imaginary_unit(), u.args()[0].clone()])? };
        return Ok(match v {
            OfTrig::Null => OfTrig::Arg(arg),
            OfTrig::False => OfTrig::False,
            OfTrig::Arg(w) => {
                let co = |e: &Basic, k: i64| coefficient(&[e.clone(), x.clone(), Basic::int(k)]);
                let (a0, b0, c0, d0) = (co(&w, 0)?, co(&w, 1)?, co(&arg, 0)?, co(&arg, 1)?);
                let det = sub(&mul(&[a0.clone(), d0.clone()])?, &mul(&[b0.clone(), c0])?)?;
                let ratio = div(&b0, &d0)?;
                if is_zero(&det)? && matches!(ratio.head(), Head::Rational { .. }) {
                    let n = numerator(&[ratio])?;
                    OfTrig::Arg(add(&[div(&a0, &n)?, mul(&[div(&b0, &n)?, x.clone()])?])?)
                } else {
                    OfTrig::False
                }
            }
        });
    }
    if crate::expr::undefined_name(u).is_some_and(|n| matches!(n, "Int" | "D" | "Integrate" | "Subst")) {
        return Ok(OfTrig::False);
    }
    let mut w = v;
    for arg in u.args() {
        w = function_of_trig_aux(arg, w, x)?;
        if matches!(w, OfTrig::False) {
            return Ok(OfTrig::False);
        }
    }
    Ok(w)
}

/// `FunctionOfTrig[u, x]`: the linear argument `v` when `u` is a function of
/// trig functions of `v`, else `False`.
pub fn function_of_trig(a: &[Basic]) -> R<Basic> {
    let x = a.last().expect("x");
    Ok(match function_of_trig_aux(&activate(&a[0])?, OfTrig::Null, x)? {
        OfTrig::Arg(v) => v,
        _ => boolean(false),
    })
}

/// Whether `u` is `(c + d x)^m (a + b trig[e + f x])^n` (Rubi's first case of
/// `FunctionOfTrigOfLinearQ`).
fn power_times_trig_power(u: &Basic, x: &Basic) -> R<bool> {
    let factors: Vec<Basic> = if u.is_mul() { u.args().to_vec() } else { vec![u.clone()] };
    let mut trig = 0;
    for f in &factors {
        if !f.has(x) {
            continue;
        }
        let (base, e) = if f.is_pow() && !f.args()[1].has(x) { (f.args()[0].clone(), f.args()[1].clone()) } else { (f.clone(), Basic::one()) };
        let _ = e;
        if poly_degree(&base, x)? == Some(1) {
            continue;
        }
        // a + b trig[e + f x]
        let terms: Vec<Basic> = if base.is_add() { base.args().to_vec() } else { vec![base.clone()] };
        let dep: Vec<&Basic> = terms.iter().filter(|t| t.has(x)).collect();
        if dep.len() != 1 {
            return Ok(false);
        }
        let t = dep[0];
        let core = if t.is_mul() {
            let d: Vec<&Basic> = t.args().iter().filter(|g| g.has(x)).collect();
            if d.len() != 1 {
                return Ok(false);
            }
            d[0].clone()
        } else {
            t.clone()
        };
        if trig_or_hyperbolic_of_linear(&core, x)?.is_none() {
            return Ok(false);
        }
        trig += 1;
    }
    Ok(trig == 1)
}

/// `FunctionOfTrigOfLinearQ[u, x]`: `u` is a function of trig or hyperbolic
/// functions of one linear argument (or the product of a power of a linear
/// and a power of a binomial in one such function).
pub fn function_of_trig_of_linear_q(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    if power_times_trig_power(u, x)? {
        return b(true);
    }
    let of = function_of_trig_aux(u, OfTrig::Null, x)?;
    b(matches!(of, OfTrig::Arg(_)) && algebraic_trig(u, x)?)
}
