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

/// `Expon[u, x]`: the degree of `u` in `x` (`Expon[u, x, Min]`: the lowest
/// exponent).
pub fn expon(a: &[Basic]) -> R<Basic> {
    exponent(&a[..a.len().min(3)])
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
    let (u, x) = (&a[0], &a[1]);
    let v = nonfree_factors(&[u.clone(), x.clone()])?;
    let w = core_together(&v, false, true)?;
    let v = if is_zero(&sub(&free_factors(&[w.clone(), x.clone()])?, &Basic::one())?)? { v } else { nonfree_factors(&[w, x.clone()])? };
    // RemoveContentAux: the factors common to the terms (sympy-extras-core's
    // `factor_terms`) dropped, then the sign of the first term made positive
    let mut v = v;
    if v.is_add() {
        let f = sympy_extras_core::core::exprtools::factor_terms(&v, false, false, false, false)?;
        let g = nonfree_factors(&[f, x.clone()])?;
        if g.is_add() {
            v = g;
        }
    }
    if v.is_add() && !is_pos(&v.args()[0])? {
        return Ok(mul(&[int(-1), v])?);
    }
    Ok(v)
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
        return expand_mma(&div(u, &n)?);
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
    expand_mma(u)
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
    let e = expand_mma(u)?;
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

/// `SimplifyIntegrand[u, x]`: `u` simplified and normalized
/// (`NormalizeIntegrandAux`, `NormalizeLeadTermSigns`) when that is simpler
/// or a different form.
pub fn simplify_integrand(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let v = normalize_lead_term_signs(&normalize_integrand_aux(&simplify_small(u)?, x)?)?;
    if (leaf_count_of(&v) as f64) < 0.8 * leaf_count_of(u) as f64 {
        return Ok(v);
    }
    Ok(if v != normalize_lead_term_signs(u)? { v } else { u.clone() })
}

/// `SignOfFactor[u]`: `(n, v)` with `u = n*v`, `n = ±1` and the lead terms
/// of the sum factors of `v` (raised to integer powers) positive.
fn sign_of_factor(u: &Basic) -> R<(i32, Basic)> {
    let neg = |e: &Basic| mul(&[int(-1), e.clone()]);
    let lead_negative = |s: &Basic| -> R<bool> {
        Ok(s.is_add() && rational(&numeric_factor_of(&s.args()[0])?).is_some_and(|r| *r < Rat::from(0)))
    };
    if rational(u).is_some_and(|r| *r < Rat::from(0)) || lead_negative(u)? {
        return Ok((-1, neg(u)?));
    }
    if u.is_pow() && rational(&u.args()[1]).is_some_and(|r| r.is_int()) && lead_negative(&u.args()[0])? {
        let n = &u.args()[1];
        let odd = rational(n).is_some_and(|r| (sympy_extras_core::numbers::numer(r) % Int::from(2)) != Int::from(0));
        return Ok((if odd { -1 } else { 1 }, pow(&neg(&u.args()[0])?, n)?));
    }
    if u.is_mul() {
        let (mut sign, mut vs) = (1, Vec::new());
        for f in u.args() {
            let (s, v) = sign_of_factor(f)?;
            sign *= s;
            vs.push(v);
        }
        return Ok((sign, mul(&vs)?));
    }
    Ok((1, u.clone()))
}

/// `AbsorbMinusSign[u]`: `-u`, the sign absorbed by a sum factor (or a sum
/// raised to an odd power) when there is one.
fn absorb_minus_sign(u: &Basic) -> R<Basic> {
    let fs = if u.is_mul() { u.args().to_vec() } else { vec![u.clone()] };
    for (i, f) in fs.iter().enumerate() {
        let odd_sum = f.is_pow()
            && f.args()[0].is_add()
            && rational(&f.args()[1]).is_some_and(|r| r.is_int() && (sympy_extras_core::numbers::numer(r) % Int::from(2)) != Int::from(0));
        if f.is_add() || odd_sum {
            let mut gs = fs.clone();
            gs[i] = if f.is_add() {
                mul(&[int(-1), f.clone()])?
            } else {
                pow(&mul(&[int(-1), f.args()[0].clone()])?, &f.args()[1])?
            };
            return Ok(mul(&gs)?);
        }
    }
    Ok(mul(&[int(-1), u.clone()])?)
}

/// `NormalizeLeadTermSigns[u]`.
pub fn normalize_lead_term_signs(u: &Basic) -> R<Basic> {
    let (s, v) = sign_of_factor(u)?;
    if s == 1 { Ok(v) } else { absorb_minus_sign(&v) }
}

/// `MonomialExponent[u, x]` of a monomial `a*x^n`.
fn monomial_exponent(u: &Basic, x: &Basic) -> R<Basic> {
    if is_free(u, x) {
        return Ok(Basic::zero());
    }
    let w = nonfree_factors(&[u.clone(), x.clone()])?;
    if w == *x {
        return Ok(Basic::one());
    }
    if w.is_pow() && w.args()[0] == *x {
        return Ok(w.args()[1].clone());
    }
    Err(RubiError::Type(format!("MonomialExponent of {u:?}")))
}

/// `MinimumMonomialExponent[u, x]` of a sum of monomials.
fn minimum_monomial_exponent(u: &Basic, x: &Basic) -> R<Basic> {
    let mut n = monomial_exponent(&u.args()[0], x)?;
    for t in &u.args()[1..] {
        let m = monomial_exponent(t, x)?;
        if is_pos(&sub(&n, &m)?)? {
            n = m;
        }
    }
    Ok(n)
}

fn is_monomial_sum(u: &Basic, x: &Basic) -> R<bool> {
    if !u.is_add() {
        return Ok(false);
    }
    for t in u.args() {
        if !truth(&monomial_q(&[t.clone(), x.clone()])?) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `UnifySum[u, x]`: the terms of `u` with the same factors of `x` collected.
fn unify_sum(u: &Basic, x: &Basic) -> R<Basic> {
    if !u.is_add() {
        return Ok(u.clone());
    }
    let mut lst: Vec<Basic> = Vec::new();
    for term in u.args().iter().rev() {
        // UnifyTerm[term, lst]
        let mut merged = false;
        for l in lst.iter_mut() {
            let tmp = simplify_small(&div(l, term)?)?;
            if is_free(&tmp, x) {
                *l = mul(&[add(&[Basic::one(), tmp])?, term.clone()])?;
                merged = true;
                break;
            }
        }
        if !merged {
            lst.insert(0, term.clone());
        }
    }
    Ok(add(&lst)?)
}

/// `NormalizeIntegrandFactorBase[u, x]`.
fn normalize_integrand_factor_base(u: &Basic, x: &Basic) -> R<Basic> {
    // x^m*(sum): the monomial distributed over the sum
    if u.is_mul() && u.args().len() == 2 {
        for (f, g) in [(&u.args()[0], &u.args()[1]), (&u.args()[1], &u.args()[0])] {
            let monomial = f == x || (f.is_pow() && f.args()[0] == *x && is_free(&f.args()[1], x));
            if monomial && g.is_add() {
                let ts: Vec<Basic> = g.args().iter().map(|t| mul(&[f.clone(), t.clone()])).collect::<Result<_, _>>()?;
                return normalize_integrand_factor_base(&add(&ts)?, x);
            }
        }
    }
    let ux = [u.clone(), x.clone()];
    if truth(&binomial_q(&ux)?) {
        return if truth(&binomial_match_q(&ux)?) { Ok(u.clone()) } else { expand_to_sum(&ux) };
    }
    if truth(&trinomial_q(&ux)?) {
        return if truth(&trinomial_match_q(&ux)?) { Ok(u.clone()) } else { expand_to_sum(&ux) };
    }
    if u.is_mul() {
        let fs: Vec<Basic> = u.args().iter().map(|f| normalize_integrand_factor(f, x)).collect::<R<_>>()?;
        return Ok(mul(&fs)?);
    }
    if poly_degree(u, x)?.is_some_and(|d| d <= 4) {
        return expand_to_sum(&ux);
    }
    if u.is_add() {
        let v = together_simplify(&[u.clone()])?;
        let monomial_times_sum = v.is_mul() && {
            let w = nonfree_factors(&[v.clone(), x.clone()])?;
            w.is_mul() && w.args().iter().any(|f| f.is_add())
        };
        if v.is_add() || monomial_times_sum || leaf_count_of(&v) > leaf_count_of(u) + 2 {
            return unify_sum(u, x);
        }
        return normalize_integrand_factor_base(&v, x);
    }
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    let args: Vec<Basic> = u.args().iter().map(|f| normalize_integrand_factor(f, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `NormalizeIntegrandFactor[u, x]`.
fn normalize_integrand_factor(u: &Basic, x: &Basic) -> R<Basic> {
    if u.is_pow() && is_free(&u.args()[1], x) {
        let bas = normalize_integrand_factor_base(&u.args()[0], x)?;
        let deg = &u.args()[1];
        if rational(deg).is_some_and(|r| r.is_int()) && is_monomial_sum(&bas, x)? {
            let min = minimum_monomial_exponent(&bas, x)?;
            let xm = pow(x, &min)?;
            let ts: Vec<Basic> = bas.args().iter().map(|t| simplify_small(&div(t, &xm)?)).collect::<R<_>>()?;
            return Ok(mul(&[pow(x, &mul(&[min, deg.clone()])?)?, pow(&add(&ts)?, deg)?])?);
        }
        return Ok(pow(&bas, deg)?);
    }
    if u.is_pow() && is_free(&u.args()[0], x) {
        return Ok(pow(&u.args()[0], &normalize_integrand_factor_base(&u.args()[1], x)?)?);
    }
    let bas = normalize_integrand_factor_base(u, x)?;
    if is_monomial_sum(&bas, x)? {
        let min = minimum_monomial_exponent(&bas, x)?;
        let xm = pow(x, &min)?;
        let ts: Vec<Basic> = bas.args().iter().map(|t| div(t, &xm)).collect::<Result<_, _>>()?;
        return Ok(mul(&[xm, add(&ts)?])?);
    }
    Ok(bas)
}

/// `NormalizeIntegrandAux[u, x]` (`MergeMonomials` not ported: the identity).
fn normalize_integrand_aux(u: &Basic, x: &Basic) -> R<Basic> {
    if u.is_add() {
        let ts: Vec<Basic> = u.args().iter().map(|t| normalize_integrand_aux(t, x)).collect::<R<_>>()?;
        return Ok(add(&ts)?);
    }
    if u.is_mul() {
        let fs: Vec<Basic> = u.args().iter().map(|f| normalize_integrand_factor(f, x)).collect::<R<_>>()?;
        return Ok(mul(&fs)?);
    }
    normalize_integrand_factor(u, x)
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
    expand_mma(&reduced)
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

/// The factors `x^m` (`m` free of `x`) of a product `u`, each with its
/// exponent and the product of the other factors (Mathematica's
/// `x_^m_.*u_` against a `Times`).
fn power_of_x_factors(u: &Basic, x: &Basic) -> R<Vec<(Basic, Basic)>> {
    let mut out = Vec::new();
    if !u.is_mul() {
        return Ok(out);
    }
    let fs = u.args();
    for (i, f) in fs.iter().enumerate() {
        let m = if f == x {
            Basic::one()
        } else if f.is_pow() && f.args()[0] == *x && is_free(&f.args()[1], x) {
            f.args()[1].clone()
        } else {
            continue;
        };
        let rest: Vec<Basic> = fs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, g)| g.clone()).collect();
        out.push((m, mul(&rest)?));
    }
    Ok(out)
}

/// A product `u` as its factors free of `x` and the rest (`a_*u_` with
/// `FreeQ[a, x]`), when some factor is free of `x`.
fn free_factor_split(u: &Basic, x: &Basic) -> R<Option<(Basic, Basic)>> {
    if !u.is_mul() {
        return Ok(None);
    }
    let (free, rest): (Vec<Basic>, Vec<Basic>) = u.args().iter().cloned().partition(|f| is_free(f, x));
    if free.is_empty() || rest.is_empty() {
        return Ok(None);
    }
    Ok(Some((mul(&free)?, mul(&rest)?)))
}

/// `GeneralizedBinomialParts[u, x]`: `{a, b, n, q}` for `u` equivalent to
/// `a x^q + b x^n` (`n - q` positive), else `None`.
pub fn generalized_binomial_parts(u: &Basic, x: &Basic) -> R<Option<[Basic; 4]>> {
    use crate::rule::pat::{lit, opt, plus, power, times};
    let pint = crate::rule::pat::int;
    let found = std::cell::RefCell::new(None);
    let xp = x.clone();
    let p = move || {
        plus(vec![
            times(vec![opt("a", pint(1)), power(lit(xp.clone()), opt("q", pint(1)))]),
            times(vec![opt("b", pint(1)), power(lit(xp.clone()), opt("n", pint(1)))]),
        ])
    };
    match_q(u, p, |b| {
        let v = [b.get("a")?, b.get("b")?, b.get("n")?, b.get("q")?];
        if v.iter().all(|e| is_free(e, x)) && is_pos(&sub(&v[2], &v[3])?)? {
            *found.borrow_mut() = Some(v);
            return Ok(true);
        }
        Ok(false)
    })?;
    if let Some(v) = found.into_inner() {
        return Ok(Some(v));
    }
    if let Some((a, w)) = free_factor_split(u, x)? {
        if let Some([p, q, n, m]) = generalized_binomial_parts(&w, x)? {
            return Ok(Some([mul(&[a.clone(), p])?, mul(&[a, q])?, n, m]));
        }
    }
    for (m, w) in power_of_x_factors(u, x)? {
        if let Some([a, b, n, q]) = generalized_binomial_parts(&w, x)? {
            let (mn, mq) = (add(&[m.clone(), n])?, add(&[m.clone(), q])?);
            if !is_zero(&mn)? && !is_zero(&mq)? {
                return Ok(Some([a, b, mn, mq]));
            }
        }
    }
    for (m, w) in power_of_x_factors(u, x)? {
        if let Some((a, b, n)) = binomial_parts(&w, x)? {
            let mn = add(&[m.clone(), n])?;
            if !is_zero(&mn)? {
                return Ok(Some([a, b, mn, m]));
            }
        }
    }
    Ok(None)
}

/// `GeneralizedTrinomialParts[u, x]`: `{a, b, c, n, q}` for `u` equivalent
/// to `a x^q + b x^n + c x^(2n-q)`, else `None`.
pub fn generalized_trinomial_parts(u: &Basic, x: &Basic) -> R<Option<[Basic; 5]>> {
    use crate::rule::pat::{lit, opt, plus, power, times};
    let pint = crate::rule::pat::int;
    let found = std::cell::RefCell::new(None);
    let xp = x.clone();
    let p = move || {
        plus(vec![
            times(vec![opt("a", pint(1)), power(lit(xp.clone()), opt("q", pint(1)))]),
            times(vec![opt("b", pint(1)), power(lit(xp.clone()), opt("n", pint(1)))]),
            times(vec![opt("c", pint(1)), power(lit(xp.clone()), opt("r", pint(1)))]),
        ])
    };
    match_q(u, p, |b| {
        let v = [b.get("a")?, b.get("b")?, b.get("c")?, b.get("n")?, b.get("q")?];
        let r = b.get("r")?;
        let two_n_q = sub(&mul(&[int(2), v[3].clone()])?, &v[4])?;
        if v.iter().all(|e| is_free(e, x)) && is_zero(&sub(&r, &two_n_q)?)? {
            *found.borrow_mut() = Some(v);
            return Ok(true);
        }
        Ok(false)
    })?;
    if let Some(v) = found.into_inner() {
        return Ok(Some(v));
    }
    if let Some((a, w)) = free_factor_split(u, x)? {
        if let Some([p, q, r, n, m]) = generalized_trinomial_parts(&w, x)? {
            return Ok(Some([mul(&[a.clone(), p])?, mul(&[a.clone(), q])?, mul(&[a, r])?, n, m]));
        }
    }
    if let Some(c) = poly_coefficients(u, x)? {
        let mut ks = Vec::new();
        for (k, ck) in c.iter().enumerate() {
            if !is_zero(ck)? {
                ks.push(k);
            }
        }
        if let [k1, k2, k3] = ks[..] {
            if k1 != 0 && k3 + k1 == 2 * k2 {
                let n = |k: usize| Basic::int(k as i64);
                return Ok(Some([c[k1].clone(), c[k2].clone(), c[k3].clone(), n(k2), n(k1)]));
            }
        }
        return Ok(None);
    }
    for (m, w) in power_of_x_factors(u, x)? {
        if let Some([a, b, c, n, q]) = generalized_trinomial_parts(&w, x)? {
            let (mn, mq) = (add(&[m.clone(), n])?, add(&[m.clone(), q])?);
            if !is_zero(&mn)? && !is_zero(&mq)? {
                return Ok(Some([a, b, c, mn, mq]));
            }
        }
    }
    for (m, w) in power_of_x_factors(u, x)? {
        if let Some([a, b, c, n]) = trinomial_parts(&w, x)? {
            let mn = add(&[m.clone(), n])?;
            if !is_zero(&mn)? {
                return Ok(Some([a, b, c, mn, m]));
            }
        }
    }
    Ok(None)
}

/// `GeneralizedBinomialQ[u, x]`.
pub fn generalized_binomial_q(a: &[Basic]) -> R<Basic> {
    each_item(&a[0], &|u| Ok(generalized_binomial_parts(u, &a[1])?.is_some()))
}

/// `GeneralizedTrinomialQ[u, x]`.
pub fn generalized_trinomial_q(a: &[Basic]) -> R<Basic> {
    each_item(&a[0], &|u| Ok(generalized_trinomial_parts(u, &a[1])?.is_some()))
}

/// `PowerOfLinearMatchQ[u, x]`: `u` matches `(a + b*x)^m` with `b != 0`.
pub fn power_of_linear_match_q(a: &[Basic]) -> R<Basic> {
    use crate::rule::pat::{lit, opt, plus, power, times};
    let pint = crate::rule::pat::int;
    let x = a[1].clone();
    each_item(&a[0], &|u| {
        let xp = x.clone();
        let p = move || {
            power(plus(vec![opt("a", pint(0)), times(vec![opt("b", pint(1)), lit(xp.clone())])]), opt("m", pint(1)))
        };
        let x = x.clone();
        let r = match_q(u, p, move |b| {
            let (a, bb, m) = (b.get("a")?, b.get("b")?, b.get("m")?);
            Ok(is_free(&a, &x) && is_free(&bb, &x) && is_free(&m, &x) && !is_zero(&bb)?)
        })?;
        Ok(truth(&r))
    })
}

/// `NormalizePowerOfLinear[u, x]`: `u` (a power of a linear) as
/// `(a + b*x)^m`, via sympy-extras-core's square-free factorization.
pub fn normalize_power_of_linear(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let v = sympy_extras_core::polys::polytools::sqf(u, &[], false)?;
    if v.is_pow() && is_free(&v.args()[1], x) && truth(&linear_q(&[v.args()[0].clone(), x.clone()])?) {
        return Ok(pow(&expand_to_sum(&[v.args()[0].clone(), x.clone()])?, &v.args()[1])?);
    }
    expand_to_sum(&[v, x.clone()])
}

fn polynomial_in_aux(u: &Basic, v: &Basic, x: &Basic) -> R<bool> {
    if u == v {
        return Ok(true);
    }
    if u.args().is_empty() {
        return Ok(u != x);
    }
    let pos_int = |e: &Basic| rational(e).is_some_and(|r| r.is_int() && *r > Rat::from(0));
    if u.is_pow() {
        if v.is_pow() && u.args()[0] == v.args()[0] {
            return Ok(pos_int(&div(&u.args()[1], &v.args()[1])?));
        }
        return Ok(pos_int(&u.args()[1]) && polynomial_in_aux(&u.args()[0], v, x)?);
    }
    if u.is_add() || u.is_mul() {
        for w in u.args() {
            if !polynomial_in_aux(w, v, x)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(false)
}

/// `PolynomialInQ[u, v, x]`: `u` is a polynomial in `v` (`v` stripped of
/// its terms and factors free of `x`).
pub fn polynomial_in_q(a: &[Basic]) -> R<Basic> {
    let (u, v, x) = (&a[0], &a[1], &a[2]);
    let w = nonfree_factors(&[nonfree_terms(&[v.clone(), x.clone()])?, x.clone()])?;
    Ok(boolean(polynomial_in_aux(u, &w, x)?))
}

/// `PseudoBinomialParts[u, x]`: `{a, 1, c, d, n}` for a polynomial `u` of
/// degree `n > 2` equal to `a + (c + d*x)^n`.
fn pseudo_binomial_parts(u: &Basic, x: &Basic) -> R<Option<[Basic; 5]>> {
    let Some(n) = poly_degree(u, x)? else { return Ok(None) };
    if n <= 2 {
        return Ok(None);
    }
    let nb = Basic::int(n);
    let d = rt(&[coefficient(&[u.clone(), x.clone(), nb.clone()])?, nb.clone()])?;
    let c = div(
        &coefficient(&[u.clone(), x.clone(), Basic::int(n - 1)])?,
        &mul(&[nb.clone(), pow(&d, &Basic::int(n - 1))?])?,
    )?;
    let lin = add(&[c.clone(), mul(&[d.clone(), x.clone()])?])?;
    let a = simplify_small(&sub(u, &pow(&lin, &nb)?)?)?;
    if !is_zero(&a)? && is_free(&a, x) {
        return Ok(Some([a, Basic::one(), c, d, nb]));
    }
    Ok(None)
}

/// `PseudoBinomialPairQ[u, v, x]`: `u` and `v` are `a + (c + d*x)^n` and
/// `b + (c + d*x)^n` for the same `c`, `d` and `n`.
pub fn pseudo_binomial_pair_q(a: &[Basic]) -> R<Basic> {
    let (Some(p), Some(q)) = (pseudo_binomial_parts(&a[0], &a[2])?, pseudo_binomial_parts(&a[1], &a[2])?) else {
        return Ok(fls());
    };
    Ok(boolean(p[2..] == q[2..]))
}

/// `PolyGCD[u, v, x]`: the factors with `x` of sympy-extras-core's
/// `gcd_expr` of `u` and `v` (Mathematica's `PolynomialGCD` over all their
/// symbols).
pub fn poly_gcd(a: &[Basic]) -> R<Basic> {
    let g = sympy_extras_core::polys::polytools::gcd_expr(&a[0], &a[1], &[])?;
    // the content as a factor (sympy-extras-core's `factor_terms`)
    let g = sympy_extras_core::core::exprtools::factor_terms(&g, false, false, false, false)?;
    nonfree_factors(&[g, a[2].clone()])
}

/// `Quotient[m, n]`: `Floor[m/n]`.
pub fn quotient(a: &[Basic]) -> R<Basic> {
    floor(&[div(&a[0], &a[1])?])
}

/// `FractionalPart[u]`: as `FracPart` (Mathematica's `FractionalPart` keeps
/// the sign of `u`, as `FracPart` does).
pub fn fractional_part(a: &[Basic]) -> R<Basic> {
    frac_part(a)
}

/// `SubstPower[u, x, n]`: `u` with `x^n` for `x` (and `x^(n*m)` for `x^m`).
pub fn subst_power(a: &[Basic]) -> R<Basic> {
    let (u, x, n) = (&a[0], &a[1], &a[2]);
    if u.args().is_empty() {
        return Ok(if u == x { pow(x, n)? } else { u.clone() });
    }
    if u.is_pow() && u.args()[0] == *x && is_free(&u.args()[1], x) {
        return Ok(pow(x, &mul(&[n.clone(), u.args()[1].clone()])?)?);
    }
    let args: Vec<Basic> = u.args().iter().map(|v| subst_power(&[v.clone(), x.clone(), n.clone()])).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `RationalFunctionFactors[u, x]`: the product of the factors of `u` that
/// are rational functions of `x`.
pub fn rational_function_factors(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let fs = if u.is_mul() { u.args().to_vec() } else { vec![u.clone()] };
    let keep: Vec<Basic> = fs.into_iter().filter(|f| is_rational_function(f, x)).collect();
    Ok(mul(&keep)?)
}

/// `NonrationalFunctionFactors[u, x]`: the other factors of `u`.
pub fn nonrational_function_factors(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let fs = if u.is_mul() { u.args().to_vec() } else { vec![u.clone()] };
    let keep: Vec<Basic> = fs.into_iter().filter(|f| !is_rational_function(f, x)).collect();
    Ok(mul(&keep)?)
}

/// `RationalFunctionExpand[u, x]`: the expansion of `u` (a rational
/// function times other factors) into a sum.
pub fn rational_function_expand(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    // u_*v_^n_ with n a fraction and v not x: expand u, keep v^n as a factor
    if u.is_mul() {
        for (i, f) in u.args().iter().enumerate() {
            if f.is_pow() && f.args()[0] != *x && rational(&f.args()[1]).is_some_and(|r| !r.is_int()) {
                let rest: Vec<Basic> = u.args().iter().enumerate().filter(|(j, _)| *j != i).map(|(_, g)| g.clone()).collect();
                let w = rational_function_expand(&[mul(&rest)?, x.clone()])?;
                return times_each(&w, f);
            }
        }
    }
    let v = expand_integrand(&[u.clone(), x.clone()])?;
    if v != *u && !rational_function_expand_exception(u, x)? {
        return Ok(v);
    }
    let v = expand_integrand(&[rational_function_factors(a)?, x.clone()])?;
    let w = nonrational_function_factors(a)?;
    times_each(&v, &w)
}

/// `w` times each term of the sum `v` (or times `v`).
fn times_each(v: &Basic, w: &Basic) -> R<Basic> {
    if v.is_add() {
        let ts: Vec<Basic> = v.args().iter().map(|t| mul(&[t.clone(), w.clone()])).collect::<Result<_, _>>()?;
        return Ok(add(&ts)?);
    }
    Ok(mul(&[v.clone(), w.clone()])?)
}

/// `MatchQ[u, x^m_.*(c_+d_.*x)^p_/(a_+b_.*x^n_) /; FreeQ[{a,b,c,d,p},x] && IntegersQ[m,n] && m==n-1]`.
fn rational_function_expand_exception(u: &Basic, x: &Basic) -> R<bool> {
    use crate::rule::pat::{dot, lit, opt, plus, power, times};
    let pint = crate::rule::pat::int;
    let xp = x.clone();
    let p = move || {
        times(vec![
            power(lit(xp.clone()), opt("m", pint(1))),
            power(plus(vec![dot("c"), times(vec![opt("d", pint(1)), lit(xp.clone())])]), dot("p")),
            power(plus(vec![dot("a"), times(vec![opt("b", pint(1)), power(lit(xp.clone()), dot("n"))])]), pint(-1)),
        ])
    };
    let r = match_q(u, p, |b| {
        for v in ["a", "b", "c", "d", "p"] {
            if !is_free(&b.get(v)?, x) {
                return Ok(false);
            }
        }
        let (m, n) = (b.get("m")?, b.get("n")?);
        let ints = rational(&m).is_some_and(|r| r.is_int()) && rational(&n).is_some_and(|r| r.is_int());
        Ok(ints && is_zero(&sub(&m, &sub(&n, &Basic::one())?)?)?)
    })?;
    Ok(truth(&r))
}

/// For `s = a*x + b*u^n` (`a`, `b` free of `x`): `(u, n)`.
fn euler_base(s: &Basic, x: &Basic) -> R<Option<(Basic, Basic)>> {
    if !s.is_add() || s.args().len() != 2 {
        return Ok(None);
    }
    for (t1, t2) in [(&s.args()[0], &s.args()[1]), (&s.args()[1], &s.args()[0])] {
        if !is_free(&div(t1, x)?, x) {
            continue;
        }
        let w = if t2.is_mul() { nonfree_factors(&[t2.clone(), x.clone()])? } else { t2.clone() };
        if w.is_pow() {
            return Ok(Some((w.args()[0].clone(), w.args()[1].clone())));
        }
    }
    Ok(None)
}

/// `EulerIntegrandQ[u, x]`: an Euler substitution should integrate `u`.
pub fn euler_integrand_q(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let half_int = |e: &Basic| -> R<bool> { Ok(rational(&add(&[e.clone(), half()])?).is_some_and(|r| r.is_int())) };
    let int = |e: &Basic| rational(e).is_some_and(|r| r.is_int());
    let neg_int = |e: &Basic| rational(e).is_some_and(|r| r.is_int() && *r < Rat::from(0));
    let quadratic = |e: &Basic| -> R<bool> { Ok(truth(&quadratic_q(&[e.clone(), x.clone()])?)) };
    let binomial = |e: &Basic| -> R<bool> { Ok(truth(&binomial_q(&[e.clone(), x.clone()])?)) };
    let p_ok = |p: &Basic, w: &Basic| -> R<bool> { Ok(rational(p).is_none() || (neg_int(p) && !binomial(w)?)) };
    // (a*x + b*u^n)^p
    let euler_power = |f: &Basic| -> R<Option<(Basic, Basic, Basic)>> {
        if !f.is_pow() {
            return Ok(None);
        }
        Ok(euler_base(&f.args()[0], x)?.map(|(w, n)| (w, n, f.args()[1].clone())))
    };
    if let Some((w, n, p)) = euler_power(u)? {
        if half_int(&n)? && quadratic(&w)? && p_ok(&p, &w)? {
            return Ok(tru());
        }
    }
    if u.is_mul() && u.args().len() == 2 {
        for (f, g) in [(&u.args()[0], &u.args()[1]), (&u.args()[1], &u.args()[0])] {
            // v^m*(a*x + b*u^n)^p with u == v
            if let Some((w, n, p)) = euler_power(f)? {
                let (v, m) = if g.is_pow() { (g.args()[0].clone(), g.args()[1].clone()) } else { (g.clone(), Basic::one()) };
                if is_zero(&sub(&v, &w)?)? && int(&mul(&[Basic::int(2), m])?) && half_int(&n)? && quadratic(&w)? && p_ok(&p, &w)? {
                    return Ok(tru());
                }
            }
            // u^n*v^p
            if f.is_pow() && g.is_pow() {
                let (w, n, v, p) = (&f.args()[0], &f.args()[1], &g.args()[0], &g.args()[1]);
                if neg_int(p) && half_int(n)? && quadratic(w)? && quadratic(v)? && !binomial(v)? {
                    return Ok(tru());
                }
            }
        }
    }
    Ok(fls())
}

/// `Integral[u, x]`: Rubi's older name of `Unintegrable`.
pub fn integral(a: &[Basic]) -> R<Basic> {
    unintegrable(a)
}

/// `Part[e, i, j, ...]`: `e[[i, j, ...]]` (1-based, negative from the end;
/// for a non-list the arguments in sympy-extras-core's order).
pub fn part(a: &[Basic]) -> R<Basic> {
    let mut e = a[0].clone();
    for k in &a[1..] {
        let i = rational(k)
            .filter(|r| r.is_int())
            .and_then(|r| sympy_extras_core::numbers::numer(r).to_string().parse::<i64>().ok())
            .ok_or_else(|| RubiError::Type(format!("Part index {k:?}")))?;
        let n = e.args().len() as i64;
        let j = if i > 0 { i - 1 } else { n + i };
        if i == 0 || j < 0 || j >= n {
            return Err(RubiError::Type(format!("Part {i} of {n} arguments")));
        }
        e = e.args()[j as usize].clone();
    }
    Ok(e)
}

/// `ExpandLinearProduct[v, u, a, b, x]`: `v*u` with the polynomial `u`
/// expanded in powers of `a + b*x`.
pub fn expand_linear_product(a: &[Basic]) -> R<Basic> {
    let (v, u, x) = (&a[0], &a[1], &a[4]);
    let (a, b) = (&a[2], &a[3]);
    let shifted = replace_all(u, vec![(x.clone(), div(&sub(x, a)?, b)?)])?;
    let Some(cs) = poly_coefficients(&shifted, x)? else {
        return Err(RubiError::Type("ExpandLinearProduct of a non-polynomial".into()));
    };
    let lin = add(&[a.clone(), mul(&[b.clone(), x.clone()])?])?;
    let mut ts = Vec::new();
    for (i, c) in cs.iter().enumerate() {
        // SimplifyTerm: Simplify, then Together
        let c = core_together(&simplify_small(c)?, false, true)?;
        ts.push(mul(&[v.clone(), c, pow(&lin, &int(i as i64))?])?);
    }
    Ok(add(&ts)?)
}

/// `IntTerm[u, x]`: the antiderivative of `c*(a + b*x)^m` (`u` a sum of
/// such terms), else `FreeFactors[u, x]*Int[NonfreeFactors[u, x], x]`.
fn int_term(u: &Basic, x: &Basic) -> R<Basic> {
    if u.is_add() {
        let ts: Vec<Basic> = u.args().iter().map(|t| int_term(t, x)).collect::<R<_>>()?;
        return Ok(add(&ts)?);
    }
    let c = free_factors(&[u.clone(), x.clone()])?;
    let w = nonfree_factors(&[u.clone(), x.clone()])?;
    let (v, m) = if w.is_pow() && is_free(&w.args()[1], x) { (w.args()[0].clone(), w.args()[1].clone()) } else { (w.clone(), Basic::one()) };
    if !truth(&linear_q(&[v.clone(), x.clone()])?) {
        return Ok(mul(&[c, super::int(&[w, x.clone()])?])?);
    }
    let v = cancel(&[v])?;
    let c1 = coefficient(&[v.clone(), x.clone(), Basic::one()])?;
    if is_zero(&add(&[m.clone(), Basic::one()])?)? {
        let log = sympy_extras_core::functions::apply_function(Function::Log, &[remove_content(&[v, x.clone()])?])?;
        return simp(&[div(&mul(&[c, log])?, &c1)?, x.clone()]);
    }
    if is_zero(&sub(&m, &Basic::one())?)? && is_zero(&sub(&c, &Basic::one())?)? && v.is_add() {
        return int_sum(&[v, x.clone()]);
    }
    let m1 = add(&[m, Basic::one()])?;
    simp(&[div(&mul(&[c, pow(&v, &m1)?])?, &mul(&[c1, m1])?)?, x.clone()])
}

/// `IntSum[u, x]`: the antiderivative of a sum of terms `c*(a + b*x)^m`.
pub fn int_sum(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let free = simp(&[mul(&[free_terms(&[u.clone(), x.clone()])?, x.clone()])?, x.clone()])?;
    Ok(add(&[free, int_term(&nonfree_terms(&[u.clone(), x.clone()])?, x)?])?)
}

/// `FunctionOfLog[u, v, n, x]`: `u` with `x` for `Log[v]` (`v = b*x^n`).
fn function_of_log_aux(u: &Basic, v: Option<Basic>, n: Option<Basic>, x: &Basic) -> R<Option<(Basic, Option<Basic>, Option<Basic>)>> {
    if u.args().is_empty() {
        return Ok(if u == x { None } else { Some((u.clone(), v, n)) });
    }
    if matches!(u.head(), Head::Derivative | Head::Integral) {
        return Ok(None);
    }
    if matches!(u.head(), Head::Function(Function::Log)) && u.args().len() == 1 {
        if let Some((a0, _, k)) = binomial_parts(&u.args()[0], x)? {
            if is_zero(&a0)? {
                return Ok(match &v {
                    Some(w) if *w != u.args()[0] => None,
                    _ => Some((x.clone(), Some(u.args()[0].clone()), Some(k))),
                });
            }
        }
    }
    let (mut v, mut n, mut out) = (v, n, Vec::new());
    for w in u.args() {
        match function_of_log_aux(w, v, n, x)? {
            Some((e, v2, n2)) => {
                out.push(e);
                v = v2;
                n = n2;
            }
            None => return Ok(None),
        }
    }
    Ok(Some((sympy_extras_core::core::function::rebuild_evaluated(u, out)?, v, n)))
}

/// `FunctionOfLog[u, x]`: for `u` a function of `Log[b*x^n]`, `{f(x), b*x^n,
/// n}` with `u = f(Log[b*x^n])`; else `False`.
pub fn function_of_log(a: &[Basic]) -> R<Basic> {
    match function_of_log_aux(&a[0], None, None, &a[1])? {
        Some((e, Some(v), Some(n))) => Ok(list(vec![e, v, n])),
        _ => Ok(fls()),
    }
}

/// `ExpandTrigExpand[u, F, v, m, n, x]`: `u` times the terms of
/// `Expand[TrigExpand[F[n*x]]^m]` with `v` for `x` (the trig expansion is
/// sympy-extras-core's `expand` with the `trig` hint).
pub fn expand_trig_expand(a: &[Basic]) -> R<Basic> {
    let (u, f, v, m, n, x) = (&a[0], &a[1], &a[2], &a[3], &a[4], &a[5]);
    let multiple = apply_head(f, vec![mul(&[n.clone(), x.clone()])?])?;
    let hints = sympy_extras_core::core::function::Hints { trig: true, ..sympy_extras_core::core::function::Hints::DEFAULT };
    let e = sympy_extras_core::core::function::expand_with(&multiple, true, hints)?;
    let w = expand_mma(&pow(&e, m)?)?;
    let w = sympy_extras_core::core::subs::subs(&w, x, v)?;
    times_each(&w, u)
}

/// `SumBaseQ[u]`: a sum, or a sum raised to an odd power.
fn sum_base(u: &Basic) -> bool {
    u.is_add()
        || (u.is_pow()
            && rational(&u.args()[1]).is_some_and(|r| r.is_int() && (sympy_extras_core::numbers::numer(r) % Int::from(2)) != Int::from(0))
            && sum_base(&u.args()[0]))
}

/// `SplitProduct[func, u]`: `{f, rest}` for the first factor `f` of `u`
/// satisfying `func` (the rules pass `SumBaseQ`), else `False`.
pub fn split_product(a: &[Basic]) -> R<Basic> {
    let test: fn(&Basic) -> bool = match a[0].head() {
        Head::Symbol(s) if s.name == "SumBaseQ" => sum_base,
        _ => return Err(RubiError::Type(format!("SplitProduct with {:?}", a[0]))),
    };
    let u = &a[1];
    let fs = if u.is_mul() { u.args().to_vec() } else { vec![u.clone()] };
    for (i, f) in fs.iter().enumerate() {
        if test(f) {
            let rest: Vec<Basic> = fs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, g)| g.clone()).collect();
            return Ok(list(vec![f.clone(), mul(&rest)?]));
        }
    }
    Ok(fls())
}

/// `NormalizeIntegrand[u, x]`: `u` in Rubi's normal form.
pub fn normalize_integrand(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let v = normalize_lead_term_signs(&normalize_integrand_aux(u, x)?)?;
    Ok(if v == normalize_lead_term_signs(u)? { u.clone() } else { v })
}

/// `FunctionExpand[u]`: not ported yet (the rules only use it to rewrite
/// `Gamma[p, z]` into elementary functions; `u` is equal).
pub fn function_expand(a: &[Basic]) -> R<Basic> {
    Ok(a[0].clone())
}

/// `Head[u]`: the head of `u` as a symbol of its Mathematica name (`ArcTan`).
pub fn head(a: &[Basic]) -> R<Basic> {
    let u = &a[0];
    let name = match u.head() {
        Head::Function(f) => crate::expr::function_name(*f).map(str::to_string),
        _ if u.is_add() => Some("Plus".into()),
        _ if u.is_mul() => Some("Times".into()),
        _ if u.is_pow() => Some("Power".into()),
        Head::Tuple => Some("List".into()),
        Head::Symbol(_) => Some("Symbol".into()),
        _ => undefined_name(u).map(str::to_string),
    };
    Ok(match name {
        Some(n) => crate::expr::sym(&n),
        None if rational(u).is_some_and(|r| r.is_int()) => crate::expr::sym("Integer"),
        None if rational(u).is_some() => crate::expr::sym("Rational"),
        None => crate::expr::sym("Unknown"),
    })
}

/// `IntegerPart[u]`: the integer part of a number, towards 0.
pub fn integer_part(a: &[Basic]) -> R<Basic> {
    Ok(sub(&a[0], &frac_part(a)?)?)
}

/// `GeneralizedBinomialMatchQ[u, x]`: `u` matches `a*x^q + b*x^n`.
pub fn generalized_binomial_match_q(a: &[Basic]) -> R<Basic> {
    use crate::rule::pat::{lit, opt, plus, power, times};
    let pint = crate::rule::pat::int;
    let x = a[1].clone();
    each_item(&a[0], &|u| {
        let xp = x.clone();
        let p = move || {
            plus(vec![
                times(vec![opt("a", pint(1)), power(lit(xp.clone()), opt("q", pint(1)))]),
                times(vec![opt("b", pint(1)), power(lit(xp.clone()), opt("n", pint(1)))]),
            ])
        };
        let x = x.clone();
        let r = match_q(u, p, move |b| Ok(["a", "b", "n", "q"].iter().all(|v| b.get(v).is_ok_and(|e| is_free(&e, &x)))))?;
        Ok(truth(&r))
    })
}

/// `GeneralizedTrinomialMatchQ[u, x]`: `u` matches
/// `a*x^q + b*x^n + c*x^(2n-q)`.
pub fn generalized_trinomial_match_q(a: &[Basic]) -> R<Basic> {
    use crate::rule::pat::{lit, opt, plus, power, times};
    let pint = crate::rule::pat::int;
    let x = a[1].clone();
    each_item(&a[0], &|u| {
        let xp = x.clone();
        let p = move || {
            plus(vec![
                times(vec![opt("a", pint(1)), power(lit(xp.clone()), opt("q", pint(1)))]),
                times(vec![opt("b", pint(1)), power(lit(xp.clone()), opt("n", pint(1)))]),
                times(vec![opt("c", pint(1)), power(lit(xp.clone()), opt("r", pint(1)))]),
            ])
        };
        let x = x.clone();
        let r = match_q(u, p, move |b| {
            if !["a", "b", "c", "n", "q"].iter().all(|v| b.get(v).is_ok_and(|e| is_free(&e, &x))) {
                return Ok(false);
            }
            let (n, q, r) = (b.get("n")?, b.get("q")?, b.get("r")?);
            is_zero(&sub(&r, &sub(&mul(&[int(2), n])?, &q)?)?)
        })?;
        Ok(truth(&r))
    })
}

/// `GeneralizedTrinomialDegree[u, x]`: `n - q` of the generalized trinomial `u`.
pub fn generalized_trinomial_degree(a: &[Basic]) -> R<Basic> {
    match generalized_trinomial_parts(&a[0], &a[1])? {
        Some(p) => Ok(sub(&p[3], &p[4])?),
        None => Err(RubiError::Type("GeneralizedTrinomialDegree of a non-trinomial".into())),
    }
}

/// `NormalizePseudoBinomial[u, x]`: the pseudo-binomial `u` as `a + b*(c + d*x)^n`.
pub fn normalize_pseudo_binomial(a: &[Basic]) -> R<Basic> {
    let Some([p, q, c, d, n]) = pseudo_binomial_parts(&a[0], &a[1])? else {
        return Err(RubiError::Type("NormalizePseudoBinomial of a non-pseudo-binomial".into()));
    };
    let lin = add(&[c, mul(&[d, a[1].clone()])?])?;
    Ok(add(&[p, mul(&[q, pow(&lin, &n)?])?])?)
}

fn polynomial_in_subst_aux(u: &Basic, v: &Basic, x: &Basic) -> R<Basic> {
    if u == v {
        return Ok(x.clone());
    }
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    if u.is_pow() {
        if v.is_pow() && u.args()[0] == v.args()[0] {
            return Ok(pow(x, &div(&u.args()[1], &v.args()[1])?)?);
        }
        return Ok(pow(&polynomial_in_subst_aux(&u.args()[0], v, x)?, &u.args()[1])?);
    }
    let args: Vec<Basic> = u.args().iter().map(|w| polynomial_in_subst_aux(w, v, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `PolynomialInSubst[u, v, x]`: the polynomial `u` in `v` as a polynomial in `x`.
pub fn polynomial_in_subst(a: &[Basic]) -> R<Basic> {
    let (u, v, x) = (&a[0], &a[1], &a[2]);
    let w = nonfree_terms(&[v.clone(), x.clone()])?;
    let s = polynomial_in_subst_aux(u, &nonfree_factors(&[w.clone(), x.clone()])?, x)?;
    let back = div(&sub(x, &free_terms(&[v.clone(), x.clone()])?)?, &free_factors(&[w, x.clone()])?)?;
    replace_all(&s, vec![(x.clone(), back)])
}

/// `ExpandAlgebraicFunction[u, x]`: a product with a sum factor (or a
/// positive integer power of a sum) distributed; `None` otherwise.
fn expand_algebraic_function(u: &Basic, x: &Basic) -> R<Option<Basic>> {
    let fs = if u.is_mul() { u.args().to_vec() } else { vec![u.clone()] };
    for (i, f) in fs.iter().enumerate() {
        let rest = || -> R<Basic> {
            Ok(mul(&fs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, g)| g.clone()).collect::<Vec<_>>())?)
        };
        if f.is_add() && !is_free(f, x) && fs.len() > 1 {
            return Ok(Some(times_each(f, &rest()?)?));
        }
        if f.is_pow() && f.args()[0].is_add() && !is_free(&f.args()[0], x) && rational(&f.args()[1]).is_some_and(|r| r.is_int() && *r > Rat::from(0)) {
            let w = expand_mma(f)?;
            if w.is_add() {
                return Ok(Some(times_each(&w, &rest()?)?));
            }
        }
    }
    Ok(None)
}

/// `ExpandExpression[u, x]`: `u` expanded into a sum (algebraic expansion,
/// then sympy-extras-core's `apart`, then `Expand`). Rubi's `ExpandCleanup`
/// of the sum (collecting reciprocals of linears) is not ported yet.
pub fn expand_expression(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    if truth(&algebraic_function_q(&[u.clone(), x.clone()])?) && !is_rational_function(u, x) {
        if let Some(v) = expand_algebraic_function(u, x)? {
            if v.is_add() {
                return Ok(v);
            }
        }
    }
    if let Ok(v) = apart(&[u.clone(), x.clone()]) {
        if v.is_add() {
            return Ok(v);
        }
    }
    let r = rational_function_factors(a)?;
    if let Ok(v) = apart(&[r, x.clone()]) {
        if v.is_add() {
            return times_each(&v, &nonrational_function_factors(a)?);
        }
    }
    let v = expand_mma(u)?;
    if v.is_add() {
        return Ok(v);
    }
    core_together(&simplify_small(u)?, false, true).map_err(Into::into)
}

/// `RationalFunctionExponents[u, x]`: the degrees `(numerator, denominator)`
/// of the rational function `u`.
fn rational_exponents(u: &Basic, x: &Basic) -> R<(i64, i64)> {
    if let Some(d) = poly_degree(u, x)? {
        return Ok((d, 0));
    }
    if u.is_pow() {
        if let Some(n) = rational(&u.args()[1]).filter(|r| r.is_int()).and_then(|r| sympy_extras_core::numbers::numer(r).to_string().parse::<i64>().ok()) {
            let (p, q) = rational_exponents(&u.args()[0], x)?;
            return Ok(if n > 0 { (n * p, n * q) } else { (-n * q, -n * p) });
        }
    }
    if u.is_mul() {
        let mut acc = (0, 0);
        for f in u.args() {
            let (p, q) = rational_exponents(f, x)?;
            acc = (acc.0 + p, acc.1 + q);
        }
        return Ok(acc);
    }
    if u.is_add() {
        let v = core_together(u, false, true)?;
        if !v.is_add() {
            return rational_exponents(&v, x);
        }
        let mut acc = rational_exponents(&u.args()[0], x)?;
        for t in &u.args()[1..] {
            let l2 = rational_exponents(t, x)?;
            acc = ((acc.0 + l2.1).max(l2.0 + acc.1), acc.1 + l2.1);
        }
        return Ok(acc);
    }
    Ok((0, 0))
}

/// `RationalFunctionExponents[u, x]`, as a list.
pub fn rational_function_exponents(a: &[Basic]) -> R<Basic> {
    let (p, q) = rational_exponents(&a[0], &a[1])?;
    Ok(list(vec![int(p), int(q)]))
}

/// `CancelCommonFactors[u, v]`: `u` and `v` without their common factors.
fn cancel_common_factors(u: &Basic, v: &Basic) -> R<(Basic, Basic)> {
    let factors = |e: &Basic| if e.is_mul() { e.args().to_vec() } else { vec![e.clone()] };
    let (mut us, mut vs) = (factors(u), factors(v));
    let mut i = 0;
    while i < us.len() {
        if let Some(j) = vs.iter().position(|g| *g == us[i]) {
            vs.remove(j);
            us.remove(i);
        } else {
            i += 1;
        }
    }
    Ok((mul(&us)?, mul(&vs)?))
}

/// `SimplerIntegrandQ[u, v, x]`: `u` is a simpler integrand than `v`.
pub fn simpler_integrand_q(a: &[Basic]) -> R<Basic> {
    let x = &a[2];
    let (u1, v1) = cancel_common_factors(&a[0], &a[1])?;
    if (leaf_count_of(&u1) as f64) < 0.6 * leaf_count_of(&v1) as f64 {
        return Ok(tru());
    }
    if !is_rational_function(&u1, x) {
        return Ok(fls());
    }
    if !is_rational_function(&v1, x) {
        return Ok(tru());
    }
    let (p, q) = rational_exponents(&u1, x)?;
    let (r, s) = rational_exponents(&v1, x)?;
    Ok(boolean(p + q < r + s))
}
