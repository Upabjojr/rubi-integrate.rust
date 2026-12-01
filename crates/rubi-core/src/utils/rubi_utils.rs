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
use crate::utils::utility_functions::core_together;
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

/// `Rt[u, n]`: Rubi's simplest `n`-th root of `u` (`RtAux[TogetherSimplify[u], n]`
/// for an integer `n`; otherwise `u^(1/n)`, where Rubi leaves `Rt` unevaluated).
pub fn rt(a: &[Basic]) -> R<Basic> {
    // RUBI_RT_POWER=1: the plain power (an A/B switch for the scorecard)
    static POWER: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    let power = *POWER.get_or_init(|| std::env::var("RUBI_RT_POWER").is_ok());
    match small_int(&a[1]) {
        Some(n) if n != 0 && !power => rt_simplest(&a[0], n),
        _ => Ok(pow(&a[0], &div(&Basic::one(), &a[1])?)?),
    }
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
        return distribute_over_terms(u, &w, x);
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
/// argument (`Sinh[v]` is `-I sin[I v]`, ...), normalized by
/// `FixInertTrigFunction` and `UnifyInertTrigFunction` into the forms the
/// inert trig rules are for.
pub fn deactivate_trig(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    if let Some(r) = deactivate_trig_of_binomial(u, x)? {
        return Ok(r);
    }
    let fixed = fix_inert_trig_function(&[deactivate(u, x)?, x.clone()])?;
    unify_inert_trig_function(&[fixed, x.clone()])
}

/// `DeactivateTrig[(c+d x)^m (a+b trig[e+f x])^n, x]`: only the trig
/// function deactivated (and normalized on its own).
fn deactivate_trig_of_binomial(u: &Basic, x: &Basic) -> R<Option<Basic>> {
    use crate::rule::pat::{lit, opt, plus, power, times, wild_head};
    let pint = crate::rule::pat::int;
    let Ok(subject) = crate::expr::to_expr(u) else { return Ok(None) };
    let xp = || lit(x.clone());
    let pattern = times(vec![
        power(plus(vec![opt("c", pint(0)), times(vec![opt("d", pint(1)), xp()])]), opt("m", pint(1))),
        power(
            plus(vec![
                opt("a", pint(0)),
                times(vec![opt("b", pint(1)), wild_head("trig", vec![plus(vec![opt("e", pint(0)), times(vec![opt("f", pint(1)), xp()])])])]),
            ]),
            opt("n", pint(1)),
        ),
    ]);
    let Some(b) = first_match(&subject, pattern, |b| {
        for v in ["a", "b", "c", "d", "e", "f", "m", "n"] {
            if !is_free(&b.get(v)?, x) {
                return Ok(false);
            }
        }
        let name = head_symbol_name(&b.get("trig")?);
        Ok(crate::expr::named_function(&name).is_some_and(|f| {
            TRIG_AND_HYPERBOLIC.contains(&f)
        }))
    }) else {
        return Ok(None);
    };
    let g = |n: &str| b.get(n);
    let name = head_symbol_name(&g("trig")?);
    let arg = add(&[g("e")?, mul(&[g("f")?, x.clone()])?])?;
    let trig = crate::expr::build(&name, vec![arg])?;
    let inner = deactivate_trig(&[trig, x.clone()])?;
    let lin = add(&[g("c")?, mul(&[g("d")?, x.clone()])?])?;
    let bin = add(&[g("a")?, mul(&[g("b")?, inner])?])?;
    Ok(Some(mul(&[pow(&lin, &g("m")?)?, pow(&bin, &g("n")?)?])?))
}

const TRIG_AND_HYPERBOLIC: &[Function] = &[
    Function::Sin,
    Function::Cos,
    Function::Tan,
    Function::Cot,
    Function::Sec,
    Function::Csc,
    Function::Sinh,
    Function::Cosh,
    Function::Tanh,
    Function::Coth,
    Function::Sech,
    Function::Csch,
];

/// The name of a head bound by a wildcard head (carried as a symbol).
fn head_symbol_name(h: &Basic) -> String {
    match h.head() {
        Head::Symbol(s) => s.name.to_string(),
        _ => String::new(),
    }
}

/// The inert trig function `name` of `v`.
fn inert(name: &str, v: Basic) -> Basic {
    crate::expr::apply_undefined(name, vec![v])
}

/// The inert trig heads occurring in `u`.
fn inert_heads(u: &Basic, found: &mut Vec<&'static str>) {
    if let Some(name) = crate::expr::undefined_name(u) {
        if let Some((n, _)) = INERT_TRIG.iter().find(|(n, _)| *n == name) {
            if !found.contains(n) {
                found.push(n);
            }
        }
    }
    for v in u.args() {
        inert_heads(v, found);
    }
}

/// `InertReciprocalQ[f, g] || InertReciprocalQ[g, f]`.
fn inert_reciprocals(f: &str, g: &str) -> bool {
    let pair = |f: &str, g: &str| matches!((f, g), ("sin", "csc") | ("cos", "sec") | ("tan", "cot"));
    pair(f, g) || pair(g, f)
}

/// The bindings of a clause, read by its condition and right-hand side.
struct Bound<'a> {
    b: &'a crate::rule::Binds,
    x: &'a Basic,
}

impl Bound<'_> {
    fn g(&self, name: &str) -> R<Basic> {
        self.b.get(name)
    }

    /// `FreeQ[{vars}, x]`.
    fn free(&self, vars: &[&str]) -> R<bool> {
        for v in vars {
            if !is_free(&self.g(v)?, self.x) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn integer(&self, name: &str) -> R<bool> {
        Ok(is_integer(&self.g(name)?))
    }

    fn eq(&self, name: &str, value: i64) -> R<bool> {
        Ok(truth(&eq_q(&[self.g(name)?, Basic::int(value)])?))
    }

    /// `e + s*Pi/2 + f*x`: the argument `e + f*x` shifted by a quarter period
    /// (`s` is 1 or -1).
    fn shifted(&self, s: i64) -> R<Basic> {
        let quarter = div(&Basic::pi(), &Basic::int(2 * s))?;
        Ok(add(&[self.g("e")?, quarter, mul(&[self.g("f")?, self.x.clone()])?])?)
    }

    /// The inert `func` of the shifted argument.
    fn t(&self, func: &str, s: i64) -> R<Basic> {
        Ok(inert(func, self.shifted(s)?))
    }

    /// The inert `func` of the variable bound to `v`.
    fn at(&self, func: &str, v: &str) -> R<Basic> {
        Ok(inert(func, self.g(v)?))
    }
}

fn pw(b: Basic, e: Basic) -> R<Basic> {
    Ok(pow(&b, &e)?)
}

fn times_of(factors: &[Basic]) -> R<Basic> {
    Ok(mul(factors)?)
}

fn plus_of(terms: &[Basic]) -> R<Basic> {
    Ok(add(terms)?)
}

/// The clauses of `FixInertTrigFunction` or `UnifyInertTrigFunction` tried
/// against one subject, in Rubi's order.
struct Clauses<'a> {
    x: &'a Basic,
    subject: omnimatch::Expr,
    heads: Vec<&'static str>,
}

impl<'a> Clauses<'a> {
    fn new(u: &Basic, x: &'a Basic) -> Option<Self> {
        let subject = crate::expr::to_expr(u).ok()?;
        let mut heads = Vec::new();
        inert_heads(u, &mut heads);
        Some(Clauses { x, subject, heads })
    }

    fn has(&self, names: &[&str]) -> bool {
        names.iter().all(|n| self.heads.contains(n))
    }

    /// The right-hand side of the clause `pattern /; cond :> rhs`, if it
    /// applies (`needs`: the inert heads the pattern contains, a cheap
    /// filter).
    fn apply(
        &self,
        needs: &[&str],
        pattern: impl FnOnce() -> omnimatch::Expr,
        cond: impl Fn(&Bound) -> R<bool>,
        rhs: impl FnOnce(&Bound) -> R<Basic>,
    ) -> R<Option<Basic>> {
        if !self.has(needs) {
            return Ok(None);
        }
        let x = self.x;
        let Some(b) = first_match(&self.subject, pattern(), |b| cond(&Bound { b, x })) else {
            return Ok(None);
        };
        rhs(&Bound { b: &b, x }).map(Some)
    }

    // ── pattern pieces ─────────────────────────────────────────────────────

    /// `func[e_. + f_.*x]`.
    fn trig(&self, func: &str) -> omnimatch::Expr {
        use crate::rule::pat::{call, lit, opt, plus, times};
        let pint = crate::rule::pat::int;
        call(func, vec![plus(vec![opt("e", pint(0)), times(vec![opt("f", pint(1)), lit(self.x.clone())])])])
    }

    /// `(c_.*func[e_. + f_.*x])^m_.`.
    fn scaled(&self, c: &str, func: &str, m: &str) -> omnimatch::Expr {
        pw_(times_(vec![o1(c), self.trig(func)]), o1(m))
    }

    /// `(a_. + b_.*func[e_. + f_.*x])^m_.` (`a_ + ...` when `plain`).
    fn linear(&self, a: &str, b: &str, func: &str, m: &str, plain: bool) -> omnimatch::Expr {
        let a = if plain { crate::rule::pat::dot(a) } else { o0(a) };
        pw_(plus_(vec![a, times_(vec![o1(b), self.trig(func)])]), o1(m))
    }

    /// `A_. + B_.*func[e_. + f_.*x] + C_.*func[e_. + f_.*x]^2` (without the
    /// linear term when `b` is `None`).
    fn quadratic(&self, func: &str, b: Option<&str>) -> omnimatch::Expr {
        let mut terms = vec![o0("A")];
        if let Some(b) = b {
            terms.push(times_(vec![o1(b), self.trig(func)]));
        }
        terms.push(times_(vec![o1("C"), pw_(self.trig(func), crate::rule::pat::int(2))]));
        plus_(terms)
    }

    /// `(a_. + b_.*(c_.*func[e_. + f_.*x])^n_)^p` (`p_.` when `p_optional`).
    fn binomial(&self, func: &str, p_optional: bool) -> omnimatch::Expr {
        use crate::rule::pat::dot;
        let inner = pw_(times_(vec![o1("c"), self.trig(func)]), dot("n"));
        let p = if p_optional { o1("p") } else { dot("p") };
        pw_(plus_(vec![o0("a"), times_(vec![o1("b"), inner])]), p)
    }
}

fn o0(name: &str) -> omnimatch::Expr {
    crate::rule::pat::opt(name, crate::rule::pat::int(0))
}

fn o1(name: &str) -> omnimatch::Expr {
    crate::rule::pat::opt(name, crate::rule::pat::int(1))
}

fn pw_(b: omnimatch::Expr, e: omnimatch::Expr) -> omnimatch::Expr {
    crate::rule::pat::power(b, e)
}

fn times_(f: Vec<omnimatch::Expr>) -> omnimatch::Expr {
    crate::rule::pat::times(f)
}

fn plus_(t: Vec<omnimatch::Expr>) -> omnimatch::Expr {
    crate::rule::pat::plus(t)
}

/// `func[v_]` for a plain variable `v`.
fn trig_of(func: &str, v: &str) -> omnimatch::Expr {
    crate::rule::pat::call(func, vec![crate::rule::pat::dot(v)])
}

/// `a*F[u, x]` for the factors `a` of `u` free of `x` (Rubi's first clause
/// of `FixInertTrigFunction` and `UnifyInertTrigFunction`,
/// `F[a_*u_, x_] := a*F[u, x] /; FreeQ[a, x]`).
fn free_factors_out(u: &Basic, x: &Basic, f: fn(&[Basic]) -> R<Basic>) -> R<Option<Basic>> {
    if !u.is_mul() {
        return Ok(None);
    }
    let (free, rest): (Vec<Basic>, Vec<Basic>) = u.args().iter().cloned().partition(|v| is_free(v, x));
    if free.is_empty() || rest.is_empty() {
        return Ok(None);
    }
    let inner = f(&[mul(&rest)?, x.clone()])?;
    Ok(Some(mul(&[mul(&free)?, inner])?))
}

/// `PowerOfInertTrigSumQ[u, func, x]`.
fn power_of_inert_trig_sum(u: &Basic, func: &str, x: &Basic) -> R<bool> {
    let Ok(subject) = crate::expr::to_expr(u) else { return Ok(false) };
    let f = || trig_of(func, "w");
    let first = pw_(plus_(vec![o0("a"), times_(vec![o1("b"), pw_(times_(vec![o1("c"), f()]), o1("n"))])]), o1("p"));
    let found = first_match(&subject, first, |b| {
        let bd = Bound { b, x };
        if !bd.free(&["a", "b", "c", "n", "p"])? {
            return Ok(false);
        }
        Ok(!(bd.eq("a", 0)? && (bd.integer("p")? || bd.eq("n", 1)?)))
    });
    if found.is_some() {
        return Ok(true);
    }
    let second = pw_(
        plus_(vec![
            o0("a"),
            times_(vec![o1("b"), pw_(times_(vec![o1("d"), f()]), o1("p"))]),
            times_(vec![crate::rule::pat::dot("c"), pw_(times_(vec![o1("d"), f()]), o1("q"))]),
        ]),
        o1("n"),
    );
    Ok(first_match(&subject, second, |b| Bound { b, x }.free(&["a", "b", "c", "d", "n", "p", "q"])).is_some())
}

macro_rules! try_clause {
    ($e:expr) => {
        if let Some(r) = $e? {
            return Ok(r);
        }
    };
}

