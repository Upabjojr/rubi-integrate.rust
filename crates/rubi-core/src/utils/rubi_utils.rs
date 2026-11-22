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
    let v = simplify_expr(&div(u, y)?)?;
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
    simplify_expr(&together_expr(&a[0])?)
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
    let v = simplify_expr(u)?;
    Ok(if leaf_count_of(&v) <= leaf_count_of(u) { v } else { u.clone() })
}

/// `PolynomialDivide[u, v, x]`: `quotient + remainder/v`.
pub fn polynomial_divide(a: &[Basic]) -> R<Basic> {
    let q = crate::utils::polynomial_quotient(a)?;
    let r = crate::utils::polynomial_remainder(a)?;
    Ok(add(&[q, div(&r, &a[1])?])?)
}