/// Rubi's `FixInertTrigFunction[u, x]`: a product of inert trig functions of
/// one argument rewritten in the functions of the binomial (or trinomial)
/// factor, e.g. `cot[v]^m (a + b sin[w])^n` as `tan[v]^-m (a + b sin[w])^n`.
/// All 61 clauses (two of them duplicates).
pub fn fix_inert_trig_function(a: &[Basic]) -> R<Basic> {
    use crate::rule::pat::{dot, plus, times, wild_head};
    let (u, x) = (&a[0], &a[1]);
    try_clause!(free_factors_out(u, x, fix_inert_trig_function));
    let Some(cl) = Clauses::new(u, x) else { return Ok(u.clone()) };
    let fix = |e: Basic| fix_inert_trig_function(&[e, x.clone()]);

    // u.*(a*(b + v))^n -> u*(a*b + a*v)^n
    try_clause!(cl.apply(
        &[],
        || times(vec![o1("u"), pw_(times(vec![dot("a"), plus(vec![dot("b"), dot("v")])]), dot("n"))]),
        |b| Ok(b.free(&["a", "b", "n"])? && !b.free(&["v"])?),
        |b| {
            let (aa, bb) = (b.g("a")?, b.g("b")?);
            let sum = plus_of(&[times_of(&[aa.clone(), bb])?, times_of(&[aa, b.g("v")?])?])?;
            fix(times_of(&[b.g("u")?, pw(sum, b.g("n")?)?])?)
        },
    ));

    // f[v]^m*(c*g[w])^n -> h[v]^-m*(c*g[w])^n
    const POWER_PAIRS: &[(&str, &str, &str)] = &[
        ("csc", "sin", "sin"),
        ("sec", "cos", "cos"),
        ("cot", "tan", "tan"),
        ("tan", "cot", "cot"),
        ("cos", "sec", "sec"),
        ("sin", "csc", "csc"),
        ("sec", "sin", "cos"),
        ("csc", "cos", "sin"),
        ("cos", "tan", "sec"),
        ("sin", "cot", "csc"),
        ("sin", "sec", "csc"),
        ("cos", "csc", "sec"),
        ("cot", "sin", "tan"),
        ("tan", "cos", "cot"),
        ("csc", "tan", "sin"),
        ("sec", "cot", "cos"),
        ("cot", "sec", "tan"),
        ("tan", "csc", "cot"),
    ];
    for &(f, g, h) in POWER_PAIRS {
        try_clause!(cl.apply(
            &[f, g],
            || times(vec![pw_(trig_of(f, "v"), o1("m")), pw_(times(vec![o1("c"), trig_of(g, "w")]), o1("n"))]),
            |b| Ok(b.free(&["c", "n"])? && b.integer("m")?),
            |b| {
                let m = times_of(&[Basic::int(-1), b.g("m")?])?;
                times_of(&[pw(b.at(h, "v")?, m)?, pw(times_of(&[b.g("c")?, b.at(g, "w")?])?, b.g("n")?)?])
            },
        ));
    }

    // sec[v]^m*sec[w]^n -> cos[v]^-m*cos[w]^-n (csc likewise)
    for (f, h) in [("sec", "cos"), ("csc", "sin")] {
        try_clause!(cl.apply(
            &[f],
            || times(vec![pw_(trig_of(f, "v"), o1("m")), pw_(trig_of(f, "w"), o1("n"))]),
            |b| Ok(b.integer("m")? && b.integer("n")?),
            |b| {
                let neg = |n: &str| times_of(&[Basic::int(-1), b.g(n)?]);
                times_of(&[pw(b.at(h, "v")?, neg("m")?)?, pw(b.at(h, "w")?, neg("n")?)?])
            },
        ));
    }

    // u*tan[v]^m*(a + b*sin[w])^n -> sin[v]^m/cos[v]^m*Fix[u*(a + b*sin[w])^n], ...
    for (f, num, den, g) in [("tan", "sin", "cos", "sin"), ("cot", "cos", "sin", "sin"), ("tan", "sin", "cos", "cos"), ("cot", "cos", "sin", "cos")] {
        try_clause!(cl.apply(
            &[f, g],
            || {
                times(vec![
                    dot("u"),
                    pw_(trig_of(f, "v"), o1("m")),
                    pw_(plus(vec![dot("a"), times(vec![o1("b"), trig_of(g, "w")])]), o1("n")),
                ])
            },
            |b| Ok(b.free(&["a", "b", "n"])? && b.integer("m")?),
            |b| {
                let m = b.g("m")?;
                let ratio = times_of(&[pw(b.at(num, "v")?, m.clone())?, pw(b.at(den, "v")?, times_of(&[Basic::int(-1), m])?)?])?;
                let bin = pw(plus_of(&[b.g("a")?, times_of(&[b.g("b")?, b.at(g, "w")?])?])?, b.g("n")?)?;
                times_of(&[ratio, fix(times_of(&[b.g("u")?, bin])?)?])
            },
        ));
    }

    // cot[v]^m*(a + b*(c*sin[w])^p)^n -> tan[v]^-m*(...)^n; tan with cos likewise
    for (f, h, g) in [("cot", "tan", "sin"), ("tan", "cot", "cos")] {
        try_clause!(cl.apply(
            &[f, g],
            || {
                let inner = pw_(times(vec![o1("c"), trig_of(g, "w")]), o1("p"));
                times(vec![pw_(trig_of(f, "v"), o1("m")), pw_(plus(vec![o0("a"), times(vec![o1("b"), inner])]), o1("n"))])
            },
            |b| Ok(b.free(&["a", "b", "c", "n", "p"])? && b.integer("m")?),
            |b| {
                let inner = pw(times_of(&[b.g("c")?, b.at(g, "w")?])?, b.g("p")?)?;
                let bin = pw(plus_of(&[b.g("a")?, times_of(&[b.g("b")?, inner])?])?, b.g("n")?)?;
                times_of(&[pw(b.at(h, "v")?, times_of(&[Basic::int(-1), b.g("m")?])?)?, bin])
            },
        ));
    }

    // u*(c*f[v]^n)^p*w -> (c*f[v]^n)^p*Fix[u*w] /; PowerOfInertTrigSumQ[w, f, x]
    for f in ["sin", "cos", "tan", "cot", "sec", "csc"] {
        try_clause!(cl.apply(
            &[f],
            || times(vec![o1("u"), pw_(times(vec![o1("c"), pw_(trig_of(f, "v"), o1("n"))]), o1("p")), dot("w")]),
            |b| Ok(b.free(&["c", "p"])? && power_of_inert_trig_sum(&b.g("w")?, f, x)?),
            |b| {
                let power = pw(times_of(&[b.g("c")?, pw(b.at(f, "v")?, b.g("n")?)?])?, b.g("p")?)?;
                times_of(&[power, fix(times_of(&[b.g("u")?, b.g("w")?])?)?])
            },
        ));
    }

    // u*f[v]^n*w -> h[v]^-n*Fix[u*w] /; PowerOfInertTrigSumQ[w, g, x] && IntegerQ[n]
    // (Rubi has two of these clauses twice: cos with tan, sin with cot)
    const SINGLE: &[(&str, &str, &str)] = &[
        ("sec", "cos", "cos"),
        ("csc", "sin", "sin"),
        ("sec", "cos", "sin"),
        ("csc", "sin", "cos"),
        ("cot", "tan", "tan"),
        ("cos", "sec", "tan"),
        ("csc", "sin", "tan"),
        ("tan", "cot", "cot"),
        ("sin", "csc", "cot"),
        ("sec", "cos", "cot"),
        ("cos", "sec", "sec"),
        ("cot", "tan", "sec"),
        ("csc", "sin", "sec"),
        ("sin", "csc", "csc"),
        ("tan", "cot", "csc"),
        ("sec", "cos", "csc"),
    ];
    for &(f, h, g) in SINGLE {
        try_clause!(cl.apply(
            &[f, g],
            || times(vec![o1("u"), pw_(trig_of(f, "v"), o1("n")), dot("w")]),
            |b| Ok(power_of_inert_trig_sum(&b.g("w")?, g, x)? && b.integer("n")?),
            |b| {
                let power = pw(b.at(h, "v")?, times_of(&[Basic::int(-1), b.g("n")?])?)?;
                times_of(&[power, fix(times_of(&[b.g("u")?, b.g("w")?])?)?])
            },
        ));
    }

    // u*tan[v]^m*(a*sin[v] + b*cos[v])^n -> sin[v]^m*cos[v]^-m*Fix[u*(...)^n], ...
    for (f, num, den) in [("tan", Some("sin"), "cos"), ("cot", Some("cos"), "sin"), ("sec", None, "cos"), ("csc", None, "sin")] {
        try_clause!(cl.apply(
            &[f, "sin", "cos"],
            || {
                let sum = plus(vec![times(vec![o1("a"), trig_of("sin", "v")]), times(vec![o1("b"), trig_of("cos", "v")])]);
                times(vec![o1("u"), pw_(trig_of(f, "v"), o1("m")), pw_(sum, o1("n"))])
            },
            |b| Ok(b.free(&["a", "b", "n"])? && b.integer("m")?),
            |b| {
                let m = b.g("m")?;
                let mut factors = vec![pw(b.at(den, "v")?, times_of(&[Basic::int(-1), m.clone()])?)?];
                if let Some(num) = num {
                    factors.push(pw(b.at(num, "v")?, m)?);
                }
                let sum = plus_of(&[times_of(&[b.g("a")?, b.at("sin", "v")?])?, times_of(&[b.g("b")?, b.at("cos", "v")?])?])?;
                factors.push(fix(times_of(&[b.g("u")?, pw(sum, b.g("n")?)?])?)?);
                times_of(&factors)
            },
        ));
    }

    // f[v]^m*(A + B*g[v] + C*g[v]^2)*(a + b*g[v])^n -> g[v]^-m*(...) for
    // reciprocal f and g (the binomial factor optional, the linear term too)
    let reciprocal_heads = |b: &Bound| -> R<bool> {
        Ok(inert_reciprocals(&head_symbol_name(&b.g("f")?), &head_symbol_name(&b.g("g")?)) && b.integer("m")?)
    };
    let g_of = || wild_head("g", vec![dot("v")]);
    for (linear_term, binomial) in [(true, false), (false, false), (true, true), (false, true)] {
        try_clause!(cl.apply(
            &[],
            || {
                let mut terms = vec![o0("A")];
                if linear_term {
                    terms.push(times(vec![o1("B"), g_of()]));
                }
                terms.push(times(vec![o1("C"), pw_(g_of(), crate::rule::pat::int(2))]));
                let mut factors = vec![pw_(wild_head("f", vec![dot("v")]), o1("m")), plus(terms)];
                if binomial {
                    factors.push(pw_(plus(vec![o0("a"), times(vec![o1("b"), g_of()])]), o1("n")));
                }
                times(factors)
            },
            |b| {
                let mut free = vec!["A", "C"];
                if linear_term {
                    free.push("B");
                }
                if binomial {
                    free.extend(["a", "b", "n"]);
                }
                Ok(b.free(&free)? && reciprocal_heads(b)?)
            },
            |b| {
                let g = head_symbol_name(&b.g("g")?);
                let gv = b.at(&g, "v")?;
                let mut terms = vec![b.g("A")?, times_of(&[b.g("C")?, pw(gv.clone(), Basic::int(2))?])?];
                if linear_term {
                    terms.push(times_of(&[b.g("B")?, gv.clone()])?);
                }
                let mut factors = vec![pw(gv.clone(), times_of(&[Basic::int(-1), b.g("m")?])?)?, plus_of(&terms)?];
                if binomial {
                    factors.push(pw(plus_of(&[b.g("a")?, times_of(&[b.g("b")?, gv])?])?, b.g("n")?)?);
                }
                times_of(&factors)
            },
        ));
    }

    Ok(u.clone())
}

/// Rubi's `UnifyInertTrigFunction[u, x]`: a product of inert trig functions
/// of `e + f*x` in the co-functions (`cos`, `cot`, `sec`) rewritten in the
/// functions the inert trig rules are for (`sin`, `tan`, `csc`) by shifting
/// the argument a quarter period, e.g. `(a + b*cos[e + f*x])^n` as
/// `(a + b*sin[e + Pi/2 + f*x])^n`. All 75 clauses.
pub fn unify_inert_trig_function(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    try_clause!(free_factors_out(u, x, unify_inert_trig_function));
    let Some(cl) = Clauses::new(u, x) else { return Ok(u.clone()) };
    let t = |p: Vec<omnimatch::Expr>| times_(p);
    let neg = |v: Basic| times_of(&[Basic::int(-1), v]);
    // (k*g*trig)^p for the variable bound to `g` and the sign `k`
    let sc = |b: &Bound, k: i64, g: &str, f: &str, s: i64, p: &str| -> R<Basic> {
        pw(times_of(&[Basic::int(k), b.g(g)?, b.t(f, s)?])?, b.g(p)?)
    };
    // (a + k*b*trig)^m
    let li = |b: &Bound, a: &str, k: i64, bb: &str, f: &str, s: i64, m: &str| -> R<Basic> {
        pw(plus_of(&[b.g(a)?, times_of(&[Basic::int(k), b.g(bb)?, b.t(f, s)?])?])?, b.g(m)?)
    };
    // A + k*B*trig + C*trig^2 (without B when `with_b` is false)
    let qu = |b: &Bound, k: i64, f: &str, with_b: bool| -> R<Basic> {
        let tr = b.t(f, 1)?;
        let mut terms = vec![b.g("A")?, times_of(&[b.g("C")?, pw(tr.clone(), Basic::int(2))?])?];
        if with_b {
            terms.push(times_of(&[Basic::int(k), b.g("B")?, tr])?);
        }
        plus_of(&terms)
    };
    let fr = |vars: &'static [&'static str]| move |b: &Bound| b.free(vars);

    // ── Cosine to sine ─────────────────────────────────────────────────────

    // 1.0 (a cos)^m (b csc)^n, (a cos)^m (b sec)^n
    try_clause!(cl.apply(
        &["cos", "csc"],
        || t(vec![cl.scaled("a", "cos", "m"), cl.scaled("b", "csc", "n")]),
        fr(&["a", "b", "e", "f", "m", "n"]),
        |b| times_of(&[sc(b, 1, "a", "sin", 1, "m")?, sc(b, -1, "b", "sec", 1, "n")?]),
    ));
    try_clause!(cl.apply(
        &["cos", "sec"],
        || t(vec![cl.scaled("a", "cos", "m"), cl.scaled("b", "sec", "n")]),
        fr(&["a", "b", "e", "f", "m", "n"]),
        |b| times_of(&[sc(b, 1, "a", "sin", 1, "m")?, sc(b, 1, "b", "csc", 1, "n")?]),
    ));
    // 1.1.1 (a + b cos)^n
    try_clause!(cl.apply(&["cos"], || cl.linear("a", "b", "cos", "n", false), fr(&["a", "b", "e", "f", "n"]), |b| {
        li(b, "a", 1, "b", "sin", 1, "n")
    }));
    // 1.1.2 (g sin)^p (a + b cos)^m, (g csc)^p (a + b cos)^m
    for (f, h) in [("sin", "cos"), ("csc", "sec")] {
        try_clause!(cl.apply(
            &[f, "cos"],
            || t(vec![cl.scaled("g", f, "p"), cl.linear("a", "b", "cos", "m", true)]),
            fr(&["a", "b", "e", "f", "g", "m", "p"]),
            |b| times_of(&[sc(b, 1, "g", h, -1, "p")?, li(b, "a", -1, "b", "sin", -1, "m")?]),
        ));
    }
    // 1.1.3 (g cot)^p (a + b cos)^m (Rubi's If[True, ...]: the first form)
    try_clause!(cl.apply(
        &["cot", "cos"],
        || t(vec![cl.scaled("g", "cot", "p"), cl.linear("a", "b", "cos", "m", true)]),
        fr(&["a", "b", "e", "f", "g", "m", "p"]),
        |b| times_of(&[sc(b, -1, "g", "tan", -1, "p")?, li(b, "a", -1, "b", "sin", -1, "m")?]),
    ));
    // 1.1.3 (g tan)^p (a + b cos)^m
    try_clause!(cl.apply(
        &["tan", "cos"],
        || t(vec![cl.scaled("g", "tan", "p"), cl.linear("a", "b", "cos", "m", true)]),
        fr(&["a", "b", "e", "f", "g", "m", "p"]),
        |b| times_of(&[sc(b, -1, "g", "cot", 1, "p")?, li(b, "a", 1, "b", "sin", 1, "m")?]),
    ));
    // 1.2.1 (a + b cos)^m (c + d cos)^n, (a + b cos)^m (c + d sec)^n
    for (f, h) in [("cos", "sin"), ("sec", "csc")] {
        try_clause!(cl.apply(
            &["cos", f],
            || t(vec![cl.linear("a", "b", "cos", "m", false), cl.linear("c", "d", f, "n", false)]),
            fr(&["a", "b", "c", "d", "e", "f", "m", "n"]),
            |b| times_of(&[li(b, "a", 1, "b", "sin", 1, "m")?, li(b, "c", 1, "d", h, 1, "n")?]),
        ));
    }
    // 1.2.2 (g sin)^p (a + b cos)^m (c + d cos)^n
    try_clause!(cl.apply(
        &["sin", "cos"],
        || t(vec![cl.scaled("g", "sin", "p"), cl.linear("a", "b", "cos", "m", false), cl.linear("c", "d", "cos", "n", false)]),
        fr(&["a", "b", "c", "d", "e", "f", "g", "m", "n", "p"]),
        |b| {
            let p = b.g("p")?;
            let two_p = times_of(&[Basic::int(2), p.clone()])?;
            let two_n = times_of(&[Basic::int(2), b.g("n")?])?;
            if is_integer(&two_p) && truth(&lt_q(&[p, Basic::int(0)])?) && is_integer(&two_n) {
                times_of(&[sc(b, 1, "g", "cos", -1, "p")?, li(b, "a", -1, "b", "sin", -1, "m")?, li(b, "c", -1, "d", "sin", -1, "n")?])
            } else {
                times_of(&[sc(b, -1, "g", "cos", 1, "p")?, li(b, "a", 1, "b", "sin", 1, "m")?, li(b, "c", 1, "d", "sin", 1, "n")?])
            }
        },
    ));
    // 1.2.2 (g csc)^p (a + b cos)^m (c + d cos)^n
    try_clause!(cl.apply(
        &["csc", "cos"],
        || t(vec![cl.scaled("g", "csc", "p"), cl.linear("a", "b", "cos", "m", false), cl.linear("c", "d", "cos", "n", false)]),
        fr(&["a", "b", "c", "d", "e", "f", "g", "m", "n", "p"]),
        |b| times_of(&[sc(b, 1, "g", "sec", -1, "p")?, li(b, "a", -1, "b", "sin", -1, "m")?, li(b, "c", -1, "d", "sin", -1, "n")?]),
    ));
    // 1.2.3 (g cos|sec)^p (a + b cos)^m (c + d cos|sec)^n
    for (g, gh, f, h) in [("cos", "sin", "cos", "sin"), ("cos", "sin", "sec", "csc"), ("sec", "csc", "cos", "sin"), ("sec", "csc", "sec", "csc")] {
        try_clause!(cl.apply(
            &[g, "cos", f],
            || t(vec![cl.scaled("g", g, "p"), cl.linear("a", "b", "cos", "m", false), cl.linear("c", "d", f, "n", false)]),
            fr(&["a", "b", "c", "d", "e", "f", "g", "m", "n", "p"]),
            |b| times_of(&[sc(b, 1, "g", gh, 1, "p")?, li(b, "a", 1, "b", "sin", 1, "m")?, li(b, "c", 1, "d", h, 1, "n")?]),
        ));
    }
    // 1.3.1 (a + b cos)^m (c + d cos)^n (A + B cos)
    try_clause!(cl.apply(
        &["cos"],
        || {
            let ab = plus_(vec![o0("A"), times_(vec![o1("B"), cl.trig("cos")])]);
            t(vec![cl.linear("a", "b", "cos", "m", false), cl.linear("c", "d", "cos", "n", false), ab])
        },
        fr(&["a", "b", "c", "d", "e", "f", "A", "B", "m", "n"]),
        |b| {
            let ab = plus_of(&[b.g("A")?, times_of(&[b.g("B")?, b.t("sin", 1)?])?])?;
            times_of(&[li(b, "a", 1, "b", "sin", 1, "m")?, li(b, "c", 1, "d", "sin", 1, "n")?, ab])
        },
    ));
    // 1.4.1 (a + b cos)^m (A + B cos + C cos^2), (a + b cos)^m (A + C cos^2)
    for with_b in [true, false] {
        try_clause!(cl.apply(
            &["cos"],
            || t(vec![cl.linear("a", "b", "cos", "m", false), cl.quadratic("cos", with_b.then_some("B"))]),
            move |b| b.free(if with_b { &["a", "b", "e", "f", "A", "B", "C", "m"] } else { &["a", "b", "e", "f", "A", "C", "m"] }),
            |b| times_of(&[li(b, "a", 1, "b", "sin", 1, "m")?, qu(b, 1, "sin", with_b)?]),
        ));
    }
    // 1.4.2 (a + b cos)^m (c + d cos)^n (A + B cos + C cos^2), ... (A + C cos^2)
    for with_b in [true, false] {
        try_clause!(cl.apply(
            &["cos"],
            || {
                t(vec![
                    cl.linear("a", "b", "cos", "m", false),
                    cl.linear("c", "d", "cos", "n", false),
                    cl.quadratic("cos", with_b.then_some("B")),
                ])
            },
            move |b| {
                b.free(if with_b { &["a", "b", "c", "d", "e", "f", "A", "B", "C", "m", "n"] } else { &["a", "b", "c", "d", "e", "f", "A", "C", "m", "n"] })
            },
            |b| times_of(&[li(b, "a", 1, "b", "sin", 1, "m")?, li(b, "c", 1, "d", "sin", 1, "n")?, qu(b, 1, "sin", with_b)?]),
        ));
    }

    // 1.7, 2.7, 3.7: (a + b (c f)^n)^p and (d g)^m (a + b (c f)^n)^p for
    // f = cos, cot, csc (as sin, -tan, -sec of the shifted argument)
    let not_a0_int = |b: &Bound, p: &str| -> R<bool> { Ok(!(b.eq("a", 0)? && b.integer(p)?)) };
    // the binomial of the shifted function
    let shifted_binomial = |b: &Bound, k: i64, h: &str| -> R<Basic> {
        let inner = pw(times_of(&[Basic::int(k), b.g("c")?, b.t(h, 1)?])?, b.g("n")?)?;
        pw(plus_of(&[b.g("a")?, times_of(&[b.g("b")?, inner])?])?, b.g("p")?)
    };
    const FACTORS: &[(&str, &str, i64)] =
        &[("cos", "sin", 1), ("sin", "cos", -1), ("cot", "tan", -1), ("tan", "cot", -1), ("csc", "sec", -1), ("sec", "csc", 1)];
    let family = |f: &'static str, k: i64, h: &'static str, single_free: &'static [&'static str]| -> R<Option<Basic>> {
        try_clause!(cl.apply(
            &[f],
            || cl.binomial(f, false),
            |b| Ok(b.free(single_free)? && not_a0_int(b, "p")?),
            |b| shifted_binomial(b, k, h),
        )
        .map(|r| r.map(Some)));
        for &(g, gh, gk) in FACTORS {
            try_clause!(cl.apply(
                &[g, f],
                || t(vec![cl.scaled("d", g, "m"), cl.binomial(f, true)]),
                |b| {
                    if f == "csc" && g == "csc" && b.eq("n", 2)? && b.eq("p", 1)? {
                        return Ok(false);
                    }
                    Ok(b.free(&["a", "b", "c", "d", "e", "f", "m", "n", "p"])? && not_a0_int(b, "p")?)
                },
                |b| times_of(&[sc(b, gk, "d", gh, 1, "m")?, shifted_binomial(b, k, h)?]),
            )
            .map(|r| r.map(Some)));
        }
        Ok(None)
    };
    try_clause!(family("cos", 1, "sin", &["a", "b", "e", "f", "n", "p"]));
    // 1.7 (a + b cos^n)^m (A + B cos^n)
    try_clause!(cl.apply(
        &["cos"],
        || {
            let cn = || pw_(cl.trig("cos"), crate::rule::pat::dot("n"));
            t(vec![
                pw_(plus_(vec![o0("a"), times_(vec![o1("b"), cn()])]), o1("m")),
                plus_(vec![o0("A"), times_(vec![o1("B"), cn()])]),
            ])
        },
        |b| Ok(b.free(&["a", "b", "e", "f", "A", "B", "m", "n"])? && not_a0_int(b, "m")?),
        |b| {
            let sn = pw(b.t("sin", 1)?, b.g("n")?)?;
            let first = pw(plus_of(&[b.g("a")?, times_of(&[b.g("b")?, sn.clone()])?])?, b.g("m")?)?;
            times_of(&[first, plus_of(&[b.g("A")?, times_of(&[b.g("B")?, sn])?])?])
        },
    ));

    // ── Cotangent to tangent ───────────────────────────────────────────────

    // 2.0 (a trg)^m (b cot)^n
    for (f, h, s) in [("cos", "sin", 1), ("sin", "cos", -1), ("csc", "sec", -1), ("sec", "csc", 1)] {
        try_clause!(cl.apply(
            &[f, "cot"],
            || t(vec![cl.scaled("a", f, "m"), cl.scaled("b", "cot", "n")]),
            fr(&["a", "b", "e", "f", "m", "n"]),
            |b| times_of(&[sc(b, 1, "a", h, s, "m")?, sc(b, -1, "b", "tan", s, "n")?]),
        ));
    }
    // 2.1.1 (a + b cot)^n
    try_clause!(cl.apply(&["cot"], || cl.linear("a", "b", "cot", "n", false), fr(&["a", "b", "e", "f", "n"]), |b| {
        li(b, "a", -1, "b", "tan", 1, "n")
    }));
    // 2.1.2, 2.1.3 (d trg)^m (a + b cot)^n
    for (f, h, s) in [("csc", "sec", -1), ("sin", "cos", -1), ("cos", "sin", 1), ("sec", "csc", 1)] {
        try_clause!(cl.apply(
            &[f, "cot"],
            || t(vec![cl.scaled("d", f, "m"), cl.linear("a", "b", "cot", "n", true)]),
            fr(&["a", "b", "d", "e", "f", "m", "n"]),
            |b| times_of(&[sc(b, 1, "d", h, s, "m")?, li(b, "a", -1, "b", "tan", s, "n")?]),
        ));
    }
    // 2.2.1 (a + b cot)^m (c + d cot)^n
    try_clause!(cl.apply(
        &["cot"],
        || t(vec![cl.linear("a", "b", "cot", "m", false), cl.linear("c", "d", "cot", "n", false)]),
        fr(&["a", "b", "c", "d", "e", "f", "m", "n"]),
        |b| times_of(&[li(b, "a", -1, "b", "tan", 1, "m")?, li(b, "c", -1, "d", "tan", 1, "n")?]),
    ));
    // 2.2.3 (g cot)^p (a + b cot)^m (c + d cot|tan)^n
    for (f, h) in [("cot", "tan"), ("tan", "cot")] {
        try_clause!(cl.apply(
            &["cot", f],
            || t(vec![cl.scaled("g", "cot", "p"), cl.linear("a", "b", "cot", "m", false), cl.linear("c", "d", f, "n", false)]),
            fr(&["a", "b", "c", "d", "e", "f", "g", "m", "n", "p"]),
            |b| times_of(&[sc(b, -1, "g", "tan", 1, "p")?, li(b, "a", -1, "b", "tan", 1, "m")?, li(b, "c", -1, "d", h, 1, "n")?]),
        ));
    }
    // 2.3.1 (a + b cot)^m (c + d cot)^n (A + B cot)
    try_clause!(cl.apply(
        &["cot"],
        || {
            let ab = plus_(vec![o0("A"), times_(vec![o1("B"), cl.trig("cot")])]);
            t(vec![cl.linear("a", "b", "cot", "m", false), cl.linear("c", "d", "cot", "n", false), ab])
        },
        fr(&["a", "b", "c", "d", "e", "f", "A", "B", "m", "n"]),
        |b| {
            let ab = plus_of(&[b.g("A")?, neg(times_of(&[b.g("B")?, b.t("tan", 1)?])?)?])?;
            times_of(&[li(b, "a", -1, "b", "tan", 1, "m")?, li(b, "c", -1, "d", "tan", 1, "n")?, ab])
        },
    ));
    // 2.4.1 (a + b cot)^m (A + B cot + C cot^2), (a + b cot)^m (A + C cot^2)
    for with_b in [true, false] {
        try_clause!(cl.apply(
            &["cot"],
            || t(vec![cl.linear("a", "b", "cot", "m", false), cl.quadratic("cot", with_b.then_some("B"))]),
            move |b| b.free(if with_b { &["a", "b", "e", "f", "A", "B", "C", "m"] } else { &["a", "b", "e", "f", "A", "C", "m"] }),
            |b| times_of(&[li(b, "a", -1, "b", "tan", 1, "m")?, qu(b, -1, "tan", with_b)?]),
        ));
    }
    // 2.4.2 (a + b cot)^m (c + d cot)^n (A + B cot + C cot^2), ... (A + C cot^2)
    for with_b in [true, false] {
        try_clause!(cl.apply(
            &["cot"],
            || {
                t(vec![
                    cl.linear("a", "b", "cot", "m", false),
                    cl.linear("c", "d", "cot", "n", false),
                    cl.quadratic("cot", with_b.then_some("B")),
                ])
            },
            move |b| {
                b.free(if with_b { &["a", "b", "c", "d", "e", "f", "A", "B", "C", "m", "n"] } else { &["a", "b", "c", "d", "e", "f", "A", "C", "m", "n"] })
            },
            |b| times_of(&[li(b, "a", -1, "b", "tan", 1, "m")?, li(b, "c", -1, "d", "tan", 1, "n")?, qu(b, -1, "tan", with_b)?]),
        ));
    }
    // 2.7 (a + b (c cot)^n)^p, (d trg)^m (a + b (c cot)^n)^p
    try_clause!(family("cot", -1, "tan", &["a", "b", "c", "e", "f", "n", "p"]));

    // ── Cosecant to secant ─────────────────────────────────────────────────

    // 3.1.1 (a + b sec)^n
    try_clause!(cl.apply(&["sec"], || cl.linear("a", "b", "sec", "n", false), fr(&["a", "b", "e", "f", "n"]), |b| {
        li(b, "a", 1, "b", "csc", 1, "n")
    }));
    // 3.1.2, 3.1.3, 3.1.4 (g trg)^p (a + b sec)^m
    for (f, h, k, s, ks) in [("sec", "csc", 1, 1, 1), ("sin", "cos", 1, -1, -1), ("csc", "sec", 1, -1, -1), ("tan", "cot", -1, 1, 1)] {
        try_clause!(cl.apply(
            &[f, "sec"],
            || t(vec![cl.scaled("g", f, "p"), cl.linear("a", "b", "sec", "m", true)]),
            fr(&["a", "b", "e", "f", "g", "m", "p"]),
            |b| times_of(&[sc(b, k, "g", h, s, "p")?, li(b, "a", ks, "b", "csc", s, "m")?]),
        ));
    }
    // 3.2.1 (a + b sec)^m (c + d sec)^n
    try_clause!(cl.apply(
        &["sec"],
        || t(vec![cl.linear("a", "b", "sec", "m", false), cl.linear("c", "d", "sec", "n", false)]),
        fr(&["a", "b", "c", "d", "e", "f", "m", "n"]),
        |b| times_of(&[li(b, "a", 1, "b", "csc", 1, "m")?, li(b, "c", 1, "d", "csc", 1, "n")?]),
    ));
    // 3.2.2 (g sec|cos)^p (a + b sec)^m (c + d sec)^n
    for (g, gh) in [("sec", "csc"), ("cos", "sin")] {
        try_clause!(cl.apply(
            &[g, "sec"],
            || t(vec![cl.scaled("g", g, "p"), cl.linear("a", "b", "sec", "m", false), cl.linear("c", "d", "sec", "n", false)]),
            fr(&["a", "b", "c", "d", "e", "f", "g", "m", "n", "p"]),
            |b| times_of(&[sc(b, 1, "g", gh, 1, "p")?, li(b, "a", 1, "b", "csc", 1, "m")?, li(b, "c", 1, "d", "csc", 1, "n")?]),
        ));
    }
    // 3.3.1 (a + b sec)^m (d sec)^n (A + B sec)
    try_clause!(cl.apply(
        &["sec"],
        || {
            let ab = plus_(vec![o0("A"), times_(vec![o1("B"), cl.trig("sec")])]);
            t(vec![cl.linear("a", "b", "sec", "m", false), cl.scaled("d", "sec", "n"), ab])
        },
        fr(&["a", "b", "d", "e", "f", "A", "B", "m", "n"]),
        |b| {
            let ab = plus_of(&[b.g("A")?, times_of(&[b.g("B")?, b.t("csc", 1)?])?])?;
            times_of(&[li(b, "a", 1, "b", "csc", 1, "m")?, sc(b, 1, "d", "csc", 1, "n")?, ab])
        },
    ));
    // 3.3.1 (a + b sec)^m (c + d sec)^n (A + B sec)^p
    try_clause!(cl.apply(
        &["sec"],
        || {
            t(vec![
                cl.linear("a", "b", "sec", "m", false),
                cl.linear("c", "d", "sec", "n", false),
                cl.linear("A", "B", "sec", "p", false),
            ])
        },
        fr(&["a", "b", "c", "d", "e", "f", "A", "B", "m", "n", "p"]),
        |b| times_of(&[li(b, "a", 1, "b", "csc", 1, "m")?, li(b, "c", 1, "d", "csc", 1, "n")?, li(b, "A", 1, "B", "csc", 1, "p")?]),
    ));
    // 3.4.1 (a + b sec)^m (A + B sec + C sec^2), (a + b sec)^m (A + C sec^2)
    for with_b in [true, false] {
        try_clause!(cl.apply(
            &["sec"],
            || t(vec![cl.linear("a", "b", "sec", "m", false), cl.quadratic("sec", with_b.then_some("B"))]),
            move |b| b.free(if with_b { &["a", "b", "e", "f", "A", "B", "C", "m"] } else { &["a", "b", "e", "f", "A", "C", "m"] }),
            |b| times_of(&[li(b, "a", 1, "b", "csc", 1, "m")?, qu(b, 1, "csc", with_b)?]),
        ));
    }
    // 3.4.2 (a + b sec)^m (d sec)^n (A + B sec + C sec^2), ... (A + C sec^2)
    for with_b in [true, false] {
        try_clause!(cl.apply(
            &["sec"],
            || t(vec![cl.linear("a", "b", "sec", "m", false), cl.scaled("d", "sec", "n"), cl.quadratic("sec", with_b.then_some("B"))]),
            move |b| b.free(if with_b { &["a", "b", "d", "e", "f", "A", "B", "C", "m", "n"] } else { &["a", "b", "d", "e", "f", "A", "C", "m", "n"] }),
            |b| times_of(&[li(b, "a", 1, "b", "csc", 1, "m")?, sc(b, 1, "d", "csc", 1, "n")?, qu(b, 1, "csc", with_b)?]),
        ));
    }
    // 3.7 (a + b (c csc)^n)^p, (d trg)^m (a + b (c csc)^n)^p
    try_clause!(family("csc", -1, "sec", &["a", "b", "c", "e", "f", "n", "p"]));

    Ok(u.clone())
}

pub fn deactivate(u: &Basic, x: &Basic) -> R<Basic> {
    use sympy_extras_core::core::basic::Function as F;
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    // Mathematica's Csc[v] for Sin[v]^-1 (Csc[v]^n for Sin[v]^-n)
    if let Some((g, n)) = crate::expr::reciprocal_power(u) {
        let recip = crate::expr::build(crate::expr::function_name(g).expect("reciprocal name"), vec![u.args()[0].args()[0].clone()])?;
        return Ok(pow(&deactivate(&recip, x)?, &Basic::int(n))?);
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
    let (trig, back) = hyperbolic_as_trig(&activate(&a[0])?)?;
    let reduced = sympy_extras_core::simplify::fu::sincos_to_sum(&trig)?;
    let reduced = if back.is_empty() { reduced } else { crate::utils::base::replace_all(&reduced, back)? };
    expand_mma(&reduced)
}

/// Mathematica's `TrigReduce` reduces `Sinh`/`Cosh` products too: write
/// `sinh(u)` as `-I*sin(t)` and `cosh(u)` as `cos(t)` with a fresh symbol `t`
/// per argument (so they do not evaluate back), and return the substitutions
/// `t -> I*u` that restore them after the reduction.
fn hyperbolic_as_trig(u: &Basic) -> R<(Basic, Vec<(Basic, Basic)>)> {
    fn collect(e: &Basic, out: &mut Vec<Basic>) {
        if matches!(e.head(), Head::Function(Function::Sinh | Function::Cosh)) {
            if !out.contains(&e.args()[0]) {
                out.push(e.args()[0].clone());
            }
        }
        for a in e.args() {
            collect(a, out);
        }
    }
    let mut args = Vec::new();
    collect(u, &mut args);
    if args.is_empty() {
        return Ok((u.clone(), Vec::new()));
    }
    let i = Basic::imaginary_unit();
    let apply = sympy_extras_core::functions::apply_function;
    let mut forward = Vec::new();
    let mut back = Vec::new();
    for (k, arg) in args.iter().enumerate() {
        let t = crate::expr::sym(&format!("_hyp{k}"));
        let sinh = apply(Function::Sinh, &[arg.clone()])?;
        let cosh = apply(Function::Cosh, &[arg.clone()])?;
        forward.push((sinh, mul(&[neg(&i)?, apply(Function::Sin, &[t.clone()])?])?));
        forward.push((cosh, apply(Function::Cos, &[t.clone()])?));
        back.push((t, mul(&[i.clone(), arg.clone()])?));
    }
    Ok((crate::utils::base::replace_all(u, forward)?, back))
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
    let v = show_consts(&sympy_extras_core::polys::polytools::sqf(&hide_consts(u)?, &[], false)?)?;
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
    let g = show_consts(&sympy_extras_core::polys::polytools::gcd_expr(&hide_consts(&a[0])?, &hide_consts(&a[1])?, &[])?)?;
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
    if !(is_free(a, x) && is_free(b, x) && is_polynomial(u, x)?) {
        return Err(RubiError::Type("ExpandLinearProduct of a non-polynomial".into()));
    }
    let shifted = replace_all(u, vec![(x.clone(), div(&sub(x, a)?, b)?)])?;
    let Some(cs) = poly_coefficients(&shifted, x)? else {
        return Err(RubiError::Type("ExpandLinearProduct of a non-polynomial".into()));
    };
    let lin = add(&[a.clone(), mul(&[b.clone(), x.clone()])?])?;
    let mut ts = Vec::new();
    for (i, c) in cs.iter().enumerate() {
        let c = simplify_term(c, x)?;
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

// ─── ExpandIntegrand (Rubi's IntegrationUtilityFunctions.m, "Expansion functions") ───

thread_local! {
    /// The nesting depth of `ExpandIntegrand` (a guard: Rubi's clauses
    /// recurse on smaller expressions, the guard only stops a runaway).
    static EXPAND_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The counter of the fresh symbols of `Module[{q}, ...]` and `SmartApart`.
    static FRESH: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The largest nesting of `ExpandIntegrand` (deeper: `u` unexpanded).
const EXPAND_MAX_DEPTH: usize = 40;

/// A fresh symbol (Mathematica's `Module` local `name$nnn`); a plain symbol,
/// so that the matcher can read the expressions holding it.
fn fresh_symbol(name: &str) -> Basic {
    let n = FRESH.with(|c| {
        let v = c.get() + 1;
        c.set(v);
        v
    });
    crate::expr::sym(&format!("{name}$rubi{n}"))
}

/// A small integer value.
fn small_int(e: &Basic) -> Option<i64> {
    rational(e).filter(|r| r.is_int()).and_then(|r| sympy_extras_core::numbers::numer(r).to_string().parse::<i64>().ok())
}

fn neg(e: &Basic) -> R<Basic> {
    Ok(mul(&[int(-1), e.clone()])?)
}

fn terms_of(u: &Basic) -> Vec<Basic> {
    if u.is_add() { u.args().to_vec() } else { vec![u.clone()] }
}

fn factors_of(u: &Basic) -> Vec<Basic> {
    if u.is_mul() { u.args().to_vec() } else { vec![u.clone()] }
}

fn lin_of(a: &Basic, b: &Basic, x: &Basic) -> R<Basic> {
    Ok(add(&[a.clone(), mul(&[b.clone(), x.clone()])?])?)
}

impl Bound<'_> {
    fn int_of(&self, name: &str) -> R<Option<i64>> {
        Ok(small_int(&self.g(name)?))
    }

    /// `IGtQ[name, k]`.
    fn igt(&self, name: &str, k: i64) -> R<bool> {
        Ok(self.int_of(name)?.is_some_and(|v| v > k))
    }

    /// `ILtQ[name, k]`.
    fn ilt(&self, name: &str, k: i64) -> R<bool> {
        Ok(self.int_of(name)?.is_some_and(|v| v < k))
    }

    fn poly(&self, name: &str) -> R<bool> {
        is_polynomial(&self.g(name)?, self.x)
    }
}

/// The bindings of the first match of `pattern` against `subject` whose
/// condition holds.
fn clause_match(subject: &omnimatch::Expr, x: &Basic, pattern: omnimatch::Expr, cond: impl Fn(&Bound) -> R<bool>) -> Option<crate::rule::Binds> {
    first_match(subject, pattern, |b| cond(&Bound { b, x }))
}

/// Mathematica's `Expand[u, x]`: the parts of `u` with `x` expanded, the
/// factors free of `x` left alone.
fn expand_in(u: &Basic, x: &Basic) -> R<Basic> {
    if is_free(u, x) {
        return Ok(u.clone());
    }
    if u.is_add() {
        let ts: Vec<Basic> = u.args().iter().map(|t| expand_in(t, x)).collect::<R<_>>()?;
        return Ok(add(&ts)?);
    }
    if u.is_mul() {
        let (free, rest): (Vec<Basic>, Vec<Basic>) = u.args().iter().cloned().partition(|f| is_free(f, x));
        if !free.is_empty() {
            let e = expand_mma(&mul(&rest)?)?;
            return times_each(&e, &mul(&free)?);
        }
    }
    expand_mma(u)
}

/// `Distribute[u, Plus, Times]`: the product `u` multiplied out over its sum
/// factors.
fn distribute_plus(u: &Basic) -> R<Basic> {
    if !u.is_mul() {
        return Ok(u.clone());
    }
    let mut acc: Vec<Basic> = vec![Basic::one()];
    for f in u.args() {
        let ts = terms_of(f);
        if acc.len() * ts.len() > 20_000 {
            return Err(RubiError::Type("Distribute of too many terms".into()));
        }
        let mut next = Vec::with_capacity(acc.len() * ts.len());
        for a in &acc {
            for t in &ts {
                next.push(mul(&[a.clone(), t.clone()])?);
            }
        }
        acc = next;
    }
    Ok(add(&acc)?)
}

/// `SimplifyTerm[u, x]`: `NormalizeIntegrand[Together[Simplify[u]], x]`.
fn simplify_term(u: &Basic, x: &Basic) -> R<Basic> {
    let w = core_together(&simplify_small(u)?, false, true)?;
    normalize_integrand(&[w, x.clone()])
}

/// Whether `r` provably depends on `x`: its numeric values at two points
/// differ (then no simplification makes it free of `x`).
fn numerically_depends_on(r: &Basic, x: &Basic) -> bool {
    if has_undefined(r) {
        return false;
    }
    let mut syms: Vec<Basic> = r.free_symbols().into_iter().filter(|s| s != x).collect();
    syms.sort_by(|p, q| p.compare(q).cmp(&0));
    let at = |xv: (i64, i64)| {
        let mut values: Vec<(Basic, Basic)> = syms
            .iter()
            .enumerate()
            .map(|(i, s)| (s.clone(), Basic::from_rational(sympy_extras_core::numbers::rat(7 + 3 * i as i64, 10 + i as i64))))
            .collect();
        values.push((x.clone(), Basic::from_rational(sympy_extras_core::numbers::rat(xv.0, xv.1))));
        sympy_extras_core::numeric::reliable_complex(r, 15, &values)
    };
    match (at((5, 13)), at((11, 7))) {
        (Some((a, b)), Some((c, d))) => {
            let scale = 1.0 + (a * a + b * b).sqrt().max((c * c + d * d).sqrt());
            ((a - c).powi(2) + (b - d).powi(2)).sqrt() > 1e-8 * scale
        }
        _ => false,
    }
}

/// Rubi's `UnifySum[u, x]`: the terms of the sum `u` with the same factors
/// of `x` collected into one (`UnifyTerms`, `UnifyTerm`); `SimplifyTerm[u,
/// x]` for a non-sum.
fn unify_sum_rubi(u: &Basic, x: &Basic) -> R<Basic> {
    if !u.is_add() {
        return simplify_term(u, x);
    }
    // UnifyTerms[lst] = UnifyTerm[First[lst], UnifyTerms[Rest[lst]]]
    let mut lst: Vec<Basic> = Vec::new();
    for term in u.args().iter().rev() {
        let mut merged = false;
        for l in lst.iter_mut() {
            let q = div(l, term)?;
            if !is_free(&q, x) && numerically_depends_on(&q, x) {
                continue;
            }
            let tmp = simplify_small(&q)?;
            if is_free(&tmp, x) {
                *l = mul(&[add(&[Basic::one(), tmp])?, term.clone()])?;
                merged = true;
                break;
            }
        }
        if !merged {
            lst.push(term.clone());
        }
    }
    Ok(add(&lst)?)
}

/// The parts `(v, a, b)` of a term `v/(a + b*x)` (`a` not zero, `a` and `b`
/// free of `x`), one for each such factor of the term.
fn reciprocal_linear_parts(t: &Basic, x: &Basic) -> R<Vec<(Basic, Basic, Basic)>> {
    let mut out = Vec::new();
    if !t.is_mul() {
        return Ok(out);
    }
    for (i, f) in t.args().iter().enumerate() {
        if !(f.is_pow() && small_int(&f.args()[1]) == Some(-1) && f.args()[0].is_add()) {
            continue;
        }
        let base = &f.args()[0];
        let (dep, free): (Vec<Basic>, Vec<Basic>) = base.args().iter().cloned().partition(|s| !is_free(s, x));
        if dep.len() != 1 || free.is_empty() {
            continue;
        }
        let b = if dep[0] == *x {
            Basic::one()
        } else if dep[0].is_mul() && dep[0].args().iter().filter(|g| *g == x).count() == 1 && dep[0].args().iter().all(|g| g == x || is_free(g, x)) {
            div(&dep[0], x)?
        } else {
            continue;
        };
        let rest: Vec<Basic> = t.args().iter().enumerate().filter(|(j, _)| *j != i).map(|(_, g)| g.clone()).collect();
        out.push((mul(&rest)?, add(&free)?, b));
    }
    Ok(out)
}

/// The pairs of terms `e/(a + b*x)`, `f/(c + d*x)` of a sum of at least
/// three terms (`u_ + e_/(a_ + b_.*x_) + f_/(c_ + d_.*x_)`) for which
/// `combine(e, a, b, f, c, d)` gives a term: the sum with the pair replaced.
fn combine_reciprocal_pair(
    u: &Basic,
    x: &Basic,
    combine: impl Fn(&Basic, &Basic, &Basic, &Basic, &Basic, &Basic) -> R<Option<Basic>>,
) -> R<Option<Basic>> {
    if !u.is_add() || u.args().len() < 3 {
        return Ok(None);
    }
    let ts = u.args();
    let parts: Vec<Vec<(Basic, Basic, Basic)>> = ts.iter().map(|t| reciprocal_linear_parts(t, x)).collect::<R<_>>()?;
    for i in 0..ts.len() {
        for j in 0..ts.len() {
            if i == j {
                continue;
            }
            for (e, a, b) in &parts[i] {
                for (f, c, d) in &parts[j] {
                    if let Some(w) = combine(e, a, b, f, c, d)? {
                        let rest: Vec<Basic> = ts.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, t)| t.clone()).collect();
                        return Ok(Some(add(&[add(&rest)?, w])?));
                    }
                }
            }
        }
    }
    Ok(None)
}

/// `CollectReciprocals[u, x]`: `e/(a + b x) + f/(c + d x)` with `b c + a d
/// == 0` combined into one term over `a c + b d x^2`.
fn collect_reciprocals(u: &Basic, x: &Basic) -> R<Basic> {
    let found = combine_reciprocal_pair(u, x, |e, a, b, f, c, d| {
        if !(is_free(e, x) && is_free(f, x)) {
            return Ok(None);
        }
        let bc_ad = add(&[mul(&[b.clone(), c.clone()])?, mul(&[a.clone(), d.clone()])?])?;
        if !eq(&bc_ad, &Basic::zero())? {
            return Ok(None);
        }
        let den = add(&[mul(&[a.clone(), c.clone()])?, mul(&[b.clone(), d.clone(), pow(x, &int(2))?])?])?;
        let de_bf = add(&[mul(&[d.clone(), e.clone()])?, mul(&[b.clone(), f.clone()])?])?;
        let ce_af = add(&[mul(&[c.clone(), e.clone()])?, mul(&[a.clone(), f.clone()])?])?;
        if eq(&de_bf, &Basic::zero())? {
            return Ok(Some(div(&ce_af, &den)?));
        }
        if eq(&ce_af, &Basic::zero())? {
            return Ok(Some(div(&mul(&[de_bf, x.clone()])?, &den)?));
        }
        Ok(None)
    })?;
    match found {
        Some(v) => collect_reciprocals(&v, x),
        None => Ok(u.clone()),
    }
}

/// `ExpandCleanup[u, x]`: the expanded sum `u` tidied (reciprocals of
/// linears collected, each term simplified, like terms unified).
fn expand_cleanup(u: &Basic, x: &Basic) -> R<Basic> {
    // u + v/(a + b x) + w/(c + d x) with b c + a d == 0 and d v + b w == 0
    let found = combine_reciprocal_pair(u, x, |v, a, b, w, c, d| {
        let bc_ad = add(&[mul(&[b.clone(), c.clone()])?, mul(&[a.clone(), d.clone()])?])?;
        let dv_bw = add(&[mul(&[d.clone(), v.clone()])?, mul(&[b.clone(), w.clone()])?])?;
        if !(eq(&bc_ad, &Basic::zero())? && eq(&dv_bw, &Basic::zero())?) {
            return Ok(None);
        }
        let num = add(&[mul(&[c.clone(), v.clone()])?, mul(&[a.clone(), w.clone()])?])?;
        let den = add(&[mul(&[a.clone(), c.clone()])?, mul(&[b.clone(), d.clone(), pow(x, &int(2))?])?])?;
        Ok(Some(div(&num, &den)?))
    })?;
    if let Some(v) = found {
        return expand_cleanup(&v, x);
    }
    let v = collect_reciprocals(u, x)?;
    if !v.is_add() {
        return Ok(v);
    }
    let ts: Vec<Basic> = v.args().iter().map(|t| simplify_term(t, x)).collect::<R<_>>()?;
    let v = add(&ts)?;
    if v.is_add() { unify_sum_rubi(&v, x) } else { Ok(v) }
}

/// `MergeMonomials[u, x]`: products of powers of the same linear merged.
fn merge_monomials(u: &Basic, x: &Basic) -> R<Basic> {
    use crate::rule::pat::{dot, lit};
    let Ok(subject) = crate::expr::to_expr(u) else { return merge_monomials_last(u, x) };
    let xl = || lit(x.clone());
    let lin = |a: &str, b: &str| plus_(vec![o0(a), times_(vec![o1(b), xl()])]);
    // u.*(a. + b.*x)^m.*(c. + d.*x)^n. -> u*b^m/d^m*(c + d*x)^(m + n)
    if let Some(b) = clause_match(&subject, x, times_(vec![o1("u"), pw_(lin("a", "b"), o1("m")), pw_(lin("c", "d"), o1("n"))]), |b| {
        Ok(b.free(&["a", "b", "c", "d"])? && b.integer("m")? && {
            let det = sub(&mul(&[b.g("b")?, b.g("c")?])?, &mul(&[b.g("a")?, b.g("d")?])?)?;
            eq(&det, &Basic::zero())?
        })
    }) {
        let b = Bound { b: &b, x };
        let (m, n) = (b.g("m")?, b.g("n")?);
        let ratio = pw(div(&b.g("b")?, &b.g("d")?)?, m.clone())?;
        return times_of(&[b.g("u")?, ratio, pw(lin_of(&b.g("c")?, &b.g("d")?, x)?, add(&[m, n])?)?]);
    }
    // u.*(a. + b.*x)^m.*(c*(a. + b.*x)^n.)^p -> u*(c*(a + b*x)^n)^(m/n + p)/c^(m/n)
    if let Some(b) = clause_match(
        &subject,
        x,
        times_(vec![o1("u"), pw_(lin("a", "b"), o1("m")), pw_(times_(vec![dot("c"), pw_(lin("a", "b"), o1("n"))]), dot("p"))]),
        |b| Ok(b.free(&["a", "b", "c", "m", "n", "p"])? && is_integer(&div(&b.g("m")?, &b.g("n")?)?)),
    ) {
        let b = Bound { b: &b, x };
        let k = div(&b.g("m")?, &b.g("n")?)?;
        let inner = mul(&[b.g("c")?, pw(lin_of(&b.g("a")?, &b.g("b")?, x)?, b.g("n")?)?])?;
        return times_of(&[b.g("u")?, pw(inner, add(&[k.clone(), b.g("p")?])?)?, pw(b.g("c")?, neg(&k)?)?]);
    }
    // a.*u^m -> a*u^Simplify[m]
    if let Some(b) = clause_match(&subject, x, times_(vec![o1("a"), pw_(dot("u"), dot("m"))]), |b| b.free(&["a", "m"])) {
        let b = Bound { b: &b, x };
        return times_of(&[b.g("a")?, pw(b.g("u")?, simplify_small(&b.g("m")?)?)?]);
    }
    merge_monomials_last(u, x)
}

/// The last clause of `MergeMonomials`: `Cancel[u]` for a linear `u`.
fn merge_monomials_last(u: &Basic, x: &Basic) -> R<Basic> {
    if truth(&linear_q(&[u.clone(), x.clone()])?) {
        return cancel(&[u.clone()]);
    }
    Ok(u.clone())
}

/// `DistributeOverTerms[u, v, x]`: `u` times the terms of `v` (the terms
/// with `x` merged by `MergeMonomials`).
fn distribute_over_terms(u: &Basic, v: &Basic, x: &Basic) -> R<Basic> {
    let w = nonfree_terms(&[v.clone(), x.clone()])?;
    let free = mul(&[u.clone(), free_terms(&[v.clone(), x.clone()])?])?;
    let rest = if w.is_add() {
        let ts: Vec<Basic> = w.args().iter().map(|t| merge_monomials(&mul(&[u.clone(), t.clone()])?, x)).collect::<R<_>>()?;
        add(&ts)?
    } else {
        merge_monomials(&mul(&[u.clone(), w])?, x)?
    };
    Ok(add(&[free, rest])?)
}

/// `CollectRecipTerms[u, x]`: `A/x + B/(d + e x)` with `B + A e == 0` as
/// `A d/(x (d + e x))`.
fn collect_recip_terms(u: &Basic, x: &Basic) -> R<Basic> {
    use crate::rule::pat::{dot, lit};
    let Ok(subject) = crate::expr::to_expr(u) else { return Ok(u.clone()) };
    let pat = plus_(vec![
        o0("u"),
        times_(vec![o1("A"), pw_(lit(x.clone()), crate::rule::pat::int(-1))]),
        times_(vec![o1("B"), pw_(plus_(vec![dot("d"), times_(vec![o1("e"), lit(x.clone())])]), crate::rule::pat::int(-1))]),
    ]);
    if let Some(b) = clause_match(&subject, x, pat, |b| {
        Ok(b.free(&["A", "B", "d", "e"])? && eq(&add(&[b.g("B")?, mul(&[b.g("A")?, b.g("e")?])?])?, &Basic::zero())?)
    }) {
        let b = Bound { b: &b, x };
        let d = b.g("d")?;
        let den = mul(&[x.clone(), lin_of(&d, &b.g("e")?, x)?])?;
        return Ok(add(&[b.g("u")?, div(&mul(&[b.g("A")?, d])?, &den)?])?);
    }
    Ok(u.clone())
}

// ── SmartApart ──────────────────────────────────────────────────────────────

/// `GensymSubst[u, x, alst]` (with `MakeAssocList`): the kernels of `u` free
/// of `x` that are not sums, products or integer powers replaced by fresh
/// symbols (recorded in `alst`).
fn gensym_subst(u: &Basic, x: &Basic, alst: &mut Vec<(Basic, Basic)>) -> R<Basic> {
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    if u.is_pow() && is_integer(&u.args()[1]) {
        return Ok(pow(&gensym_subst(&u.args()[0], x, alst)?, &u.args()[1])?);
    }
    if u.is_add() || u.is_mul() {
        let args: Vec<Basic> = u.args().iter().map(|a| gensym_subst(a, x, alst)).collect::<R<_>>()?;
        return Ok(if u.is_add() { add(&args)? } else { mul(&args)? });
    }
    if is_free(u, x) {
        if let Some((g, _)) = alst.iter().find(|(_, k)| k == u) {
            return Ok(g.clone());
        }
        let g = fresh_symbol("Rubi");
        alst.push((g.clone(), u.clone()));
        return Ok(g);
    }
    Ok(u.clone())
}

/// `Apart[u, v]`, a polynomial in `v` (or a non-rational function) left alone.
fn apart_in(u: &Basic, v: &Basic) -> R<Basic> {
    if !is_rational_function(u, v) {
        return Ok(u.clone());
    }
    let (_, d) = as_numer_denom(u)?;
    if is_free(&d, v) {
        return Ok(u.clone());
    }
    show_consts(&sympy_extras_core::polys::partfrac::apart(&hide_consts(u)?, Some(v), false)?)
}

/// The kernels of `u` containing `x`: `x` itself and the applications of
/// functions; `None` when `u` has a fractional power of an expression with
/// `x` (not a rational function of its kernels).
fn x_kernels(u: &Basic, x: &Basic, out: &mut Vec<Basic>) -> bool {
    if is_free(u, x) {
        return true;
    }
    if u == x {
        if !out.contains(u) {
            out.push(u.clone());
        }
        return true;
    }
    if u.is_add() || u.is_mul() {
        return u.args().iter().all(|a| x_kernels(a, x, out));
    }
    if u.is_pow() {
        return is_integer(&u.args()[1]) && x_kernels(&u.args()[0], x, out);
    }
    if matches!(u.head(), Head::Function(_) | Head::Undefined(_)) {
        if !out.contains(u) {
            out.push(u.clone());
        }
        return true;
    }
    false
}

/// `Apart[u]` (no variable): the partial fractions of `u` in its kernel when
/// `u` is a rational function of one kernel with `x` (`x`, `sin(x)`, ...).
fn apart_kernel(u: &Basic, x: &Basic) -> R<Basic> {
    let mut ks = Vec::new();
    if !x_kernels(u, x, &mut ks) || ks.len() != 1 {
        return Ok(u.clone());
    }
    let k = ks.pop().expect("one kernel");
    if k == *x {
        return apart_in(u, x);
    }
    let y = fresh_symbol("y");
    let map: std::collections::HashMap<Basic, Basic> = [(k.clone(), y.clone())].into_iter().collect();
    let w = sympy_extras_core::core::function::xreplace_evaluated(u, &map)?;
    if !is_free(&w, x) {
        return Ok(u.clone());
    }
    let v = apart_in(&w, &y)?;
    replace_all(&v, vec![(y, k)])
}

/// `SmartApart[u, x]` and `SmartApart[u, v, x]` (`var`: `v`): `Apart` with
/// the kernels free of `x` held as symbols.
fn smart_apart(u: &Basic, x: &Basic, var: Option<&Basic>) -> R<Basic> {
    let mut alst = Vec::new();
    let g = gensym_subst(u, x, &mut alst)?;
    let tmp = match var {
        Some(v) => apart_in(&g, v)?,
        None => apart_kernel(&g, x)?,
    };
    let back = replace_all(&tmp, alst)?;
    if back.has(&Basic::atom(Head::NaN)) || back.has(&Basic::atom(Head::ComplexInfinity)) {
        return Ok(u.clone());
    }
    Ok(back)
}

/// `ExpandAlgebraicFunction[u, x]`: a product with a sum factor (or a
/// positive integer power of a sum) distributed; `None` otherwise.
fn expand_algebraic_function(u: &Basic, x: &Basic) -> R<Option<Basic>> {
    let fs = factors_of(u);
    let rest_of = |i: usize| -> R<Basic> { Ok(mul(&fs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, g)| g.clone()).collect::<Vec<_>>())?) };
    // u_Plus*v_ with u not free of x
    for (i, f) in fs.iter().enumerate() {
        if f.is_add() && !is_free(f, x) && fs.len() > 1 {
            return Ok(Some(times_each(f, &rest_of(i)?)?));
        }
    }
    // u_Plus^n_*v_. with n a positive integer
    for (i, f) in fs.iter().enumerate() {
        if f.is_pow() && f.args()[0].is_add() && !is_free(&f.args()[0], x) && small_int(&f.args()[1]).is_some_and(|n| n > 0) {
            let w = expand_in(f, x)?;
            if w.is_add() {
                return Ok(Some(times_each(&w, &rest_of(i)?)?));
            }
        }
    }
    Ok(None)
}

/// `ExpandExpression[u, x]`: `u` expanded into a sum (algebraic expansion,
/// partial fractions, `Expand`), tidied by `ExpandCleanup`; else
/// `SimplifyTerm[u, x]`.
pub fn expand_expression(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    if truth(&algebraic_function_q(&[u.clone(), x.clone()])?) && !is_rational_function(u, x) {
        if let Some(v) = expand_algebraic_function(u, x)? {
            if v.is_add() {
                return expand_cleanup(&v, x);
            }
        }
    }
    let v = smart_apart(u, x, None)?;
    if v.is_add() {
        return expand_cleanup(&v, x);
    }
    let v = smart_apart(&rational_function_factors(a)?, x, Some(x))?;
    if v.is_add() {
        let w = nonrational_function_factors(a)?;
        return expand_cleanup(&times_each(&v, &w)?, x);
    }
    let v = expand_in(u, x)?;
    if v.is_add() {
        return expand_cleanup(&v, x);
    }
    let v = expand_mma(u)?;
    if v.is_add() {
        return expand_cleanup(&v, x);
    }
    simplify_term(u, x)
}

// ── Rt ─────────────────────────────────────────────────────────────────────

/// `SplitProduct[func, u]`: the first factor `v` of `u` with `func[v]` and
/// `u/v`.
fn split_product_by(u: &Basic, func: &dyn Fn(&Basic) -> R<bool>) -> R<Option<(Basic, Basic)>> {
    if u.is_mul() {
        let fs = u.args();
        for (i, f) in fs.iter().enumerate() {
            if func(f)? {
                let rest: Vec<Basic> = fs.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, g)| g.clone()).collect();
                return Ok(Some((f.clone(), mul(&rest)?)));
            }
        }
        return Ok(None);
    }
    Ok(if func(u)? { Some((u.clone(), Basic::one())) } else { None })
}

fn odd_power(u: &Basic) -> bool {
    u.is_pow() && small_int(&u.args()[1]).is_some_and(|n| n % 2 != 0)
}

fn neg_q_of(u: &Basic) -> R<bool> {
    Ok(truth(&neg_q(&[u.clone()])?))
}

/// `AtomBaseQ[u]`.
fn atom_base_q(u: &Basic) -> R<bool> {
    Ok(u.args().is_empty() || (odd_power(u) && atom_base_q(&u.args()[0])?))
}

/// `SumBaseQ[u]`.
fn sum_base_q(u: &Basic) -> R<bool> {
    Ok(u.is_add() || (odd_power(u) && sum_base_q(&u.args()[0])?))
}

/// `NegSumBaseQ[u]`.
fn neg_sum_base_q(u: &Basic) -> R<bool> {
    Ok((u.is_add() && neg_q_of(&u.args()[0])?) || (odd_power(u) && neg_sum_base_q(&u.args()[0])?))
}

/// `AllNegTermQ[u]`.
fn all_neg_term_q(u: &Basic) -> R<bool> {
    if odd_power(u) {
        return all_neg_term_q(&u.args()[0]);
    }
    if u.is_add() {
        for t in u.args() {
            if !neg_q_of(t)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    neg_q_of(u)
}

/// `SomeNegTermQ[u]`.
fn some_neg_term_q(u: &Basic) -> R<bool> {
    if odd_power(u) {
        return some_neg_term_q(&u.args()[0]);
    }
    if u.is_add() {
        for t in u.args() {
            if neg_q_of(t)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    neg_q_of(u)
}

/// `TrigSquare[u]`: `a - a Sin[z]^2` as `a Cos[z]^2` (and `Cos` likewise).
fn trig_square(u: &Basic) -> R<Option<Basic>> {
    if !u.is_add() {
        return Ok(None);
    }
    let square = |f: &Basic| -> Option<(Function, Basic)> {
        if f.is_pow() && small_int(&f.args()[1]) == Some(2) {
            if let Head::Function(g @ (Function::Sin | Function::Cos)) = f.args()[0].head() {
                return Some((*g, f.args()[0].args()[0].clone()));
            }
        }
        None
    };
    for (i, t) in u.args().iter().enumerate() {
        let Some(found) = factors_of(t).iter().enumerate().find_map(|(j, f)| square(f).map(|s| (j, s))) else { continue };
        let (j, (g, z)) = found;
        let coef = mul(&factors_of(t).iter().enumerate().filter(|(k, _)| *k != j).map(|(_, f)| f.clone()).collect::<Vec<_>>())?;
        let rest = add(&u.args().iter().enumerate().filter(|(k, _)| *k != i).map(|(_, f)| f.clone()).collect::<Vec<_>>())?;
        if eq(&add(&[coef, rest.clone()])?, &Basic::zero())? {
            let other = if g == Function::Sin { Function::Cos } else { Function::Sin };
            let tr = sympy_extras_core::functions::apply_function(other, &[z])?;
            return Ok(Some(mul(&[rest, pow(&tr, &int(2))?])?));
        }
        return Ok(None);
    }
    Ok(None)
}

fn nth_root(u: &Basic, n: i64) -> R<Basic> {
    Ok(pow(u, &Basic::from_rational(sympy_extras_core::numbers::rat(1, n)))?)
}

/// Rubi's `Rt[u, n]`: the simplest `n`-th root of `u` (`RtAux` of
/// `TogetherSimplify[u]`).
fn rt_simplest(u: &Basic, n: i64) -> R<Basic> {
    rt_aux(&together_simplify(&[u.clone()])?, n, 0)
}

fn rt_aux(u: &Basic, n: i64, depth: usize) -> R<Basic> {
    if depth > 40 {
        return nth_root(u, n);
    }
    let rec = |v: &Basic| rt_aux(v, n, depth + 1);
    let both = |f: &Basic, g: &Basic| -> R<Basic> { Ok(mul(&[rec(f)?, rec(g)?])?) };
    if u.is_pow() {
        return Ok(pow(&u.args()[0], &div(&u.args()[1], &int(n))?)?);
    }
    if let Head::Function(Function::Exp) = u.head() {
        return Ok(sympy_extras_core::functions::apply_function(Function::Exp, &[div(&u.args()[0], &int(n))?])?);
    }
    if u.is_mul() {
        let gt0 = |f: &Basic| -> R<bool> { Ok(truth(&gt_q(&[f.clone(), Basic::zero()])?)) };
        if let Some((f, r)) = split_product_by(u, &gt0)? {
            return both(&f, &r);
        }
        let lt0 = |f: &Basic| -> R<bool> { Ok(truth(&lt_q(&[f.clone(), Basic::zero()])?)) };
        if let Some((f, v)) = split_product_by(u, &lt0)? {
            if !eq(&f, &int(-1))? {
                return both(&neg(&f)?, &neg(&v)?);
            }
            if v.is_pow() && truth(&lt_q(&[v.args()[1].clone(), Basic::zero()])?) {
                let w = neg(&pow(&v.args()[0], &neg(&v.args()[1])?)?)?;
                return Ok(div(&Basic::one(), &rec(&w)?)?);
            }
            if v.is_mul() {
                if split_product_by(&v, &sum_base_q)?.is_some() {
                    let preds: [&dyn Fn(&Basic) -> R<bool>; 4] = [&all_neg_term_q, &neg_sum_base_q, &some_neg_term_q, &sum_base_q];
                    for p in preds {
                        if let Some((f1, r1)) = split_product_by(&v, p)? {
                            return both(&neg(&f1)?, &r1);
                        }
                    }
                }
                if let Some((f1, r1)) = split_product_by(&v, &atom_base_q)? {
                    return both(&neg(&f1)?, &r1);
                }
                return both(&neg(&first_arg(&v))?, &rest_args(&v)?);
            }
            if n % 2 != 0 {
                return neg(&rec(&v)?);
            }
            return nth_root(u, n);
        }
        if let Some((f, r)) = split_product_by(u, &all_neg_term_q)? {
            if split_product_by(&r, &sum_base_q)?.is_some() {
                return both(&neg(&f)?, &neg(&r)?);
            }
        }
        if let Some((f, r)) = split_product_by(u, &neg_sum_base_q)? {
            if split_product_by(&r, &neg_sum_base_q)?.is_some() {
                return both(&neg(&f)?, &neg(&r)?);
            }
        }
        let fs: Vec<Basic> = u.args().iter().map(rec).collect::<R<_>>()?;
        return Ok(mul(&fs)?);
    }
    if let Some(v) = trig_square(u)? {
        return rec(&v);
    }
    if n % 2 != 0 && truth(&lt_q(&[u.clone(), Basic::zero()])?) {
        return neg(&rec(&neg(u)?)?);
    }
    if let Some((a, b)) = complex_parts(u) {
        if b != Basic::zero() {
            let m = add(&[pow(&a, &int(2))?, pow(&b, &int(2))?])?;
            let (p, q) = (div(&a, &m)?, div(&b, &m)?);
            if !(is_integer(&a) && is_integer(&b)) && is_integer(&p) && is_integer(&q) {
                let w = sub(&p, &mul(&[q, i_()])?)?;
                return Ok(div(&Basic::one(), &rec(&w)?)?);
            }
            return nth_root(u, n);
        }
    }
    if n % 2 != 0 && neg_q_of(u)? && truth(&pos_q(&[neg(u)?])?) {
        return neg(&rec(&neg(u)?)?);
    }
    nth_root(u, n)
}

/// `{Numerator[Rt[u, n]], Denominator[Rt[u, n]]}`.
fn rt_parts(u: &Basic, n: i64) -> R<(Basic, Basic)> {
    Ok(as_numer_denom(&rt_simplest(u, n)?)?)
}

/// `(-1)^(p/q)`.
fn minus_one_to(p: i64, q: i64) -> R<Basic> {
    Ok(pow(&int(-1), &Basic::from_rational(sympy_extras_core::numbers::rat(p, q)))?)
}

/// `Sum[f[k], {k, 1, n}]`.
fn sum_k(n: i64, f: impl Fn(i64) -> R<Basic>) -> R<Basic> {
    if !(1..=1000).contains(&n) {
        return Err(RubiError::Type("Sum of too many terms".into()));
    }
    let ts: Vec<Basic> = (1..=n).map(f).collect::<R<_>>()?;
    Ok(add(&ts)?)
}

/// `ExpandBinomial[a, b, m, n, u, x]`: `u^m/(a + b u^n)` (`0 < m < n`) as a
/// sum of terms `c/(r + s u^g)`.
fn expand_binomial(a: &Basic, b: &Basic, m: i64, n: i64, u: &Basic, x: &Basic) -> R<Basic> {
    let _ = x;
    let g = gcd_i64(m, n);
    let ng = n / g;
    let ug = pow(u, &int(g))?;
    let coprime = gcd_i64(m + g, n) == 1;
    let an = mul(&[a.clone(), int(n)])?;
    if ng % 2 != 0 && is_pos(&div(a, b)?)? {
        let (r, s) = rt_parts(&div(a, b)?, ng)?;
        let lead = mul(&[r.clone(), pow(&neg(&div(&r, &s)?)?, &int(m / g))?])?;
        return sum_k(ng, |k| {
            if coprime {
                let num = mul(&[lead.clone(), minus_one_to(-2 * k * m, n)?])?;
                let den = mul(&[an.clone(), add(&[r.clone(), mul(&[minus_one_to(2 * k * g, n)?, s.clone(), ug.clone()])?])?])?;
                Ok(div(&num, &den)?)
            } else {
                let num = mul(&[lead.clone(), minus_one_to(2 * k * (m + g), n)?])?;
                let den = mul(&[an.clone(), add(&[mul(&[minus_one_to(2 * k * g, n)?, r.clone()])?, mul(&[s.clone(), ug.clone()])?])?])?;
                Ok(div(&num, &den)?)
            }
        });
    }
    let (r, s) = rt_parts(&neg(&div(a, b)?)?, ng)?;
    if ng == 2 {
        let two_b = mul(&[int(2), b.clone()])?;
        let t1 = div(&s, &mul(&[two_b.clone(), add(&[r.clone(), mul(&[s.clone(), ug.clone()])?])?])?)?;
        let t2 = div(&s, &mul(&[two_b, sub(&r, &mul(&[s.clone(), ug.clone()])?)?])?)?;
        return Ok(sub(&t1, &t2)?);
    }
    let lead = mul(&[r.clone(), pow(&div(&r, &s)?, &int(m / g))?])?;
    sum_k(ng, |k| {
        if coprime {
            let num = mul(&[lead.clone(), minus_one_to(-2 * k * m, n)?])?;
            let den = mul(&[an.clone(), sub(&r, &mul(&[minus_one_to(2 * k * g, n)?, s.clone(), ug.clone()])?)?])?;
            Ok(div(&num, &den)?)
        } else {
            let num = mul(&[lead.clone(), minus_one_to(2 * k * (m + g), n)?])?;
            let den = mul(&[an.clone(), sub(&mul(&[minus_one_to(2 * k * g, n)?, r.clone()])?, &mul(&[s.clone(), ug.clone()])?)?])?;
            Ok(div(&num, &den)?)
        }
    })
}

fn gcd_i64(a: i64, b: i64) -> i64 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

// ── ExpandIntegrand ────────────────────────────────────────────────────────

fn ei2(u: &Basic, x: &Basic) -> R<Basic> {
    expand_integrand(&[u.clone(), x.clone()])
}

fn ei3(u: &Basic, v: &Basic, x: &Basic) -> R<Basic> {
    expand_integrand(&[u.clone(), v.clone(), x.clone()])
}

/// Rubi's `ExpandIntegrand[u, x]`: `u` expanded into a sum of terms the
/// rules integrate (binomials, partial fractions, roots of binomials and
/// trinomials, ...); `ExpandIntegrand[u, v, x]`: `u` distributed over the
/// expansion of `v`. All of Rubi's clauses, in Rubi's order (the first
/// clause that applies wins).
pub fn expand_integrand(a: &[Basic]) -> R<Basic> {
    struct Depth;
    impl Drop for Depth {
        fn drop(&mut self) {
            EXPAND_DEPTH.with(|d| d.set(d.get() - 1));
        }
    }
    let depth = EXPAND_DEPTH.with(|d| {
        let v = d.get() + 1;
        d.set(v);
        v
    });
    let _depth = Depth;
    sympy_extras_core::timeout::check()?;
    match a.len() {
        3 if depth > EXPAND_MAX_DEPTH => Ok(mul(&[a[0].clone(), a[1].clone()])?),
        2 if depth > EXPAND_MAX_DEPTH => Ok(a[0].clone()),
        3 => expand_integrand3(&a[0], &a[1], &a[2]),
        2 => expand_integrand2(&a[0], &a[1]),
        n => Err(RubiError::Type(format!("ExpandIntegrand with {n} arguments"))),
    }
}

/// `ExpandIntegrand[u, v, x]`.
fn expand_integrand3(u: &Basic, v: &Basic, x: &Basic) -> R<Basic> {
    use crate::rule::pat::{call, dot, lit};
    let xl = || lit(x.clone());
    // ExpandIntegrand[(a. + b.*Log[c.*x^n.])^p., x^m.*(d + e.*x^r.)^q., x]
    if let Ok(subject) = crate::expr::to_expr(&list(vec![u.clone(), v.clone()])) {
        let log = call("Log", vec![times_(vec![o1("c"), pw_(xl(), o1("n"))])]);
        let pat = call(
            "List",
            vec![
                pw_(plus_(vec![o0("a"), times_(vec![o1("b"), log])]), o1("p")),
                times_(vec![pw_(xl(), o1("m")), pw_(plus_(vec![dot("d"), times_(vec![o1("e"), pw_(xl(), o1("r"))])]), o1("q"))]),
            ],
        );
        if let Some(b) = clause_match(&subject, x, pat, |b| {
            Ok(b.free(&["a", "b", "c", "d", "e", "n"])? && b.igt("p", 0)? && b.igt("r", 0)? && b.ilt("m", 0)? && b.ilt("q", 0)? && b.eq("r", 1)?)
        }) {
            let b = Bound { b: &b, x };
            let log = sympy_extras_core::functions::apply_function(Function::Log, &[mul(&[b.g("c")?, pw(x.clone(), b.g("n")?)?])?])?;
            let lu = pw(add(&[b.g("a")?, mul(&[b.g("b")?, log])?])?, b.g("p")?)?;
            let w = mul(&[pw(x.clone(), b.g("m")?)?, pw(add(&[b.g("d")?, mul(&[b.g("e")?, pw(x.clone(), b.g("r")?)?])?])?, b.g("q")?)?])?;
            return distribute_over_terms(&lu, &collect_recip_terms(&ei2(&w, x)?, x)?, x);
        }
    }
    distribute_over_terms(u, &ei2(v, x)?, x)
}

/// The reciprocal pairs of `F[u]*G[u] === 1` (Mathematica's automatic
/// simplification of products of trig and hyperbolic functions).
fn reciprocal_heads(f: &Basic, g: &Basic) -> bool {
    const PAIRS: &[(&str, &str)] = &[("Sin", "Csc"), ("Cos", "Sec"), ("Tan", "Cot"), ("Sinh", "Csch"), ("Cosh", "Sech"), ("Tanh", "Coth")];
    let name = |h: &Basic| match h.head() {
        Head::Symbol(s) => Some(s.name.to_string()),
        _ => None,
    };
    let (Some(f), Some(g)) = (name(f), name(g)) else { return false };
    PAIRS.iter().any(|(p, q)| (f == *p && g == *q) || (f == *q && g == *p))
}

/// `ExpandIntegrand[u, x]`, Rubi's 43 clauses.
fn expand_integrand2(u: &Basic, x: &Basic) -> R<Basic> {
    use crate::rule::pat::{call, dot, lit, wild_head};
    let pint = crate::rule::pat::int;
    // u^p. /; SumQ[u] && IGtQ[p, 0]
    if u.is_add() {
        return expand_cleanup(u, x);
    }
    if u.is_pow() && u.args()[0].is_add() && small_int(&u.args()[1]).is_some_and(|p| p > 0) {
        return expand_cleanup(&expand_in(u, x)?, x);
    }
    let Ok(subject) = crate::expr::to_expr(u) else { return expand_integrand_last(u, x) };
    let s = &subject;
    let xl = || lit(x.clone());
    let g = |b: &Bound, n: &str| b.g(n);
    let ux = |e: Basic| ei2(&e, x);
    // (a + b.*x)^m. with a plain (`a_`) or optional (`a_.`) constant term
    let lin = |a: omnimatch::Expr, b: &str| plus_(vec![a, times_(vec![o1(b), xl()])]);
    let recip = |e: omnimatch::Expr| pw_(e, pint(-1));
    macro_rules! clause {
        ($pat:expr, |$b:ident| $cond:expr, $rhs:expr) => {
            if let Some(binds) = clause_match(s, x, $pat, |$b: &Bound| $cond) {
                let $b = Bound { b: &binds, x };
                return $rhs;
            }
        };
    }

    // (a + b.*x^n)^p. -> x^(n*p)*(b + a*x^-n)^p /; IntegerQ[p] && ILtQ[n, 0]
    clause!(pw_(plus_(vec![dot("a"), times_(vec![o1("b"), pw_(xl(), dot("n"))])]), o1("p")), |b| Ok(b.integer("p")? && b.ilt("n", 0)?), {
        let (n, p) = (g(&b, "n")?, g(&b, "p")?);
        let w = mul(&[pw(x.clone(), mul(&[n.clone(), p.clone()])?)?, pw(add(&[g(&b, "b")?, mul(&[g(&b, "a")?, pw(x.clone(), neg(&n)?)?])?])?, p)?])?;
        ux(w)
    });
    // x^m.*(a + b.*x^n)^p. -> x^(m + n*p)*(b + a*x^-n)^p
    clause!(
        times_(vec![pw_(xl(), o1("m")), pw_(plus_(vec![dot("a"), times_(vec![o1("b"), pw_(xl(), dot("n"))])]), o1("p"))]),
        |b| Ok(b.integer("p")? && b.ilt("n", 0)?),
        {
            let (m, n, p) = (g(&b, "m")?, g(&b, "n")?, g(&b, "p")?);
            let e = add(&[m, mul(&[n.clone(), p.clone()])?])?;
            ux(mul(&[pw(x.clone(), e)?, pw(add(&[g(&b, "b")?, mul(&[g(&b, "a")?, pw(x.clone(), neg(&n)?)?])?])?, p)?])?)
        }
    );
    // Px.*x^m*(b.*x^n. + c.*x^n1)^p. -> Px*x^(m + n*p)*(b + c*x)^p
    let bc_sum = || plus_(vec![times_(vec![o1("b"), pw_(xl(), o1("n"))]), times_(vec![o1("c"), pw_(xl(), dot("n1"))])]);
    let bc_cond = |b: &Bound| -> R<bool> {
        Ok(b.free(&["b", "c"])?
            && truth(&poly_q(&[g(b, "Px")?, x.clone()])?)
            && b.igt("n", 0)?
            && eq(&g(b, "n1")?, &add(&[g(b, "n")?, Basic::one()])?)?
            && b.integer("p")?)
    };
    clause!(times_(vec![o1("Px"), pw_(xl(), dot("m")), pw_(bc_sum(), o1("p"))]), |b| Ok(b.free(&["m"])? && bc_cond(&b)?), {
        let (n, p) = (g(&b, "n")?, g(&b, "p")?);
        let e = add(&[g(&b, "m")?, mul(&[n, p.clone()])?])?;
        ux(mul(&[g(&b, "Px")?, pw(x.clone(), e)?, pw(lin_of(&g(&b, "b")?, &g(&b, "c")?, x)?, p)?])?)
    });
    // Px.*(b.*x^n. + c.*x^n1)^p. -> Px*x^(n*p)*(b + c*x)^p
    clause!(times_(vec![o1("Px"), pw_(bc_sum(), o1("p"))]), |b| bc_cond(&b), {
        let (n, p) = (g(&b, "n")?, g(&b, "p")?);
        ux(mul(&[g(&b, "Px")?, pw(x.clone(), mul(&[n, p.clone()])?)?, pw(lin_of(&g(&b, "b")?, &g(&b, "c")?, x)?, p)?])?)
    });
    // (a. + b.*F^u)^p.*(c. + d.*F^v)^q. -> ExpandIntegrand[(a + b x^Numerator[k])^p (c + d x^Denominator[k])^q] /. x -> F^(v/Denominator[k])
    {
        let k_of = |b: &Bound| -> R<Basic> { simplify_small(&div(&g(b, "u")?, &g(b, "v")?)?) };
        clause!(
            times_(vec![
                pw_(plus_(vec![o0("a"), times_(vec![o1("b"), pw_(dot("F"), dot("u"))])]), o1("p")),
                pw_(plus_(vec![o0("c"), times_(vec![o1("d"), pw_(dot("F"), dot("v"))])]), o1("q")),
            ]),
            |b| Ok(b.free(&["F", "a", "b", "c", "d"])? && b.integer("p")? && b.integer("q")? && rational(&k_of(&b)?).is_some()),
            {
                let (kn, kd) = as_numer_denom(&k_of(&b)?)?;
                let w = mul(&[
                    pw(add(&[g(&b, "a")?, mul(&[g(&b, "b")?, pw(x.clone(), kn)?])?])?, g(&b, "p")?)?,
                    pw(add(&[g(&b, "c")?, mul(&[g(&b, "d")?, pw(x.clone(), kd.clone())?])?])?, g(&b, "q")?)?,
                ])?;
                let to = pw(g(&b, "F")?, div(&g(&b, "v")?, &kd)?)?;
                replace_all(&ux(w)?, vec![(x.clone(), to)])
            }
        );
    }
    // the exponential F^(e.*(c. + d.*x)^n.)
    let fexp = |e: &str| pw_(dot("F"), times_(vec![o1(e), pw_(lin(o0("c"), "d"), o1("n"))]));
    let fexp_of = |b: &Bound, e: &str| -> R<Basic> { pw(g(b, "F")?, mul(&[g(b, e)?, pw(lin_of(&g(b, "c")?, &g(b, "d")?, x)?, g(b, "n")?)?])?) };
    // (a. + b.*x)^m.*F^(e.*(c. + d.*x)^n.)/(g. + h.*x)
    clause!(
        times_(vec![pw_(lin(o0("a"), "b"), o1("m")), fexp("e"), recip(lin(o0("g"), "h"))]),
        |b| Ok(b.free(&["F", "a", "b", "c", "d", "e", "g", "h"])? && b.igt("m", 0)? && eq(&sub(&mul(&[g(&b, "b")?, g(&b, "c")?])?, &mul(&[g(&b, "a")?, g(&b, "d")?])?)?, &Basic::zero())?),
        {
            let (aa, bb, gg, hh) = (g(&b, "a")?, g(&b, "b")?, g(&b, "g")?, g(&b, "h")?);
            let m = b.int_of("m")?.expect("an integer");
            let tmp = sub(&mul(&[aa.clone(), hh.clone()])?, &mul(&[bb.clone(), gg.clone()])?)?;
            let f = fexp_of(&b, "e")?;
            let first = mul(&[simplify_term(&div(&pw(tmp.clone(), int(m))?, &pw(hh.clone(), int(m))?)?, x)?, f.clone(), pw(lin_of(&gg, &hh, x)?, int(-1))?])?;
            let rest = sum_k(m, |k| {
                let c = simplify_term(&div(&mul(&[bb.clone(), pw(tmp.clone(), int(k - 1))?])?, &pw(hh.clone(), int(k))?)?, x)?;
                Ok(mul(&[c, f.clone(), pw(lin_of(&aa, &bb, x)?, int(m - k))?])?)
            })?;
            Ok(add(&[first, rest])?)
        }
    );
    // x^m.*(e + f.*x)^p.*F^(b.*(c. + d.*x)^n.) and F^(a. + b.*(c. + d.*x)^n.)
    for with_a in [false, true] {
        let ex = if with_a {
            pw_(dot("F"), plus_(vec![o0("a"), times_(vec![o1("b"), pw_(lin(o0("c"), "d"), o1("n"))])]))
        } else {
            fexp("b")
        };
        let mut vars = vec!["F", "b", "c", "d", "e", "f", "m", "n", "p"];
        if with_a {
            vars.push("a");
        }
        clause!(times_(vec![pw_(xl(), o1("m")), pw_(lin(dot("e"), "f"), o1("p")), ex]), |b| b.free(&vars), {
            let ff = pw(g(&b, "F")?, add(&[if with_a { g(&b, "a")? } else { Basic::zero() }, mul(&[g(&b, "b")?, pw(lin_of(&g(&b, "c")?, &g(&b, "d")?, x)?, g(&b, "n")?)?])?])?)?;
            let (e, f) = (g(&b, "e")?, g(&b, "f")?);
            let ep = pw(lin_of(&e, &f, x)?, g(&b, "p")?)?;
            let xm = pw(x.clone(), g(&b, "m")?)?;
            let (m, p) = (b.int_of("m")?, b.int_of("p")?);
            let de_cf = sub(&mul(&[g(&b, "d")?, e.clone()])?, &mul(&[g(&b, "c")?, f.clone()])?)?;
            if m.is_some_and(|m| m > 0) && p.is_some_and(|p| p > 0) && m <= p && (b.eq("n", 1)? || eq(&de_cf, &Basic::zero())?) {
                return expand_linear_product(&[mul(&[ep, ff])?, xm, e, f, x.clone()]);
            }
            if p.is_some_and(|p| p > 0) {
                return distribute_plus(&mul(&[xm, ff, expand_in(&ep, x)?])?);
            }
            ei3(&ff, &mul(&[xm, ep])?, x)
        });
    }
    // u.*(a + b.*F^v)^m.*(c + d.*F^v)^n -> u*(ExpandIntegrand[(a + b x)^m (c + d x)^n] /. x -> F^v) /; SumQ
    {
        let w_cell: std::cell::RefCell<Option<Basic>> = std::cell::RefCell::new(None);
        clause!(
            times_(vec![
                o1("u"),
                pw_(plus_(vec![dot("a"), times_(vec![o1("b"), pw_(dot("F"), dot("v"))])]), o1("m")),
                pw_(plus_(vec![dot("c"), times_(vec![o1("d"), pw_(dot("F"), dot("v"))])]), dot("n")),
            ]),
            |b| {
                if !(b.free(&["F", "a", "b", "c", "d"])? && b.integer("m")? && b.ilt("n", 0)?) {
                    return Ok(false);
                }
                let w = mul(&[pw(lin_of(&g(&b, "a")?, &g(&b, "b")?, x)?, g(&b, "m")?)?, pw(lin_of(&g(&b, "c")?, &g(&b, "d")?, x)?, g(&b, "n")?)?])?;
                let w = replace_all(&ux(w)?, vec![(x.clone(), pw(g(&b, "F")?, g(&b, "v")?)?)])?;
                let ok = w.is_add();
                *w_cell.borrow_mut() = Some(w);
                Ok(ok)
            },
            {
                let w = w_cell.borrow_mut().take().expect("the expansion");
                times_each(&w, &g(&b, "u")?)
            }
        );
    }
    // u*(a. + b.*x)^m.*F^(e.*(c. + d.*x)^n.) -> Distribute[F^(...)*ExpandIntegrand[u (a + b x)^m]] /; SumQ
    {
        let v_cell: std::cell::RefCell<Option<Basic>> = std::cell::RefCell::new(None);
        clause!(
            times_(vec![dot("u"), pw_(lin(o0("a"), "b"), o1("m")), fexp("e")]),
            |b| {
                if !(b.free(&["F", "a", "b", "c", "d", "e", "m", "n"])? && b.poly("u")?) {
                    return Ok(false);
                }
                let v = ux(mul(&[g(&b, "u")?, pw(lin_of(&g(&b, "a")?, &g(&b, "b")?, x)?, g(&b, "m")?)?])?)?;
                let ok = v.is_add();
                *v_cell.borrow_mut() = Some(v);
                Ok(ok)
            },
            {
                let v = v_cell.borrow_mut().take().expect("the expansion");
                distribute_plus(&mul(&[fexp_of(&b, "e")?, v])?)
            }
        );
    }
    // u*(a. + b.*x)^m.*Log[c.*(d. + e.*x^n.)^p.] -> ExpandIntegrand[Log[...], u (a + b x)^m]
    clause!(
        times_(vec![
            dot("u"),
            pw_(lin(o0("a"), "b"), o1("m")),
            call("Log", vec![times_(vec![o1("c"), pw_(plus_(vec![o0("d"), times_(vec![o1("e"), pw_(xl(), o1("n"))])]), o1("p"))])]),
        ]),
        |b| Ok(b.free(&["a", "b", "c", "d", "e", "m", "n", "p"])? && b.poly("u")?),
        {
            let inner = mul(&[g(&b, "c")?, pw(add(&[g(&b, "d")?, mul(&[g(&b, "e")?, pw(x.clone(), g(&b, "n")?)?])?])?, g(&b, "p")?)?])?;
            let log = sympy_extras_core::functions::apply_function(Function::Log, &[inner])?;
            ei3(&log, &mul(&[g(&b, "u")?, pw(lin_of(&g(&b, "a")?, &g(&b, "b")?, x)?, g(&b, "m")?)?])?, x)
        }
    );
    // u*F^(e.*(c. + d.*x)^n.)
    clause!(times_(vec![dot("u"), fexp("e")]), |b| Ok(b.free(&["F", "c", "d", "e", "n"])? && b.poly("u")?), {
        let f = fexp_of(&b, "e")?;
        if b.eq("n", 1)? {
            ei3(&f, &g(&b, "u")?, x)
        } else {
            expand_linear_product(&[f, g(&b, "u")?, g(&b, "c")?, g(&b, "d")?, x.clone()])
        }
    });
    // F[u]^m.*(a + b.*G[u])^n. -> ExpandIntegrand[(a + b x)^n/x^m] /. x -> G[u] /; F[u]*G[u] === 1
    clause!(
        times_(vec![pw_(wild_head("F", vec![dot("u")]), o1("m")), pw_(plus_(vec![dot("a"), times_(vec![o1("b"), wild_head("G", vec![dot("u")])])]), o1("n"))]),
        |b| Ok(b.free(&["a", "b"])? && b.integer("m")? && b.integer("n")? && reciprocal_heads(&g(&b, "F")?, &g(&b, "G")?)),
        {
            let w = mul(&[pw(lin_of(&g(&b, "a")?, &g(&b, "b")?, x)?, g(&b, "n")?)?, pw(x.clone(), neg(&g(&b, "m")?)?)?])?;
            let gu = apply_head(&g(&b, "G")?, vec![g(&b, "u")?])?;
            replace_all(&ux(w)?, vec![(x.clone(), gu)])
        }
    );
    // u*(a. + b.*Log[c.*(d.*(e. + f.*x)^p.)^q.])^n
    clause!(
        times_(vec![
            dot("u"),
            pw_(
                plus_(vec![
                    o0("a"),
                    times_(vec![o1("b"), call("Log", vec![times_(vec![o1("c"), pw_(times_(vec![o1("d"), pw_(lin(o0("e"), "f"), o1("p"))]), o1("q"))])])]),
                ]),
                dot("n")
            ),
        ]),
        |b| Ok(b.free(&["a", "b", "c", "d", "e", "f", "n", "p", "q"])? && b.poly("u")?),
        {
            let (e, f) = (g(&b, "e")?, g(&b, "f")?);
            let inner = mul(&[g(&b, "c")?, pw(mul(&[g(&b, "d")?, pw(lin_of(&e, &f, x)?, g(&b, "p")?)?])?, g(&b, "q")?)?])?;
            let log = sympy_extras_core::functions::apply_function(Function::Log, &[inner])?;
            let v = pw(add(&[g(&b, "a")?, mul(&[g(&b, "b")?, log])?])?, g(&b, "n")?)?;
            expand_linear_product(&[v, g(&b, "u")?, e, f, x.clone()])
        }
    );
    // u*(a. + b.*F[c. + d.*x])^n with F an inverse sine or cosine
    clause!(
        times_(vec![dot("u"), pw_(plus_(vec![o0("a"), times_(vec![o1("b"), wild_head("F", vec![lin(o0("c"), "d")])])]), dot("n"))]),
        |b| {
            let inverse = matches!(g(&b, "F")?.head(), Head::Symbol(s) if ["ArcSin", "ArcCos", "ArcSinh", "ArcCosh"].contains(&s.name.as_ref()));
            Ok(inverse && b.free(&["a", "b", "c", "d", "n"])? && b.poly("u")?)
        },
        {
            let (c, d) = (g(&b, "c")?, g(&b, "d")?);
            let fv = apply_head(&g(&b, "F")?, vec![lin_of(&c, &d, x)?])?;
            let v = pw(add(&[g(&b, "a")?, mul(&[g(&b, "b")?, fv])?])?, g(&b, "n")?)?;
            expand_linear_product(&[v, g(&b, "u")?, c, d, x.clone()])
        }
    );
    // u./(a.*x^n + b.*Sqrt[c + d.*x^j]) -> u*(a x^n - b Sqrt[c + d x^(2n)])/(-b^2 c + (a^2 - b^2 d) x^(2n))
    clause!(
        times_(vec![
            o1("u"),
            recip(plus_(vec![
                times_(vec![o1("a"), pw_(xl(), dot("n"))]),
                times_(vec![o1("b"), pw_(plus_(vec![dot("c"), times_(vec![o1("d"), pw_(xl(), dot("j"))])]), lit(half()))]),
            ])),
        ]),
        |b| Ok(b.free(&["a", "b", "c", "d", "n"])? && eq(&g(&b, "j")?, &mul(&[int(2), g(&b, "n")?])?)?),
        {
            let (aa, bb, c, d, n) = (g(&b, "a")?, g(&b, "b")?, g(&b, "c")?, g(&b, "d")?, g(&b, "n")?);
            let x2n = pw(x.clone(), mul(&[int(2), n.clone()])?)?;
            let root = pw(add(&[c.clone(), mul(&[d.clone(), x2n.clone()])?])?, half())?;
            let num = sub(&mul(&[aa.clone(), pw(x.clone(), n)?])?, &mul(&[bb.clone(), root])?)?;
            let b2 = pw(bb, int(2))?;
            let den = add(&[neg(&mul(&[b2.clone(), c])?)?, mul(&[sub(&pw(aa, int(2))?, &mul(&[b2, d])?)?, x2n])?])?;
            ux(div(&mul(&[g(&b, "u")?, num])?, &den)?)
        }
    );
    // (a + b.*x)^m/(c + d.*x) with m a positive integer
    clause!(
        times_(vec![pw_(lin(dot("a"), "b"), dot("m")), recip(lin(dot("c"), "d"))]),
        |b| Ok(b.free(&["a", "b", "c", "d"])? && b.igt("m", 0)?),
        {
            let (aa, bb, c, d) = (g(&b, "a")?, g(&b, "b")?, g(&b, "c")?, g(&b, "d")?);
            if [&aa, &bb, &c, &d].iter().all(|e| rational(e).is_some()) {
                return expand_expression(&[u.clone(), x.clone()]);
            }
            let m = b.int_of("m")?.expect("an integer");
            let tmp = sub(&mul(&[aa.clone(), d.clone()])?, &mul(&[bb.clone(), c.clone()])?)?;
            let first = div(&simplify_term(&div(&pw(tmp.clone(), int(m))?, &pw(d.clone(), int(m))?)?, x)?, &lin_of(&c, &d, x)?)?;
            let rest = sum_k(m, |k| {
                let co = simplify_term(&div(&mul(&[bb.clone(), pw(tmp.clone(), int(k - 1))?])?, &pw(d.clone(), int(k))?)?, x)?;
                Ok(mul(&[co, pw(lin_of(&aa, &bb, x)?, int(m - k))?])?)
            })?;
            Ok(add(&[first, rest])?)
        }
    );
    // (a + b.*x)^m.*(A + B.*x)/(c + d.*x) with m a positive integer
    clause!(
        times_(vec![pw_(lin(dot("a"), "b"), o1("m")), lin(dot("A"), "B"), recip(lin(dot("c"), "d"))]),
        |b| Ok(b.free(&["a", "b", "c", "d", "A", "B"])? && b.igt("m", 0)?),
        {
            let (aa, bb, c, d, a2, b2) = (g(&b, "a")?, g(&b, "b")?, g(&b, "c")?, g(&b, "d")?, g(&b, "A")?, g(&b, "B")?);
            if [&aa, &bb, &c, &d, &a2, &b2].iter().all(|e| rational(e).is_some()) {
                return expand_expression(&[u.clone(), x.clone()]);
            }
            let m = g(&b, "m")?;
            let tmp1 = div(&sub(&mul(&[a2, d.clone()])?, &mul(&[b2.clone(), c.clone()])?)?, &d)?;
            let tmp2 = ux(div(&pw(lin_of(&aa, &bb, x)?, m.clone())?, &lin_of(&c, &d, x)?)?)?;
            let tmp2 = if tmp2.is_add() {
                let ts: Vec<Basic> = tmp2.args().iter().map(|t| simplify_term(&mul(&[tmp1.clone(), t.clone()])?, x)).collect::<R<_>>()?;
                add(&ts)?
            } else {
                simplify_term(&mul(&[tmp1, tmp2])?, x)?
            };
            Ok(add(&[mul(&[simplify_term(&div(&b2, &d)?, x)?, pw(lin_of(&aa, &bb, x)?, m)?])?, tmp2])?)
        }
    );
    // u*(a + b.*x)^m.*(c + d.*x)^n. -> ExpandIntegrand[(c + d x)^n, u (a + b x)^m] /; m not an integer, n - m a positive integer
    clause!(
        times_(vec![dot("u"), pw_(lin(dot("a"), "b"), o1("m")), pw_(lin(dot("c"), "d"), o1("n"))]),
        |b| Ok(b.free(&["a", "b", "c", "d", "m", "n"])? && b.poly("u")? && !b.integer("m")? && small_int(&sub(&g(&b, "n")?, &g(&b, "m")?)?).is_some_and(|k| k > 0)),
        {
            let w = mul(&[g(&b, "u")?, pw(lin_of(&g(&b, "a")?, &g(&b, "b")?, x)?, g(&b, "m")?)?])?;
            ei3(&pw(lin_of(&g(&b, "c")?, &g(&b, "d")?, x)?, g(&b, "n")?)?, &w, x)
        }
    );
    // u*(a + b.*x)^m. with u a polynomial: in powers of a + b x, or expanded
    clause!(
        times_(vec![dot("u"), pw_(lin(dot("a"), "b"), o1("m"))]),
        |b| {
            if !(b.free(&["a", "b", "m"])? && b.poly("u")?) {
                return Ok(false);
            }
            if !b.igt("m", 0)? {
                return Ok(true);
            }
            // Not[MatchQ[u, w_.*(c_ + d_.*x)^p_ /; FreeQ[{c, d}, x] && IntegerQ[p] && p > m]]
            let m = g(&b, "m")?;
            let higher = match_q(&g(&b, "u")?, || times_(vec![o1("w"), pw_(lin(dot("c"), "d"), dot("p"))]), |bb| {
                let bb = Bound { b: bb, x };
                Ok(bb.free(&["c", "d"])? && bb.integer("p")? && truth(&gt_q(&[bb.g("p")?, m.clone()])?))
            })?;
            Ok(!truth(&higher))
        },
        {
            let (aa, bb, m, uu) = (g(&b, "a")?, g(&b, "b")?, g(&b, "m")?, g(&b, "u")?);
            let am = pw(lin_of(&aa, &bb, x)?, m.clone())?;
            let sum1 = expand_linear_product(&[am.clone(), uu.clone(), aa, bb, x.clone()])?;
            let mi = small_int(&m);
            if mi.is_none() || (mi.is_some_and(|m| m > 2) && truth(&linear_q(&[uu.clone(), x.clone()])?)) {
                return Ok(sum1);
            }
            let m = mi.expect("an integer");
            let sum2 = expand_expression(&[mul(&[uu.clone(), am])?, x.clone()])?;
            if !sum2.is_add() {
                return Ok(sum1);
            }
            let (l1, l2) = (leaf_count_of(&sum1), leaf_count_of(&sum2));
            if m > 0 {
                let deg = small_int(&exponent(&[uu, x.clone()])?).unwrap_or(0);
                let shorter = (sum2.args().len() as i64) <= deg + 2 || 3 * l2 <= 2 * l1;
                return Ok(if shorter { sum2 } else { sum1 });
            }
            Ok(if l2 <= l1 + 2 { sum2 } else { sum1 })
        }
    );
    // u*v^n*(a + b.*x)^m with n a negative integer and m a fraction < -1
    let uvm = || times_(vec![dot("u"), pw_(dot("v"), dot("n")), pw_(lin(dot("a"), "b"), dot("m"))]);
    let deg = |e: &Basic| -> R<i64> { Ok(small_int(&exponent(&[e.clone(), x.clone()])?).unwrap_or(0)) };
    clause!(
        uvm(),
        |b| {
            if !(b.free(&["a", "b", "m"])? && b.ilt("n", 0)? && !b.integer("m")? && b.poly("u")? && b.poly("v")?) {
                return Ok(false);
            }
            let m = g(&b, "m")?;
            if !(rational(&m).is_some() && truth(&lt_q(&[m.clone(), int(-1)])?)) {
                return Ok(false);
            }
            let ip = small_int(&int_part(&[m])?).unwrap_or(0);
            let n = b.int_of("n")?.expect("an integer");
            Ok(deg(&g(&b, "u")?)? >= -(n + ip) * deg(&g(&b, "v")?)?)
        },
        {
            let (aa, bb, m, n, v) = (g(&b, "a")?, g(&b, "b")?, g(&b, "m")?, g(&b, "n")?, g(&b, "v")?);
            let lin_ab = lin_of(&aa, &bb, x)?;
            let divisor = mul(&[pw(v.clone(), neg(&n)?)?, pw(lin_ab.clone(), neg(&int_part(&[m.clone()])?)?)?])?;
            let (q, r) = poly_div(&g(&b, "u")?, &divisor, x)?;
            let t1 = ux(mul(&[q, pw(lin_ab.clone(), frac_part(&[m.clone()])?)?])?)?;
            let t2 = ux(mul(&[r, pw(v, n)?, pw(lin_ab, m)?])?)?;
            Ok(add(&[t1, t2])?)
        }
    );
    clause!(
        uvm(),
        |b| {
            if !(b.free(&["a", "b", "m"])? && b.ilt("n", 0)? && !b.integer("m")? && b.poly("u")? && b.poly("v")?) {
                return Ok(false);
            }
            let n = b.int_of("n")?.expect("an integer");
            Ok(deg(&g(&b, "u")?)? >= -n * deg(&g(&b, "v")?)?)
        },
        {
            let (m, n, v) = (g(&b, "m")?, g(&b, "n")?, g(&b, "v")?);
            let lin_ab = lin_of(&g(&b, "a")?, &g(&b, "b")?, x)?;
            let (q, r) = poly_div(&g(&b, "u")?, &pw(v.clone(), neg(&n)?)?, x)?;
            let t1 = ux(mul(&[q, pw(lin_ab.clone(), m.clone())?])?)?;
            let t2 = ux(mul(&[r, pw(v, n)?, pw(lin_ab, m)?])?)?;
            Ok(add(&[t1, t2])?)
        }
    );
    // 1/(a + b.*u^n) with n/2 a positive integer: two terms over r -+ s u^(n/2)
    let binom = |a: omnimatch::Expr, n: &str| plus_(vec![a, times_(vec![o1("b"), pw_(dot("u"), dot(n))])]);
    clause!(recip(binom(dot("a"), "n")), |b| Ok(b.free(&["a", "b"])? && small_int(&div(&g(&b, "n")?, &int(2))?).is_some_and(|k| k > 0)), {
        let (aa, bb, uu) = (g(&b, "a")?, g(&b, "b")?, g(&b, "u")?);
        let (r, s) = rt_parts(&neg(&div(&aa, &bb)?)?, 2)?;
        let un = pw(uu, div(&g(&b, "n")?, &int(2))?)?;
        let su = mul(&[s, un])?;
        let two_a = mul(&[int(2), aa])?;
        let t1 = div(&r, &mul(&[two_a.clone(), sub(&r, &su)?])?)?;
        let t2 = div(&r, &mul(&[two_a, add(&[r.clone(), su])?])?)?;
        Ok(add(&[t1, t2])?)
    });
    // (c + d.*u^n)/(a + b.*u^n2) with n2 = 2 n
    clause!(
        times_(vec![plus_(vec![dot("c"), times_(vec![o1("d"), pw_(dot("u"), dot("n"))])]), recip(binom(dot("a"), "n2"))]),
        |b| Ok(b.free(&["a", "b", "c", "d"])? && b.igt("n", 0)? && eq(&g(&b, "n2")?, &mul(&[int(2), g(&b, "n")?])?)?),
        {
            let (aa, bb, c, d) = (g(&b, "a")?, g(&b, "b")?, g(&b, "c")?, g(&b, "d")?);
            let (r, s) = rt_parts(&neg(&div(&aa, &bb)?)?, 2)?;
            let su = mul(&[s.clone(), pw(g(&b, "u")?, g(&b, "n")?)?])?;
            let two_br = mul(&[int(2), bb, r.clone()])?;
            let dr = mul(&[d, r.clone()])?;
            let cs = mul(&[c, s.clone()])?;
            let t1 = neg(&div(&mul(&[s.clone(), add(&[dr.clone(), cs.clone()])?])?, &mul(&[two_br.clone(), sub(&r, &su)?])?)?)?;
            let t2 = div(&mul(&[s, sub(&dr, &cs)?])?, &mul(&[two_br, add(&[r, su])?])?)?;
            Ok(add(&[t1, t2])?)
        }
    );
    // (a + b.*u)^m*(c. + d.*u) with m a negative integer
    clause!(
        times_(vec![pw_(plus_(vec![dot("a"), times_(vec![o1("b"), dot("u")])]), dot("m")), plus_(vec![o0("c"), times_(vec![o1("d"), dot("u")])])]),
        |b| Ok(b.free(&["a", "b", "c", "d"])? && b.ilt("m", 0)?),
        {
            let (aa, bb, c, d, m) = (g(&b, "a")?, g(&b, "b")?, g(&b, "c")?, g(&b, "d")?, g(&b, "m")?);
            let base = add(&[aa.clone(), mul(&[bb.clone(), g(&b, "u")?])?])?;
            let t1 = mul(&[div(&d, &bb)?, pw(base.clone(), add(&[m.clone(), Basic::one()])?)?])?;
            let t2 = mul(&[div(&sub(&mul(&[bb.clone(), c])?, &mul(&[aa, d])?)?, &bb)?, pw(base, m)?])?;
            Ok(add(&[t1, t2])?)
        }
    );
    // 1/(a + b.*u^n) with n > 1: n terms over r - (-1)^(2k/n) s u
    let roots_sum = |b: &Bound, num: &dyn Fn(i64, &Basic, &Basic, i64) -> R<Basic>| -> R<Basic> {
        let (aa, bb, uu) = (g(b, "a")?, g(b, "b")?, g(b, "u")?);
        let n = b.int_of("n")?.expect("an integer");
        let (r, s) = rt_parts(&neg(&div(&aa, &bb)?)?, n)?;
        let an = mul(&[aa, int(n)])?;
        sum_k(n, |k| {
            let den = mul(&[an.clone(), sub(&r, &mul(&[minus_one_to(2 * k, n)?, s.clone(), uu.clone()])?)?])?;
            Ok(div(&num(k, &r, &s, n)?, &den)?)
        })
    };
    clause!(recip(binom(dot("a"), "n")), |b| Ok(b.free(&["a", "b"])? && b.igt("n", 1)?), roots_sum(&b, &|_, r, _, _| Ok(r.clone())));
    // (c + d.*u^m.)/(a + b.*u^n), (c. + d.*u^m. + e.*u^p)/(...), (c. + d.*u^m. + e.*u^p + f.*u^q)/(...)
    {
        let mono = |c: &str, m: omnimatch::Expr| times_(vec![o1(c), pw_(dot("u"), m)]);
        // the term c_k*(r/s)^m*(-1)^(-2 k m/n) of the numerator
        let term = |b: &Bound, coef: &str, m: &str, k: i64, r: &Basic, s: &Basic, n: i64| -> R<Basic> {
            let mi = b.int_of(m)?.expect("an integer");
            Ok(mul(&[r.clone(), g(b, coef)?, pw(div(r, s)?, int(mi))?, minus_one_to(-2 * k * mi, n)?])?)
        };
        let ints = |b: &Bound, names: &[&str]| -> R<Option<Vec<i64>>> {
            let mut out = Vec::new();
            for n in names {
                match b.int_of(n)? {
                    Some(v) => out.push(v),
                    None => return Ok(None),
                }
            }
            Ok(Some(out))
        };
        clause!(
            times_(vec![plus_(vec![dot("c"), mono("d", o1("m"))]), recip(binom(dot("a"), "n"))]),
            |b| Ok(b.free(&["a", "b", "c", "d"])? && ints(&b, &["m", "n"])?.is_some_and(|v| 0 < v[0] && v[0] < v[1])),
            roots_sum(&b, &|k, r, s, n| Ok(add(&[mul(&[r.clone(), g(&b, "c")?])?, term(&b, "d", "m", k, r, s, n)?])?))
        );
        clause!(
            times_(vec![plus_(vec![o0("c"), mono("d", o1("m")), mono("e", dot("p"))]), recip(binom(dot("a"), "n"))]),
            |b| Ok(b.free(&["a", "b", "c", "d", "e"])? && ints(&b, &["m", "p", "n"])?.is_some_and(|v| 0 < v[0] && v[0] < v[1] && v[1] < v[2])),
            roots_sum(&b, &|k, r, s, n| Ok(add(&[mul(&[r.clone(), g(&b, "c")?])?, term(&b, "d", "m", k, r, s, n)?, term(&b, "e", "p", k, r, s, n)?])?))
        );
        clause!(
            times_(vec![plus_(vec![o0("c"), mono("d", o1("m")), mono("e", dot("p")), mono("f", dot("q"))]), recip(binom(dot("a"), "n"))]),
            |b| Ok(b.free(&["a", "b", "c", "d", "e", "f"])? && ints(&b, &["m", "p", "q", "n"])?.is_some_and(|v| 0 < v[0] && v[0] < v[1] && v[1] < v[2] && v[2] < v[3])),
            roots_sum(&b, &|k, r, s, n| {
                Ok(add(&[mul(&[r.clone(), g(&b, "c")?])?, term(&b, "d", "m", k, r, s, n)?, term(&b, "e", "p", k, r, s, n)?, term(&b, "f", "q", k, r, s, n)?])?)
            })
        );
    }
    // (a + c.*u^n)^p with n even, p a negative integer: a + c z^2 == (-q + c z)(q + c z)/c
    clause!(
        pw_(plus_(vec![dot("a"), times_(vec![o1("c"), pw_(dot("u"), dot("n"))])]), dot("p")),
        |b| Ok(b.free(&["a", "c"])? && b.int_of("n")?.is_some_and(|n| n % 2 == 0) && b.ilt("p", 0)?),
        {
            let (aa, c, p, n) = (g(&b, "a")?, g(&b, "c")?, g(&b, "p")?, g(&b, "n")?);
            let q = fresh_symbol("q");
            let cx = mul(&[c.clone(), x.clone()])?;
            let w = mul(&[pw(sub(&cx, &q)?, p.clone())?, pw(add(&[q.clone(), cx])?, p.clone())?])?;
            let e = ei3(&pw(c.clone(), neg(&p)?)?, &w, x)?;
            let root = rt_simplest(&neg(&mul(&[aa, c])?)?, 2)?;
            replace_all(&e, vec![(q, root), (x.clone(), pw(g(&b, "u")?, div(&n, &int(2))?)?)])
        }
    );
    // u^m.*(a. + c.*u^n)^p with 0 < m < n, m != n/2
    clause!(
        times_(vec![pw_(dot("u"), o1("m")), pw_(plus_(vec![o0("a"), times_(vec![o1("c"), pw_(dot("u"), dot("n"))])]), dot("p"))]),
        |b| {
            let (m, n) = (b.int_of("m")?, b.int_of("n")?);
            Ok(b.free(&["a", "c"])?
                && b.ilt("p", 0)?
                && matches!((m, n), (Some(m), Some(n)) if n % 2 == 0 && 0 < m && m < n && 2 * m != n))
        },
        {
            let (aa, c, p, n) = (g(&b, "a")?, g(&b, "c")?, g(&b, "p")?, g(&b, "n")?);
            let q = fresh_symbol("q");
            let cxn = mul(&[c.clone(), pw(x.clone(), div(&n, &int(2))?)?])?;
            let w = mul(&[pw(x.clone(), g(&b, "m")?)?, pw(sub(&cxn, &q)?, p.clone())?, pw(add(&[q.clone(), cxn])?, p.clone())?])?;
            let e = ei3(&pw(c.clone(), neg(&p)?)?, &w, x)?;
            let root = rt_simplest(&neg(&mul(&[aa, c])?)?, 2)?;
            replace_all(&e, vec![(q, root), (x.clone(), g(&b, "u")?)])
        }
    );
    // (a + b.*x^n)^p with n > 1, p < -1: a + b z^n == -b Product[(-a/b)^(1/n) - (-1)^(2k/n) z]
    clause!(
        pw_(plus_(vec![dot("a"), times_(vec![o1("b"), pw_(xl(), dot("n"))])]), dot("p")),
        |b| Ok(b.free(&["a", "b"])? && b.igt("n", 1)? && b.ilt("p", -1)?),
        {
            let (aa, bb, p) = (g(&b, "a")?, g(&b, "b")?, g(&b, "p")?);
            let n = b.int_of("n")?.expect("an integer");
            if n > 1000 {
                return Err(RubiError::Type("Product of too many factors".into()));
            }
            let q = rt_simplest(&neg(&div(&aa, &bb)?)?, n)?;
            let fs: Vec<Basic> = (1..=n).map(|ii| Ok(pw(sub(&q, &mul(&[minus_one_to(2 * ii, n)?, x.clone()])?)?, p.clone())?)).collect::<R<_>>()?;
            ei3(&pw(neg(&bb)?, p)?, &mul(&fs)?, x)
        }
    );
    // (a. + b.*u^n. + c.*u^n2.)^p with p a negative integer: a + b z + c z^2 == (b - q + 2 c z)(b + q + 2 c z)/(4 c)
    let trinom = || {
        plus_(vec![o0("a"), times_(vec![o1("b"), pw_(dot("u"), o1("n"))]), times_(vec![o1("c"), pw_(dot("u"), o1("n2"))])])
    };
    let disc = |b: &Bound| -> R<Basic> { Ok(sub(&pw(g(b, "b")?, int(2))?, &mul(&[int(4), g(b, "a")?, g(b, "c")?])?)?) };
    let quad_cond = |b: &Bound| -> R<bool> {
        Ok(b.free(&["a", "b", "c"])? && b.integer("n")? && eq(&g(b, "n2")?, &mul(&[int(2), g(b, "n")?])?)? && b.ilt("p", 0)? && !eq(&disc(b)?, &Basic::zero())?)
    };
    let quad_factors = |b: &Bound, z: &Basic, q: &Basic| -> R<Basic> {
        let (bb, c, p) = (g(b, "b")?, g(b, "c")?, g(b, "p")?);
        let cz = mul(&[int(2), c, z.clone()])?;
        Ok(mul(&[pw(add(&[bb.clone(), neg(q)?, cz.clone()])?, p.clone())?, pw(add(&[bb, q.clone(), cz])?, p)?])?)
    };
    let quad_lead = |b: &Bound| -> R<Basic> { Ok(pw(mul(&[int(4), g(b, "c")?])?, neg(&g(b, "p")?)?)?) };
    clause!(pw_(trinom(), dot("p")), |b| quad_cond(&b), {
        let q = fresh_symbol("q");
        let e = ei3(&quad_lead(&b)?, &quad_factors(&b, x, &q)?, x)?;
        let root = rt_simplest(&disc(&b)?, 2)?;
        replace_all(&e, vec![(q, root), (x.clone(), pw(g(&b, "u")?, g(&b, "n")?)?)])
    });
    clause!(
        times_(vec![pw_(dot("u"), o1("m")), pw_(trinom(), dot("p"))]),
        |b| {
            let (m, n) = (b.int_of("m")?, b.int_of("n")?);
            Ok(quad_cond(&b)?
                && b.integer("n2")?
                && matches!((m, n), (Some(m), Some(n)) if 0 < m && m < 2 * n && !(m == n && b.eq("p", -1).unwrap_or(false))))
        },
        {
            let q = fresh_symbol("q");
            let xn = pw(x.clone(), g(&b, "n")?)?;
            let w = mul(&[pw(x.clone(), g(&b, "m")?)?, quad_factors(&b, &xn, &q)?])?;
            let e = ei3(&quad_lead(&b)?, &w, x)?;
            let root = rt_simplest(&disc(&b)?, 2)?;
            replace_all(&e, vec![(q, root), (x.clone(), g(&b, "u")?)])
        }
    );
    // (c + d.*u^n.)/(a + b.*u^n2.) with n2 = 2 n: q = Rt[-a/b, 2]
    clause!(
        times_(vec![plus_(vec![dot("c"), times_(vec![o1("d"), pw_(dot("u"), o1("n"))])]), recip(plus_(vec![dot("a"), times_(vec![o1("b"), pw_(dot("u"), o1("n2"))])]))]),
        |b| Ok(b.free(&["a", "b", "c", "d", "n"])? && eq(&g(&b, "n2")?, &mul(&[int(2), g(&b, "n")?])?)?),
        {
            let (aa, bb, c, d) = (g(&b, "a")?, g(&b, "b")?, g(&b, "c")?, g(&b, "d")?);
            let q = rt_simplest(&neg(&div(&aa, &bb)?)?, 2)?;
            let un = pw(g(&b, "u")?, g(&b, "n")?)?;
            let dq = mul(&[d, q.clone()])?;
            let two_bq = mul(&[int(2), bb, q.clone()])?;
            let t1 = neg(&div(&sub(&c, &dq)?, &mul(&[two_bq.clone(), add(&[q.clone(), un.clone()])?])?)?)?;
            let t2 = neg(&div(&add(&[c, dq])?, &mul(&[two_bq, sub(&q, &un)?])?)?)?;
            Ok(add(&[t1, t2])?)
        }
    );
    // (d. + e.*(f. + g.*u^n.))/(a. + b.*u^n. + c.*u^n2.): q = Rt[b^2 - 4 a c, 2]
    clause!(
        times_(vec![
            plus_(vec![o0("d"), times_(vec![o1("e"), plus_(vec![o0("f"), times_(vec![o1("g"), pw_(dot("u"), o1("n"))])])])]),
            recip(trinom()),
        ]),
        |b| Ok(b.free(&["a", "b", "c", "d", "e", "f", "g", "n"])? && eq(&g(&b, "n2")?, &mul(&[int(2), g(&b, "n")?])?)? && !eq(&disc(&b)?, &Basic::zero())?),
        {
            let (bb, c, d, e, f, gg) = (g(&b, "b")?, g(&b, "c")?, g(&b, "d")?, g(&b, "e")?, g(&b, "f")?, g(&b, "g")?);
            let q = rt_simplest(&disc(&b)?, 2)?;
            let num = sub(&mul(&[int(2), c.clone(), add(&[d, mul(&[e.clone(), f])?])?])?, &mul(&[bb.clone(), e.clone(), gg.clone()])?)?;
            let r = together_simplify(&[div(&num, &q)?])?;
            let cu = mul(&[int(2), c, pw(g(&b, "u")?, g(&b, "n")?)?])?;
            let eg = mul(&[e, gg])?;
            let t1 = div(&add(&[eg.clone(), r.clone()])?, &add(&[bb.clone(), neg(&q)?, cu.clone()])?)?;
            let t2 = div(&sub(&eg, &r)?, &add(&[bb, q, cu])?)?;
            Ok(add(&[t1, t2])?)
        }
    );
    // u/v -> PolynomialDivide[u, v, x] for polynomials with Exponent[u] >= Exponent[v]
    clause!(
        times_(vec![dot("u"), recip(dot("v"))]),
        |b| Ok(b.poly("u")? && b.poly("v")? && deg(&g(&b, "u")?)? >= deg(&g(&b, "v")?)?),
        polynomial_divide(&[g(&b, "u")?, g(&b, "v")?, x.clone()])
    );
    // u*(a.*x)^p with p not an integer, u a polynomial -> ExpandToSum[(a x)^p, u, x]
    clause!(
        times_(vec![dot("u"), pw_(times_(vec![o1("a"), xl()]), dot("p"))]),
        |b| Ok(!b.integer("p")? && b.poly("u")?),
        {
            let ax = pw(mul(&[g(&b, "a")?, x.clone()])?, g(&b, "p")?)?;
            expand_to_sum(&[ax, g(&b, "u")?, x.clone()])
        }
    );
    // u.*v^p with p not an integer -> ExpandIntegrand[NormalizeIntegrand[v^p, x], u, x]
    clause!(times_(vec![o1("u"), pw_(dot("v"), dot("p"))]), |b| Ok(!b.integer("p")?), {
        let vp = normalize_integrand(&[pw(g(&b, "v")?, g(&b, "p")?)?, x.clone()])?;
        ei3(&vp, &g(&b, "u")?, x)
    });
    // ExpandExpression[u, x] when it is a sum
    let v = expand_expression(&[u.clone(), x.clone()])?;
    if v.is_add() {
        return Ok(v);
    }
    // u^m./(a + b.*u^n) with 0 < m < n -> ExpandBinomial[a, b, m, n, u, x]
    clause!(
        times_(vec![pw_(dot("u"), o1("m")), recip(binom(dot("a"), "n"))]),
        |b| Ok(b.free(&["a", "b"])? && matches!((b.int_of("m")?, b.int_of("n")?), (Some(m), Some(n)) if 0 < m && m < n)),
        {
            let (m, n) = (b.int_of("m")?.expect("an integer"), b.int_of("n")?.expect("an integer"));
            expand_binomial(&g(&b, "a")?, &g(&b, "b")?, m, n, &g(&b, "u")?, x)
        }
    );
    Ok(u.clone())
}

/// The clauses of `ExpandIntegrand[u, x]` that do not match patterns
/// (for an expression the matcher cannot read).
fn expand_integrand_last(u: &Basic, x: &Basic) -> R<Basic> {
    let v = expand_expression(&[u.clone(), x.clone()])?;
    Ok(if v.is_add() { v } else { u.clone() })
}

/// `PolynomialDivide[u, v, x]`: the polynomial quotient of `u` and `v` plus
/// the remainder over `v` (the quotient term by term, the remainder's lowest
/// power of `x` and its free factors taken out); `PolynomialDivide[u, v, w,
/// x]`: the same for polynomials in `w`.
pub fn polynomial_divide(a: &[Basic]) -> R<Basic> {
    if a.len() == 4 {
        let (w, x) = (&a[2], &a[3]);
        let u = polynomial_in_subst(&[a[0].clone(), w.clone(), x.clone()])?;
        let v = polynomial_in_subst(&[a[1].clone(), w.clone(), x.clone()])?;
        let r = polynomial_divide(&[u, v, x.clone()])?;
        return replace_all(&r, vec![(x.clone(), w.clone())]);
    }
    let (u, v, x) = (&a[0], &a[1], &a[2]);
    let (quo, rem) = poly_div(u, v, x)?;
    let monomials = |p: &Basic, by: &Basic| -> R<Basic> {
        let Some(cs) = poly_coefficients(p, x)? else { return Ok(core_together(&div(p, by)?, false, true)?) };
        let mut ts = Vec::new();
        for (k, c) in cs.iter().enumerate() {
            if *c != Basic::zero() {
                ts.push(core_together(&div(&mul(&[c.clone(), pow(x, &int(k as i64))?])?, by)?, false, true)?);
            }
        }
        Ok(add(&ts)?)
    };
    let quo = monomials(&quo, &Basic::one())?;
    let rem = core_together(&rem, false, true)?;
    if rem == Basic::zero() {
        return Ok(quo);
    }
    let free = free_factors(&[rem.clone(), x.clone()])?;
    let rem = nonfree_factors(&[rem, x.clone()])?;
    let low = exponent(&[rem.clone(), x.clone(), crate::expr::sym("Min")])?;
    let mut monomial = pow(x, &low)?;
    if truth(&neg_q(&[coefficient(&[rem.clone(), x.clone(), Basic::zero()])?])?) {
        monomial = mul(&[int(-1), monomial])?;
    }
    let rem = monomials(&rem, &monomial)?;
    let den = if truth(&binomial_q(&[v.clone(), x.clone()])?) { expand_to_sum(&[v.clone(), x.clone()])? } else { v.clone() };
    Ok(add(&[quo, div(&mul(&[free, monomial, rem])?, &den)?])?)
}
