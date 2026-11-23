//! Mathematica's functions (`Expand`, `Together`, `Coefficient`, `D`, ...) and the implementations shared by the other modules (zero tests, polynomial degrees, binomial parts, signs, ...); the Python port's `utils/utility_functions.py`.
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
use super::constraints_rubi::*;
use super::rubi_utils::*;

pub fn b(v: bool) -> R<Basic> {
    Ok(boolean(v))
}

pub fn is_free(u: &Basic, x: &Basic) -> bool {
    if is_list(x) {
        return x.args().iter().all(|v| is_free(u, v));
    }
    !u.has(x)
}

pub fn rational_value(e: &Basic) -> Option<&sympy_extras_core::numbers::Rat> {
    match e.head() {
        Head::Rational { value, .. } => Some(value),
        _ => None,
    }
}

pub fn is_integer(e: &Basic) -> bool {
    rational_value(e).is_some_and(|v| v.is_int())
}

/// Whether `u` is zero (`PossibleZeroQ`): structurally, after expansion, or
/// after simplification.
pub fn is_zero(u: &Basic) -> R<bool> {
    if u.is_number_class() || u.args().is_empty() {
        return Ok(*u == Basic::zero());
    }
    if matches!(u.head(), Head::BooleanTrue | Head::BooleanFalse | Head::Tuple) {
        return Ok(false);
    }
    if numerically_nonzero(u) {
        return Ok(false);
    }
    let e = expand_expr(u)?;
    if e == Basic::zero() {
        return Ok(true);
    }
    // `Simplify` is the expensive step (and not cooperative with the time
    // limit): only on expressions of a modest size
    if leaf_count_of(&e) > SIMPLIFY_LEAVES {
        return Ok(false);
    }
    Ok(simplify_expr(&e)? == Basic::zero())
}

/// The largest leaf count `Simplify` is tried on by the zero and sign tests.
pub const SIMPLIFY_LEAVES: usize = 120;

/// `Simplify[u]` when `u` is small enough, else `u`.
pub fn simplify_small(u: &Basic) -> R<Basic> {
    if u.args().is_empty() || leaf_count_of(u) > SIMPLIFY_LEAVES {
        Ok(u.clone())
    } else {
        simplify_expr(u)
    }
}

/// `u` has a reliable nonzero value at one of two generic points of its
/// symbols (the Python port's `_provably_nonzero`): then `u` is not zero.
pub fn numerically_nonzero(u: &Basic) -> bool {
    if has_undefined(u) {
        return false;
    }
    let mut syms: Vec<Basic> = u.free_symbols().into_iter().collect();
    syms.sort_by(|p, q| p.compare(q).cmp(&0));
    for (p, q) in [(7i64, 10i64), (13, 17)] {
        let values: Vec<(Basic, Basic)> = syms
            .iter()
            .enumerate()
            .map(|(i, s)| (s.clone(), Basic::from_rational(sympy_extras_core::numbers::rat(p + 3 * i as i64, q + i as i64))))
            .collect();
        if let Some((re, im)) = sympy_extras_core::numeric::reliable_complex(u, 15, &values) {
            if (re * re + im * im).sqrt() > 1e-9 {
                return true;
            }
        }
    }
    false
}

pub fn eq(u: &Basic, v: &Basic) -> R<bool> {
    if u == v {
        return Ok(true);
    }
    let non_number = |e: &Basic| matches!(e.head(), Head::BooleanTrue | Head::BooleanFalse | Head::Tuple | Head::Symbol(_));
    if (non_number(u) || non_number(v)) && (u.args().is_empty() && v.args().is_empty()) {
        // two different atoms; symbols may still be equal as heads or values
        if matches!((u.head(), v.head()), (Head::Symbol(_), Head::Symbol(_))) {
            return Ok(false);
        }
    }
    if matches!(u.head(), Head::BooleanTrue | Head::BooleanFalse | Head::Tuple)
        || matches!(v.head(), Head::BooleanTrue | Head::BooleanFalse | Head::Tuple)
    {
        return Ok(false);
    }
    is_zero(&sub(u, v)?)
}

/// `u op v` decided (`None`: undecided, which Rubi's `GtQ` & co. take as false).
pub fn order(u: &Basic, v: &Basic, accepted: &[i32]) -> R<bool> {
    let simple = |e: &Basic| -> R<Basic> { simplify_small(e) };
    let (u, v) = (simple(u)?, simple(v)?);
    Ok(compare(&u, &v, accepted)? == Some(true))
}

pub fn chain(a: &[Basic], accepted: &[i32]) -> R<Basic> {
    for w in a.windows(2) {
        if !order(&w[0], &w[1], accepted)? {
            return b(false);
        }
    }
    b(true)
}

pub fn rat_negative(v: &sympy_extras_core::numbers::Rat) -> bool {
    sympy_extras_core::numbers::rat_is_negative(v)
}

pub fn rat_positive(v: &sympy_extras_core::numbers::Rat) -> bool {
    !rat_is_negative_or_zero(v)
}

pub fn rat_is_negative_or_zero(v: &sympy_extras_core::numbers::Rat) -> bool {
    sympy_extras_core::numbers::rat_is_negative(v) || *v == sympy_extras_core::numbers::Rat::from(0)
}

/// Mathematica's `Expand` (products and integer powers; logarithms stay).
pub fn expand_expr(u: &Basic) -> R<Basic> {
    Ok(expand_method(u)?)
}

pub fn simplify_expr(u: &Basic) -> R<Basic> {
    Ok(core_simplify(u, &Options::default())?)
}

/// The degree of `u` in `x` when `u` is a polynomial in `x`.
pub fn poly_degree(u: &Basic, x: &Basic) -> R<Option<i64>> {
    if polynomial_like(u, std::slice::from_ref(x), PolynomialKind::Polynomial) != Some(true) {
        return Ok(None);
    }
    let e = expand_expr(u)?;
    if !e.has(x) {
        return Ok(Some(0));
    }
    match Poly::new(&e, std::slice::from_ref(x)) {
        Ok(p) => Ok(Some(p.degree(0)?)),
        Err(_) => Ok(None),
    }
}

/// The coefficients of `u` in `x`, lowest degree first, when it is a polynomial.
pub fn poly_coefficients(u: &Basic, x: &Basic) -> R<Option<Vec<Basic>>> {
    if poly_degree(u, x)?.is_none() {
        return Ok(None);
    }
    let e = expand_expr(u)?;
    if !e.has(x) {
        return Ok(Some(vec![e]));
    }
    let p = Poly::new(&e, std::slice::from_ref(x))?;
    let mut c = p.all_coeffs()?;
    c.reverse();
    Ok(Some(c))
}

/// The power of `x` in a term (`x^k * rest`): `(k, rest)`, `None` when the term
/// is not of that form.
pub fn split_power(term: &Basic, x: &Basic) -> R<Option<(Basic, Basic)>> {
    let factors: Vec<Basic> = if term.is_mul() { term.args().to_vec() } else { vec![term.clone()] };
    let mut k = Basic::zero();
    let mut rest = Vec::new();
    for f in factors {
        if f == *x {
            k = add(&[k, Basic::one()])?;
        } else if f.is_pow() && f.args()[0] == *x && !f.args()[1].has(x) {
            k = add(&[k, f.args()[1].clone()])?;
        } else if f.has(x) {
            return Ok(None);
        } else {
            rest.push(f);
        }
    }
    Ok(Some((k, mul(&rest)?)))
}

/// `Expand[u]`.
pub fn expand(a: &[Basic]) -> R<Basic> {
    expand_mma(&a[0])
}

/// `Together[u]`.
pub fn together(a: &[Basic]) -> R<Basic> {
    Ok(core_together(&a[0], false, true)?)
}

/// `Simplify[u]`.
pub fn simplify(a: &[Basic]) -> R<Basic> {
    simplify_small(&a[0])
}

/// `FullSimplify[u]`.
pub fn full_simplify(a: &[Basic]) -> R<Basic> {
    simplify_small(&a[0])
}

/// `Cancel[u]`.
pub fn cancel(a: &[Basic]) -> R<Basic> {
    Ok(sympy_extras_core::polys::polytools::cancel(&a[0], &[])?)
}

/// `Factor[u]`.
pub fn factor(a: &[Basic]) -> R<Basic> {
    Ok(sympy_extras_core::polys::polytools::factor(&a[0], &[], false, true)?)
}

/// `Apart[u, x]`.
pub fn apart(a: &[Basic]) -> R<Basic> {
    Ok(sympy_extras_core::polys::partfrac::apart(&a[0], a.get(1), false)?)
}

/// `Numerator[u]`.
pub fn numerator(a: &[Basic]) -> R<Basic> {
    Ok(as_numer_denom(&a[0])?.0)
}

/// `Denominator[u]`.
pub fn denominator(a: &[Basic]) -> R<Basic> {
    Ok(as_numer_denom(&a[0])?.1)
}

/// `Coefficient[u, x, n]` (`n` defaults to 1): the coefficient of `x^n` in
/// the expanded `u`.
pub fn coefficient(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let n = a.get(2).cloned().unwrap_or_else(Basic::one);
    let e = expand_expr(u)?;
    let terms: Vec<Basic> = if e.is_add() { e.args().to_vec() } else { vec![e] };
    let mut out = Vec::new();
    for t in terms {
        if let Some((k, rest)) = split_power(&t, x)? {
            if k == n {
                out.push(rest);
            }
        }
    }
    Ok(add(&out)?)
}

/// `Exponent[u, x]`: the largest power of `x` in the expanded `u`.
pub fn exponent(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let e = expand_expr(u)?;
    if e == Basic::zero() {
        return Ok(sympy_extras_core::core::basic::Basic::atom(Head::NegativeInfinity));
    }
    let terms: Vec<Basic> = if e.is_add() { e.args().to_vec() } else { vec![e] };
    let mut best: Option<Basic> = None;
    for t in terms {
        let k = match split_power(&t, x)? {
            Some((k, _)) => k,
            None => return Err(RubiError::Unsupported(format!("Exponent of a non-polynomial term {t:?}"))),
        };
        best = Some(match best {
            None => k,
            Some(b) => {
                if sympy_extras_core::core::relational::compare(&k, &b, &[1])? == Some(true) {
                    k
                } else {
                    b
                }
            }
        });
    }
    Ok(best.unwrap_or_else(Basic::zero))
}

/// `D[u, x]`.
pub fn d(a: &[Basic]) -> R<Basic> {
    let mut u = a[0].clone();
    let x = &a[1];
    if is_list(x) {
        // D[u, {x, n}]
        let it = items(x);
        let n: u64 = match it[1].head() {
            Head::Rational { value, .. } if value.is_int() => {
                sympy_extras_core::numbers::numer(value).to_string().parse().unwrap_or(0)
            }
            _ => return Err(RubiError::Unsupported("D order".into())),
        };
        for _ in 0..n {
            u = derivative(&u, &it[0])?;
        }
        return Ok(u);
    }
    Ok(derivative(&u, x)?)
}

/// `GCD[m, n, ...]` of integers.
pub fn gcd(a: &[Basic]) -> R<Basic> {
    let mut g = sympy_extras_core::numbers::Int::from(0);
    for v in a {
        match v.head() {
            Head::Rational { value, .. } if value.is_int() => {
                g = sympy_extras_core::numbers::gcd(&g, &sympy_extras_core::numbers::numer(value));
            }
            _ => return Err(RubiError::Unsupported("GCD of non-integers".into())),
        }
    }
    Ok(Basic::integer(g))
}

/// `Mod[m, n]` of integers.
pub fn mod_(a: &[Basic]) -> R<Basic> {
    match (a[0].head(), a[1].head()) {
        (Head::Rational { value: m, .. }, Head::Rational { value: n, .. }) if m.is_int() && n.is_int() => {
            let (m, n) = (sympy_extras_core::numbers::numer(m), sympy_extras_core::numbers::numer(n));
            Ok(Basic::integer(sympy_extras_core::numbers::mod_floor(&m, &n)))
        }
        _ => Err(RubiError::Unsupported("Mod of non-integers".into())),
    }
}

/// `Floor[u]` (Mathematica's 1-argument form).
pub fn floor(a: &[Basic]) -> R<Basic> {
    Ok(sympy_extras_core::functions::elementary::integers::floor(&a[0])?)
}

/// `Hypergeometric2F1[a, b, c, z]`.
pub fn hypergeometric2_f1(a: &[Basic]) -> R<Basic> {
    Ok(sympy_extras_core::functions::special::hyper::hyper(
        &[a[0].clone(), a[1].clone()],
        &[a[2].clone()],
        &a[3],
    )?)
}

/// `HypergeometricPFQ[{a...}, {b...}, z]`.
pub fn hypergeometric_pfq(a: &[Basic]) -> R<Basic> {
    Ok(sympy_extras_core::functions::special::hyper::hyper(&items(&a[0]), &items(&a[1]), &a[2])?)
}

/// `Sum[...]` is not ported.
pub fn _list(a: &[Basic]) -> R<Basic> {
    Ok(list(a.to_vec()))
}

pub fn rational(e: &Basic) -> Option<&Rat> {
    match e.head() {
        Head::Rational { value, .. } => Some(value),
        _ => None,
    }
}

pub fn first_arg(u: &Basic) -> Basic {
    u.args()[0].clone()
}

/// `Rest[u]` of a sum or product: the same operation of the other arguments.
pub fn rest_args(u: &Basic) -> R<Basic> {
    let others = u.args()[1..].to_vec();
    Ok(if u.is_add() { add(&others)? } else { mul(&others)? })
}

pub fn together_expr(u: &Basic) -> R<Basic> {
    Ok(sympy_extras_core::polys::rationaltools::together(u, false, true)?)
}

pub fn is_polynomial(u: &Basic, x: &Basic) -> R<bool> {
    if is_list(x) {
        for v in x.args() {
            if !is_polynomial(u, v)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    if matches!(x.head(), Head::Symbol(_)) {
        return Ok(poly_degree(u, x)?.is_some());
    }
    // a polynomial in x^v: in a new variable for x^v, with no x left
    match in_power_variable(u, x)? {
        Some((w, y)) => Ok(poly_degree(&w, &y)?.is_some()),
        None => Ok(false),
    }
}

/// `u` written in a new variable `y` for the power `x^v` (when no `x` is left).
pub fn in_power_variable(u: &Basic, xv: &Basic) -> R<Option<(Basic, Basic)>> {
    if !xv.is_pow() {
        return Ok(None);
    }
    let x = &xv.args()[0];
    let y = Dummy::new("y", &[]).0;
    let w = sympy_extras_core::core::subs::subs(&expand_expr(u)?, xv, &y)?;
    if w.has(x) {
        return Ok(None);
    }
    Ok(Some((w, y)))
}

/// `BinomialParts[u, x]`: `{a, b, n}` for `u` equivalent to `a + b x^n`
/// (`n != 0`, `b != 0`), else `False`.
pub fn binomial_parts(u: &Basic, x: &Basic) -> R<Option<(Basic, Basic, Basic)>> {
    if let Some(c) = poly_coefficients(u, x)? {
        let deg = c.len() as i64 - 1;
        if deg <= 0 {
            return Ok(None);
        }
        let nonzero: Vec<usize> = (0..c.len()).filter(|&i| c[i] != Basic::zero()).collect();
        let lead = c[deg as usize].clone();
        return Ok(match nonzero.as_slice() {
            [_] => Some((Basic::zero(), lead, Basic::int(deg))),
            [0, _] => Some((c[0].clone(), lead, Basic::int(deg))),
            _ => None,
        });
    }
    if u.is_pow() {
        return Ok(if u.args()[0] == *x && !u.args()[1].has(x) {
            Some((Basic::zero(), Basic::one(), u.args()[1].clone()))
        } else {
            None
        });
    }
    if u.is_mul() {
        let (f, r) = (first_arg(u), rest_args(u)?);
        if !f.has(x) {
            return Ok(binomial_parts(&r, x)?.map(|(a2, b2, n)| (mul_(&f, &a2), mul_(&f, &b2), n)));
        }
        if !r.has(x) {
            return Ok(binomial_parts(&f, x)?.map(|(a1, b1, n)| (mul_(&r, &a1), mul_(&r, &b1), n)));
        }
        let Some((a, bb, m)) = binomial_parts(&f, x)? else { return Ok(None) };
        let Some((c, d, n)) = binomial_parts(&r, x)? else { return Ok(None) };
        let mn = add(&[m.clone(), n.clone()])?;
        if is_zero(&a)? {
            if is_zero(&c)? {
                return Ok(Some((Basic::zero(), mul_(&bb, &d), mn)));
            }
            if is_zero(&mn)? {
                return Ok(Some((mul_(&bb, &d), mul_(&bb, &c), m)));
            }
            return Ok(None);
        }
        if is_zero(&c)? {
            if is_zero(&mn)? {
                return Ok(Some((mul_(&bb, &d), mul_(&a, &d), n)));
            }
            return Ok(None);
        }
        if is_zero(&sub(&m, &n)?)? && is_zero(&add(&[mul_(&a, &d), mul_(&bb, &c)])?)? {
            return Ok(Some((mul_(&a, &c), mul_(&bb, &d), mul(&[Basic::int(2), m])?)));
        }
        return Ok(None);
    }
    if u.is_add() {
        let (f, r) = (first_arg(u), rest_args(u)?);
        if !f.has(x) {
            return Ok(binomial_parts(&r, x)?.map(|(a2, b2, n)| (add_(&f, &a2), b2, n)));
        }
        if !r.has(x) {
            return Ok(binomial_parts(&f, x)?.map(|(a1, b1, n)| (add_(&r, &a1), b1, n)));
        }
        let Some((a1, b1, n1)) = binomial_parts(&f, x)? else { return Ok(None) };
        let Some((a2, b2, n2)) = binomial_parts(&r, x)? else { return Ok(None) };
        if is_zero(&sub(&n1, &n2)?)? {
            return Ok(Some((add_(&a1, &a2), add_(&b1, &b2), n1)));
        }
    }
    Ok(None)
}

pub fn mul_(a: &Basic, b: &Basic) -> Basic {
    mul(&[a.clone(), b.clone()]).expect("product")
}

pub fn add_(a: &Basic, b: &Basic) -> Basic {
    add(&[a.clone(), b.clone()]).expect("sum")
}

/// Whether `t` is `b*x` with `b` free of `x` (or `x` itself).
pub fn linear_monomial(t: &Basic, x: &Basic) -> bool {
    if t == x {
        return true;
    }
    t.is_mul() && {
        let (with_x, free): (Vec<&Basic>, Vec<&Basic>) = t.args().iter().partition(|f| f.has(x));
        let _ = free;
        with_x.len() == 1 && with_x[0] == x
    }
}

/// Whether `t` is `c*x^2` with `c` free of `x`.
pub fn square_monomial(t: &Basic, x: &Basic) -> bool {
    let is_sq = |f: &Basic| f.is_pow() && f.args()[0] == *x && f.args()[1] == Basic::int(2);
    if is_sq(t) {
        return true;
    }
    t.is_mul() && {
        let with_x: Vec<&Basic> = t.args().iter().filter(|f| f.has(x)).collect();
        with_x.len() == 1 && is_sq(with_x[0])
    }
}

pub fn is_rational_function(u: &Basic, x: &Basic) -> bool {
    if u.args().is_empty() || !u.has(x) {
        return true;
    }
    if u.is_pow() && is_integer(&u.args()[1]) {
        return is_rational_function(&u.args()[0], x);
    }
    if u.is_mul() || u.is_add() {
        return u.args().iter().all(|f| is_rational_function(f, x));
    }
    false
}

/// `PolynomialQuotient[p, q, x]`.
pub fn polynomial_quotient(a: &[Basic]) -> R<Basic> {
    let (q, _) = poly_div(&a[0], &a[1], &a[2])?;
    Ok(q)
}

/// `PolynomialRemainder[p, q, x]`.
pub fn polynomial_remainder(a: &[Basic]) -> R<Basic> {
    let (_, r) = poly_div(&a[0], &a[1], &a[2])?;
    Ok(r)
}

pub fn poly_div(p: &Basic, q: &Basic, x: &Basic) -> R<(Basic, Basic)> {
    let gens = std::slice::from_ref(x);
    let (pp, qq) = (Poly::new(&expand_expr(p)?, gens)?, Poly::new(&expand_expr(q)?, gens)?);
    let (quo, rem) = pp.div(&qq)?;
    Ok((quo.as_expr()?, rem.as_expr()?))
}

pub fn is_pos(u: &Basic) -> R<bool> {
    let v = if u.args().is_empty() { u.clone() } else { simplify_small(&together_expr(u)?)? };
    pos_aux(&v)
}

pub fn re_im(u: &Basic) -> R<(Basic, Basic)> {
    let re = sympy_extras_core::functions::apply_function(Function::Re, std::slice::from_ref(u))?;
    let im = sympy_extras_core::functions::apply_function(Function::Im, std::slice::from_ref(u))?;
    Ok((re, im))
}

pub fn pos_aux(u: &Basic) -> R<bool> {
    if u.free_symbols().is_empty() && u.args().iter().all(|_| true) && !has_undefined(u) {
        // a numeric value
        let (re, im) = re_im(u)?;
        let (re, im) = (simplify_small(&re)?, simplify_small(&im)?);
        if is_zero(&re)? {
            if is_zero(&im)? {
                return Ok(false);
            }
            return Ok(compare(&im, &Basic::zero(), &[1])? == Some(true));
        }
        if let Some(v) = compare(&re, &Basic::zero(), &[1])? {
            return Ok(v);
        }
    }
    if is_true(u, Predicate::positive) {
        return Ok(true);
    }
    if is_true(u, Predicate::nonpositive) {
        return Ok(false);
    }
    if u.is_pow() {
        let e = &u.args()[1];
        if is_integer(e) {
            let even = rational(e).is_some_and(|v| (numer(v) % Int::from(2)) == Int::from(0));
            return Ok(even || pos_aux(&u.args()[0])?);
        }
        return Ok(true);
    }
    if u.is_mul() {
        let r = rest_args(u)?;
        return Ok(if pos_aux(&first_arg(u))? { pos_aux(&r)? } else { !pos_aux(&r)? });
    }
    if u.is_add() {
        return pos_aux(&first_arg(u));
    }
    Ok(true)
}

pub fn has_undefined(u: &Basic) -> bool {
    matches!(u.head(), Head::Undefined(_)) || u.args().iter().any(has_undefined)
}

pub fn rat_gcd(m: &Rat, n: &Rat) -> Rat {
    let g = int_gcd(&numer(m), &numer(n));
    let l = int_lcm(&denom(m), &denom(n));
    sympy_extras_core::numbers::rat_from_parts(g, l)
}

/// `NumericFactor[u]`: the real numeric factor of `u`.
pub fn numeric_factor_of(u: &Basic) -> R<Basic> {
    if let Some(_) = rational(u) {
        return Ok(u.clone());
    }
    if u.is_number_class() || matches!(u.head(), Head::ImaginaryUnit) {
        return Ok(Basic::one());
    }
    if u.is_pow() {
        let (base, e) = (&u.args()[0], &u.args()[1]);
        if let (Some(bv), Some(ev)) = (rational(base), rational(e)) {
            if !ev.is_int() {
                return Ok(if crate::utils::rat_positive(ev) {
                    Basic::from_rational(sympy_extras_core::numbers::recip(&rat_from_int_(&denom(bv))))
                } else {
                    Basic::from_rational(sympy_extras_core::numbers::recip(&rat_from_int_(&numer(bv))))
                });
            }
        }
        return Ok(Basic::one());
    }
    if u.is_mul() {
        let fs = u.args().iter().map(numeric_factor_of).collect::<R<Vec<_>>>()?;
        return Ok(mul(&fs)?);
    }
    if u.is_add() {
        let m = numeric_factor_of(&first_arg(u))?;
        let n = numeric_factor_of(&rest_args(u)?)?;
        if let (Some(mv), Some(nv)) = (rational(&m), rational(&n)) {
            let g = rat_gcd(mv, nv);
            let neg = |v: &Rat| crate::utils::rat_negative(v);
            return Ok(if neg(mv) && neg(nv) {
                Basic::from_rational(-g)
            } else {
                Basic::from_rational(g)
            });
        }
        return Ok(Basic::one());
    }
    Ok(Basic::one())
}

pub fn rat_from_int_(n: &Int) -> Rat {
    sympy_extras_core::numbers::rat_from_int(n)
}

/// Mathematica's `LeafCount`.
pub fn leaf_count_of(u: &Basic) -> usize {
    match u.head() {
        Head::Rational { value, .. } if !value.is_int() => 3,
        _ if u.args().is_empty() => 1,
        _ => 1 + u.args().iter().map(leaf_count_of).sum::<usize>(),
    }
}

pub fn leaf_count(a: &[Basic]) -> R<Basic> {
    Ok(Basic::int(leaf_count_of(&a[0]) as i64))
}

pub fn is_number(u: &Basic) -> bool {
    rational(u).is_some() || complex_parts(u).is_some()
}

/// `(re, im)` of an explicit complex number `p + q I`.
pub fn complex_parts(u: &Basic) -> Option<(Basic, Basic)> {
    if matches!(u.head(), Head::ImaginaryUnit) {
        return Some((Basic::zero(), Basic::one()));
    }
    if u.is_mul() && u.args().len() == 2 && rational(&u.args()[0]).is_some() && matches!(u.args()[1].head(), Head::ImaginaryUnit) {
        return Some((Basic::zero(), u.args()[0].clone()));
    }
    if u.is_add() && u.args().len() == 2 && rational(&u.args()[0]).is_some() {
        if let Some((z, im)) = complex_parts(&u.args()[1]) {
            if z == Basic::zero() {
                return Some((u.args()[0].clone(), im));
            }
        }
    }
    None
}

pub fn ordered(u: &Basic, v: &Basic) -> bool {
    u.compare(v) <= 0
}

pub fn abs_rat(v: &Rat) -> Rat {
    if crate::utils::rat_negative(v) {
        -v.clone()
    } else {
        v.clone()
    }
}

pub fn simpler(u: &Basic, v: &Basic) -> R<bool> {
    let (ru, rv) = (rational(u), rational(v));
    if is_integer(u) {
        if is_integer(v) {
            let (uu, vv) = (ru.expect("integer"), rv.expect("integer"));
            if uu == vv {
                return Ok(false);
            }
            if *uu == -vv.clone() {
                return Ok(crate::utils::rat_negative(vv));
            }
            return Ok(abs_rat(uu) < abs_rat(vv));
        }
        return Ok(true);
    }
    if is_integer(v) {
        return Ok(false);
    }
    if let Some(uu) = ru {
        if let Some(vv) = rv {
            if denom(uu) == denom(vv) {
                return simpler(&Basic::integer(numer(uu)), &Basic::integer(numer(vv)));
            }
            return Ok(denom(uu) < denom(vv));
        }
        return Ok(true);
    }
    if rv.is_some() {
        return Ok(false);
    }
    if let (Some((ur, ui)), Some((vr, vi))) = (complex_parts(u), complex_parts(v)) {
        if ur == Basic::zero() && vr == Basic::zero() {
            return simpler(&ui, &vi);
        }
        if ur == vr {
            return simpler(&ui, &vi);
        }
        return simpler(&ur, &vr);
    }
    if complex_parts(u).is_some() {
        return Ok(false);
    }
    if is_number(u) {
        return Ok(if is_number(v) { ordered(u, v) } else { true });
    }
    if is_number(v) {
        return Ok(false);
    }
    let atom = |e: &Basic| e.args().is_empty();
    if atom(u) {
        return Ok(if atom(v) { ordered(u, v) } else { true });
    }
    if atom(v) {
        return Ok(false);
    }
    let (lu, lv) = (leaf_count_of(u), leaf_count_of(v));
    if u.head().same_head(v.head()) {
        if u.args().len() == v.args().len() {
            if lu == lv {
                for (p, q) in u.args().iter().zip(v.args()) {
                    if p != q {
                        return simpler(p, q);
                    }
                }
                return Ok(false);
            }
            return Ok(lu < lv);
        }
        return Ok(u.args().len() < v.args().len());
    }
    if lu == lv {
        return Ok(!ordered(v, u));
    }
    Ok(lu < lv)
}

pub fn sum_simpler_aux(u: &Basic, v: &Basic) -> R<bool> {
    if v.is_add() {
        let (f, r) = (first_arg(v), rest_args(v)?);
        return Ok((rational(&f).is_some() || sum_simpler_aux(u, &f)?) && (rational(&r).is_some() || sum_simpler_aux(u, &r)?));
    }
    if u.is_add() {
        return Ok(sum_simpler_aux(&first_arg(u), v)? || sum_simpler_aux(&rest_args(u)?, v)?);
    }
    if *v == Basic::zero() {
        return Ok(false);
    }
    let nn = |e: &Basic| nonnumeric_factors(std::slice::from_ref(e));
    if nn(u)? != nn(v)? {
        return Ok(false);
    }
    let (nu, nv) = (numeric_factor_of(u)?, numeric_factor_of(v)?);
    let q = div(&nu, &nv)?;
    let half = Basic::from_rational(sympy_extras_core::numbers::rat(-1, 2));
    Ok(compare(&q, &half, &[-1])? == Some(true)
        || (q == half && compare(&nu, &Basic::zero(), &[-1])? == Some(true)))
}

pub const INVERSE_FUNCTIONS: &[Function] = &[
    Function::Log,
    Function::Asin,
    Function::Acos,
    Function::Atan,
    Function::Acot,
    Function::Asec,
    Function::Acsc,
    Function::Asinh,
    Function::Acosh,
    Function::Atanh,
    Function::Acoth,
    Function::Asech,
    Function::Acsch,
    Function::PolyLog,
];

/// `InverseFunctionQ[u]` (a log, an inverse trig or hyperbolic function, a polylog).
pub fn is_inverse_function(u: &Basic) -> bool {
    matches!(u.head(), Head::Function(f) if INVERSE_FUNCTIONS.contains(f))
}

pub fn is_calculus(u: &Basic) -> bool {
    matches!(u.head(), Head::Derivative | Head::Integral)
        || matches!(undefined_name(u), Some("Int" | "D" | "Integrate" | "Dif" | "Subst" | "Unintegrable"))
}

pub fn inverse_function_free(u: &Basic, x: &Basic) -> bool {
    if u.args().is_empty() {
        return true;
    }
    if is_inverse_function(u) || is_calculus(u) || matches!(u.head(), Head::Hyper | Head::Function(Function::AppellF1)) {
        return !u.has(x);
    }
    u.args().iter().all(|v| inverse_function_free(v, x))
}

/// `u*w` with `u` distributed over the terms of `w` that depend on `x`.
pub fn distribute(u: &Basic, w: &Basic, x: &Basic) -> R<Basic> {
    let free = free_terms(&[w.clone(), x.clone()])?;
    let r = nonfree_terms(&[w.clone(), x.clone()])?;
    let mut terms = vec![mul(&[u.clone(), free])?];
    let rs: Vec<Basic> = if r.is_add() { r.args().to_vec() } else { vec![r] };
    for t in rs {
        terms.push(mul(&[u.clone(), t])?);
    }
    Ok(add(&terms)?)
}

/// `{...}` helpers used by Rubi code: `First`, `Rest`, `Length`.
pub fn length(a: &[Basic]) -> R<Basic> {
    Ok(Basic::int(a[0].args().len() as i64))
}

pub fn first(a: &[Basic]) -> R<Basic> {
    Ok(first_arg(&a[0]))
}

pub fn rest(a: &[Basic]) -> R<Basic> {
    if is_list(&a[0]) {
        return Ok(list(a[0].args()[1..].to_vec()));
    }
    rest_args(&a[0])
}

pub fn is_rational_number(e: &Basic) -> bool {
    matches!(e.head(), Head::Rational { .. })
}

/// `TrinomialParts[u, x]`: `{a, b, c, n}` for `u` equivalent to
/// `a + b x^n + c x^(2n)`.
pub fn trinomial_parts(u: &Basic, x: &Basic) -> R<Option<[Basic; 4]>> {
    if let Some(c) = poly_coefficients(u, x)? {
        let len = c.len();
        if len < 3 || len % 2 == 0 || is_zero(&c[(len - 1) / 2])? {
            return Ok(None);
        }
        for (i, ci) in c.iter().enumerate() {
            if i != 0 && i != len - 1 && i != (len - 1) / 2 && !is_zero(ci)? {
                return Ok(None);
            }
        }
        return Ok(Some([c[0].clone(), c[(len - 1) / 2].clone(), c[len - 1].clone(), Basic::int(((len - 1) / 2) as i64)]));
    }
    if u.is_pow() && u.args()[1] == Basic::int(2) {
        if let Some((p, q, n)) = binomial_parts(&u.args()[0], x)? {
            if !is_zero(&p)? {
                let two = Basic::int(2);
                return Ok(Some([pow(&p, &two)?, mul(&[two.clone(), p.clone(), q.clone()])?, pow(&q, &two)?, n]));
            }
        }
    }
    Ok(None)
}

pub fn algebraic(u: &Basic, x: &Basic, flag: bool) -> bool {
    if is_list(u) {
        return u.args().iter().all(|v| algebraic(v, x, flag));
    }
    if u.args().is_empty() || !u.has(x) {
        return true;
    }
    if u.is_pow() && (is_rational_number(&u.args()[1]) || (flag && !u.args()[1].has(x))) {
        return algebraic(&u.args()[0], x, flag);
    }
    if u.is_mul() || u.is_add() {
        return u.args().iter().all(|v| algebraic(v, x, flag));
    }
    false
}

pub const TRIG: &[Function] = &[Function::Sin, Function::Cos, Function::Tan, Function::Cot, Function::Sec, Function::Csc];

pub const HYPERBOLIC: &[Function] =
    &[Function::Sinh, Function::Cosh, Function::Tanh, Function::Coth, Function::Sech, Function::Csch];
pub const INERT: &[&str] = &["sin", "cos", "tan", "cot", "sec", "csc"];

pub fn head_in(u: &Basic, fs: &[Function]) -> bool {
    match u.head() {
        Head::Function(f) => fs.contains(f),
        // a bare head bound by a wildcard head (`F` of `F_[...]`)
        Head::Symbol(s) => crate::expr::named_function(&s.name).is_some_and(|f| fs.contains(&f)),
        _ => false,
    }
}

pub fn is_inert_trig(u: &Basic) -> bool {
    undefined_name(u).is_some_and(|n| INERT.contains(&n)) || matches!(u.head(), Head::Symbol(s) if INERT.contains(&s.name.as_str()))
}

pub fn fractional_power_factor(u: &Basic) -> bool {
    if u.args().is_empty() {
        return matches!(u.head(), Head::ImaginaryUnit);
    }
    if u.is_pow() {
        return matches!(u.args()[1].head(), Head::Rational { value, .. } if !value.is_int());
    }
    if u.is_mul() {
        return u.args().iter().any(fractional_power_factor);
    }
    false
}

pub fn lt0(u: &Basic) -> R<bool> {
    Ok(truth(&crate::utils::lt_q(&[u.clone(), Basic::zero()])?))
}

pub fn lt_decided(u: &Basic, v: &Basic) -> R<bool> {
    Ok(truth(&crate::utils::lt_q(&[u.clone(), v.clone()])?))
}

/// `Discriminant[p, x]`.
pub fn discriminant(a: &[Basic]) -> R<Basic> {
    Ok(sympy_extras_core::polys::polytools::discriminant_expr(
        &crate::utils::expand_expr(&a[0])?,
        std::slice::from_ref(&a[1]),
    )?)
}

// ---- FunctionOfQ and its trig/hyperbolic helpers (Rubi's
// IntegrationUtilityFunctions.m, "FunctionOfQ"), one implementation for the
// circular and the hyperbolic functions.

/// A family of six functions: sin, cos, tan, cot, sec, csc (or the
/// hyperbolic ones).
#[derive(Clone, Copy)]
struct Family([Function; 6]);
const CIRC: Family = Family([Function::Sin, Function::Cos, Function::Tan, Function::Cot, Function::Sec, Function::Csc]);
const HYP: Family =
    Family([Function::Sinh, Function::Cosh, Function::Tanh, Function::Coth, Function::Sech, Function::Csch]);
const SIN: usize = 0;
const COS: usize = 1;
const TAN: usize = 2;
const COT: usize = 3;
const SEC: usize = 4;
const CSC: usize = 5;

fn fun_of(u: &Basic) -> Option<Function> {
    match u.head() {
        Head::Function(f) => Some(*f),
        _ => None,
    }
}

impl Family {
    fn member(&self, u: &Basic) -> bool {
        fun_of(u).is_some_and(|f| self.0.contains(&f)) && u.args().len() == 1
    }
    fn is(&self, u: &Basic, which: &[usize]) -> bool {
        u.args().len() == 1 && fun_of(u).is_some_and(|f| which.iter().any(|&k| self.0[k] == f))
    }
    fn apply(&self, which: usize, v: &Basic) -> R<Basic> {
        Ok(sympy_extras_core::functions::apply_function(self.0[which], std::slice::from_ref(v))?)
    }
}

/// `CalculusQ[u]`.
fn calculus_q(u: &Basic) -> bool {
    matches!(u.head(), Head::Derivative | Head::Integral)
        || undefined_name(u).is_some_and(|n| matches!(&*n, "Int" | "D" | "Integrate" | "Sum" | "Product" | "Integral"))
}

fn simp_quotient(u: &Basic, v: &Basic) -> R<Basic> {
    let q = div(u, v)?;
    if is_rational_number(&q) { Ok(q) } else { simplify_small(&q) }
}

/// `IntegerQuotientQ[u, v]`.
fn integer_quotient_q(u: &Basic, v: &Basic) -> R<bool> {
    Ok(rational(&simp_quotient(u, v)?).is_some_and(|r| r.is_int()))
}

fn parity_quotient(u: &Basic, v: &Basic, odd: bool) -> R<bool> {
    Ok(rational(&simp_quotient(u, v)?)
        .is_some_and(|r| r.is_int() && ((numer(r) % Int::from(2)) != Int::from(0)) == odd))
}

fn is_odd(e: &Basic) -> bool {
    rational(e).is_some_and(|r| r.is_int() && (numer(r) % Int::from(2)) != Int::from(0))
}

fn is_even(e: &Basic) -> bool {
    rational(e).is_some_and(|r| r.is_int() && (numer(r) % Int::from(2)) == Int::from(0))
}

fn is_integer_power(u: &Basic) -> bool {
    u.is_pow() && rational(&u.args()[1]).is_some_and(|r| r.is_int())
}

/// `LeadFactor[u]`, `RemainingFactors[u]` (the factors of a product).
fn lead_and_rest(u: &Basic) -> R<(Basic, Basic)> {
    if u.is_mul() {
        let args = u.args();
        return Ok((args[0].clone(), mul(&args[1..].to_vec())?));
    }
    Ok((u.clone(), Basic::one()))
}

/// `FindTrigFactor[func1, func2, u, v, flag]`: `Some((w, u/func[w]^n))`.
fn find_trig_factor(fam: Family, which: [usize; 2], u: &Basic, v: &Basic, flag: bool) -> R<Option<(Basic, Basic)>> {
    if *u == Basic::one() {
        return Ok(None);
    }
    let (lead, rest) = lead_and_rest(u)?;
    let (base, deg) = if lead.is_pow() { (lead.args()[0].clone(), lead.args()[1].clone()) } else { (lead.clone(), Basic::one()) };
    if fam.is(&base, &which)
        && is_odd(&deg)
        && integer_quotient_q(&base.args()[0], v)?
        && (flag || !is_zero(&sub(&base.args()[0], v)?)?)
    {
        return Ok(Some((base.args()[0].clone(), rest)));
    }
    if !u.is_mul() {
        return Ok(None);
    }
    Ok(match find_trig_factor(fam, which, &rest, v, flag)? {
        None => None,
        Some((w, r)) => Some((w, mul(&[lead, r])?)),
    })
}

fn all_args(u: &Basic, f: &mut dyn FnMut(&Basic) -> R<bool>) -> R<bool> {
    for a in u.args() {
        if !f(a)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `PureFunctionOfSinQ` and its siblings: every trig function of `v` in `u`
/// is one of `which`.
fn pure_function_of(fam: Family, which: &[usize], u: &Basic, v: &Basic, x: &Basic) -> R<bool> {
    if u.args().is_empty() {
        return Ok(u != x);
    }
    if calculus_q(u) {
        return Ok(false);
    }
    if fam.member(u) && is_zero(&sub(&u.args()[0], v)?)? {
        return Ok(fam.is(u, which));
    }
    all_args(u, &mut |a| pure_function_of(fam, which, a, v, x))
}

/// `FunctionOfSinQ[u, v, x]` (or `FunctionOfSinhQ`).
fn function_of_sin(fam: Family, u: &Basic, v: &Basic, x: &Basic) -> R<bool> {
    if u.args().is_empty() {
        return Ok(u != x);
    }
    if calculus_q(u) {
        return Ok(false);
    }
    if fam.member(u) && integer_quotient_q(&u.args()[0], v)? {
        return Ok(if parity_quotient(&u.args()[0], v, true)? { fam.is(u, &[SIN, CSC]) } else { fam.is(u, &[COS, SEC]) });
    }
    if is_integer_power(u) && fam.member(&u.args()[0]) && integer_quotient_q(&u.args()[0].args()[0], v)? {
        return if is_even(&u.args()[1]) { Ok(true) } else { function_of_sin(fam, &u.args()[0], v, x) };
    }
    if u.is_mul() {
        // Cos[v/2]*Sin[v/2]*w (as a function of Sin[v])
        let half = div(v, &super::base::int(2))?;
        let args = u.args();
        let ci = args.iter().position(|a| fam.is(a, &[COS]) && a.args()[0] == half);
        let si = args.iter().position(|a| fam.is(a, &[SIN]) && a.args()[0] == half);
        if let (Some(ci), Some(si)) = (ci, si) {
            let rest: Vec<Basic> = args.iter().enumerate().filter(|(i, _)| *i != ci && *i != si).map(|(_, a)| a.clone()).collect();
            return function_of_sin(fam, &mul(&rest)?, v, x);
        }
        if let Some((w, r)) = find_trig_factor(fam, [SIN, CSC], u, v, false)? {
            if parity_quotient(&w, v, false)? {
                return function_of_sin(fam, &mul(&[fam.apply(COS, v)?, r])?, v, x);
            }
        }
        if let Some((w, r)) = find_trig_factor(fam, [COS, SEC], u, v, false)? {
            if parity_quotient(&w, v, true)? {
                return function_of_sin(fam, &mul(&[fam.apply(COS, v)?, r])?, v, x);
            }
        }
        if let Some((_, r)) = find_trig_factor(fam, [TAN, COT], u, v, true)? {
            return function_of_sin(fam, &mul(&[fam.apply(COS, v)?, r])?, v, x);
        }
    }
    all_args(u, &mut |a| function_of_sin(fam, a, v, x))
}

/// `FunctionOfCosQ[u, v, x]` (or `FunctionOfCoshQ`).
fn function_of_cos(fam: Family, u: &Basic, v: &Basic, x: &Basic) -> R<bool> {
    if u.args().is_empty() {
        return Ok(u != x);
    }
    if calculus_q(u) {
        return Ok(false);
    }
    if fam.member(u) && integer_quotient_q(&u.args()[0], v)? {
        return Ok(fam.is(u, &[COS, SEC]));
    }
    if is_integer_power(u) && fam.member(&u.args()[0]) && integer_quotient_q(&u.args()[0].args()[0], v)? {
        return if is_even(&u.args()[1]) { Ok(true) } else { function_of_cos(fam, &u.args()[0], v, x) };
    }
    if u.is_mul() {
        if let Some((_, r)) = find_trig_factor(fam, [SIN, CSC], u, v, false)? {
            return function_of_cos(fam, &mul(&[fam.apply(SIN, v)?, r])?, v, x);
        }
        if let Some((_, r)) = find_trig_factor(fam, [TAN, COT], u, v, true)? {
            return function_of_cos(fam, &mul(&[fam.apply(SIN, v)?, r])?, v, x);
        }
    }
    all_args(u, &mut |a| function_of_cos(fam, a, v, x))
}

/// `OddTrigPowerQ[u, v, x]` (or `OddHyperbolicPowerQ`).
fn odd_trig_power(fam: Family, u: &Basic, v: &Basic, x: &Basic) -> R<bool> {
    if fam.is(u, &[SIN, COS, SEC, CSC]) {
        return parity_quotient(&u.args()[0], v, true);
    }
    if u.is_pow() {
        return Ok(is_odd(&u.args()[1]) && odd_trig_power(fam, &u.args()[0], v, x)?);
    }
    if u.is_mul() {
        let nonfree: Vec<Basic> = u.args().iter().filter(|f| !is_free(f, x)).cloned().collect();
        if nonfree.len() < u.args().len() {
            return odd_trig_power(fam, &mul(&nonfree)?, v, x);
        }
        let mut lst = vec![];
        for a in u.args() {
            if !function_of_tan(fam, a, v, x)? {
                lst.push(a.clone());
            }
        }
        return Ok(lst.is_empty() || (lst.len() == 1 && odd_trig_power(fam, &lst[0], v, x)?));
    }
    if u.is_add() {
        return all_args(u, &mut |a| odd_trig_power(fam, a, v, x));
    }
    Ok(false)
}

/// `FunctionOfTanQ[u, v, x]` (or `FunctionOfTanhQ`).
fn function_of_tan(fam: Family, u: &Basic, v: &Basic, x: &Basic) -> R<bool> {
    if u.args().is_empty() {
        return Ok(u != x);
    }
    if calculus_q(u) {
        return Ok(false);
    }
    if fam.member(u) && integer_quotient_q(&u.args()[0], v)? {
        return Ok(fam.is(u, &[TAN, COT]) || parity_quotient(&u.args()[0], v, false)?);
    }
    if u.is_pow() && is_even(&u.args()[1]) {
        let base = &u.args()[0];
        if fam.member(base) && integer_quotient_q(&base.args()[0], v)? {
            return Ok(true);
        }
        if base.is_add() {
            return function_of_tan(fam, &expand_expr(&pow(base, &super::base::int(2))?)?, v, x);
        }
    }
    if u.is_mul() {
        let mut lst = vec![];
        for a in u.args() {
            if !function_of_tan(fam, a, v, x)? {
                lst.push(a.clone());
            }
        }
        return Ok(lst.is_empty()
            || (lst.len() == 2 && odd_trig_power(fam, &lst[0], v, x)? && odd_trig_power(fam, &lst[1], v, x)?));
    }
    all_args(u, &mut |a| function_of_tan(fam, a, v, x))
}

/// `(base, exponent)` of a power (`exp(u)` is `E^u`).
fn power_parts(u: &Basic) -> Option<(Basic, Basic)> {
    if u.is_pow() {
        return Some((u.args()[0].clone(), u.args()[1].clone()));
    }
    if fun_of(u) == Some(Function::Exp) {
        return Some((e_(), u.args()[0].clone()));
    }
    None
}

/// `FunctionOfExpnQ[u, v, x]`: the degree of `u` as a function of `v`, or
/// `None` (Rubi's `False`).
fn function_of_expn(u: &Basic, v: &Basic, x: &Basic) -> R<Option<Basic>> {
    if u == v {
        return Ok(Some(Basic::one()));
    }
    if u.args().is_empty() {
        return Ok(if u == x { None } else { Some(Basic::zero()) });
    }
    if calculus_q(u) {
        return Ok(None);
    }
    if let Some((ub, ue)) = power_parts(u) {
        if is_free(&ue, x) {
            if is_zero(&sub(&ub, v)?)? {
                return Ok(Some(if rational(&ue).is_some_and(|r| r.is_int()) { ue } else { Basic::one() }));
            }
            if let Some((vb, ve)) = power_parts(v) {
                if is_free(&ve, x) && is_zero(&sub(&ub, &vb)?)? {
                    if let Some(vr) = rational(&ve) {
                        let ok = rational(&ue).is_some_and(|ur| {
                            let q = ur.clone() / vr.clone();
                            q.is_int() && (*vr > Rat::from(0) || *ur < Rat::from(0))
                        });
                        return Ok(if ok { Some(div(&ue, &ve)?) } else { None });
                    }
                    let q = simplify_small(&div(&ue, &ve)?)?;
                    return Ok(if rational(&q).is_some_and(|r| r.is_int()) { Some(q) } else { None });
                }
            }
            return function_of_expn(&ub, v, x);
        }
    }
    if u.is_mul() {
        let nonfree: Vec<Basic> = u.args().iter().filter(|f| !is_free(f, x)).cloned().collect();
        if nonfree.len() < u.args().len() {
            return function_of_expn(&mul(&nonfree)?, v, x);
        }
        if v.is_mul() {
            let (u1, ur) = lead_and_rest(u)?;
            let (v1, vr) = lead_and_rest(v)?;
            let Some(deg1) = function_of_expn(&u1, &v1, x)? else { return Ok(None) };
            let deg2 = function_of_expn(&ur, &vr, x)?;
            let ok = deg2.as_ref() == Some(&deg1) && is_free(&simplify_small(&div(u, &pow(v, &deg1)?)?)?, x);
            return Ok(if ok { Some(deg1) } else { None });
        }
    }
    let mut degs = vec![];
    for a in u.args() {
        match function_of_expn(a, v, x)? {
            None => return Ok(None),
            Some(d) => degs.push(d),
        }
    }
    Ok(Some(gcd(&degs)?))
}

/// `FunctionOfQ[v, u, x, PureFlag]`: `u` is a function of `v`.
pub fn function_of_q(a: &[Basic]) -> R<Basic> {
    let pure = a.get(3).is_some_and(|f| *f == tru());
    Ok(boolean(function_of(&a[0], &a[1], &a[2], pure)?))
}

fn function_of(v: &Basic, u: &Basic, x: &Basic, pure: bool) -> R<bool> {
    if is_free(u, x) {
        return Ok(false);
    }
    if v.args().is_empty() {
        return Ok(true);
    }
    if !truth(&inert_trig_free_q(std::slice::from_ref(u))?) {
        return function_of(v, &activate_trig(std::slice::from_ref(u))?, x, pure);
    }
    if v.is_mul() && v.args().iter().any(|f| is_free(f, x)) {
        let nonfree: Vec<Basic> = v.args().iter().filter(|f| !is_free(f, x)).cloned().collect();
        return function_of(&mul(&nonfree)?, u, x, pure);
    }
    for fam in [CIRC, HYP] {
        if !fam.member(v) {
            continue;
        }
        let w = &v.args()[0];
        return if pure {
            if fam.is(v, &[SIN, CSC]) {
                pure_function_of(fam, &[SIN, CSC], u, w, x)
            } else if fam.is(v, &[COS, SEC]) {
                pure_function_of(fam, &[COS, SEC], u, w, x)
            } else if fam.is(v, &[TAN]) {
                pure_function_of(fam, &[TAN, COT], u, w, x)
            } else {
                pure_function_of(fam, &[COT], u, w, x)
            }
        } else if fam.is(v, &[SIN, CSC]) {
            function_of_sin(fam, u, w, x)
        } else if fam.is(v, &[COS, SEC]) {
            function_of_cos(fam, u, w, x)
        } else {
            function_of_tan(fam, u, w, x)
        };
    }
    Ok(function_of_expn(u, v, x)?.is_some())
}

/// `ProductOfLinearPowersQ[u, x]`.
fn product_of_linear_powers(u: &Basic, x: &Basic) -> R<bool> {
    if is_free(u, x) {
        return Ok(true);
    }
    let (base, n) = if u.is_pow() { (u.args()[0].clone(), u.args()[1].clone()) } else { (u.clone(), Basic::one()) };
    if is_free(&n, x) && poly_degree(&base, x)? == Some(1) {
        return Ok(true);
    }
    if u.is_mul() {
        for f in u.args() {
            if !product_of_linear_powers(f, x)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    Ok(false)
}

/// `EasyDQ[u, x]`: `u` is easy to differentiate.
fn easy_d(u: &Basic, x: &Basic) -> R<bool> {
    // u*x^m with m free of x
    if u.is_mul() {
        let k = u.args().iter().position(|f| {
            *f == *x || (f.is_pow() && f.args()[0] == *x && is_free(&f.args()[1], x))
        });
        if let Some(k) = k {
            let rest: Vec<Basic> = u.args().iter().enumerate().filter(|(i, _)| *i != k).map(|(_, f)| f.clone()).collect();
            return easy_d(&mul(&rest)?, x);
        }
    }
    if u.args().is_empty() || is_free(u, x) {
        return Ok(true);
    }
    if calculus_q(u) {
        return Ok(false);
    }
    if u.args().len() == 1 {
        return easy_d(&u.args()[0], x);
    }
    if binomial_parts(u, x)?.is_some() || product_of_linear_powers(u, x)? {
        return Ok(true);
    }
    if u.is_mul() || u.is_add() {
        let free: Vec<&Basic> = u.args().iter().filter(|f| !is_free(f, x)).collect();
        if u.is_mul() {
            return if free.len() == 1 { easy_d(free[0], x) } else { Ok(false) };
        }
        for t in u.args() {
            if !easy_d(t, x)? {
                return Ok(false);
            }
        }
        return Ok(true);
    }
    if u.args().len() == 2 {
        if is_free(&u.args()[0], x) {
            return easy_d(&u.args()[1], x);
        }
        if is_free(&u.args()[1], x) {
            return easy_d(&u.args()[0], x);
        }
    }
    Ok(false)
}

/// `DerivativeDivides[y, u, x]`: `u/D[y, x]` when it is free of `x`, else
/// `False`.
pub fn derivative_divides(a: &[Basic]) -> R<Basic> {
    let (y, u, x) = (&a[0], &a[1], &a[2]);
    // y = a*x
    if poly_degree(y, x)? == Some(1) && poly_coefficients(y, x)?.map_or(Ok(false), |c| is_zero(&c[0]))? {
        return Ok(fls());
    }
    let easy = match poly_degree(y, x)? {
        Some(dy) => poly_degree(u, x)?.is_some_and(|du| du == dy - 1),
        None => easy_d(y, x)?,
    };
    if !easy {
        return Ok(fls());
    }
    let dv = derivative(y, x)?;
    if is_zero(&dv)? {
        return Ok(fls());
    }
    let v = simplify_small(&div(u, &dv)?)?;
    Ok(if is_free(&v, x) { v } else { fls() })
}

/// `PiecewiseLinearQ[u, x]` and `PiecewiseLinearQ[u, v, x]`.
pub fn piecewise_linear_q(a: &[Basic]) -> R<Basic> {
    if a.len() == 3 {
        return Ok(boolean(piecewise_linear(&a[0], &a[2])? && piecewise_linear(&a[1], &a[2])?));
    }
    Ok(boolean(piecewise_linear(&a[0], &a[1])?))
}

fn piecewise_linear(u: &Basic, x: &Basic) -> R<bool> {
    if poly_degree(u, x)? == Some(1) {
        return Ok(true);
    }
    let Some(f) = fun_of(u) else { return Ok(false) };
    if u.args().len() != 1 {
        return Ok(false);
    }
    let w = &u.args()[0];
    if f == Function::Log {
        // Log[c*F^v]
        let factors: Vec<Basic> = if w.is_mul() { w.args().to_vec() } else { vec![w.clone()] };
        let nonfree: Vec<&Basic> = factors.iter().filter(|g| !is_free(g, x)).collect();
        if nonfree.len() == 1 {
            if let Some((base, v)) = power_parts(nonfree[0]) {
                return Ok(is_free(&base, x) && poly_degree(&v, x)? == Some(1));
            }
        }
        return Ok(false);
    }
    let Some(g) = fun_of(w) else { return Ok(false) };
    if w.args().len() != 1 || poly_degree(&w.args()[0], x)? != Some(1) {
        return Ok(false);
    }
    use Function::*;
    Ok(matches!(
        (f, g),
        (Atanh, Tanh) | (Atanh, Coth) | (Acoth, Coth) | (Acoth, Tanh) | (Atan, Tan) | (Atan, Cot) | (Acot, Cot) | (Acot, Tan)
    ))
}

/// `SubstForTrig[u, sin, cos, v, x]` (and `SubstForHyperbolic`).
fn subst_for_trig(fam: Family, u: &Basic, s: &Basic, c: &Basic, v: &Basic, x: &Basic) -> R<Basic> {
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    if fam.member(u) && integer_quotient_q(&u.args()[0], v)? {
        if is_zero(&sub(&u.args()[0], v)?)? {
            let one = Basic::one();
            let f = fun_of(u).expect("member");
            let k = fam.0.iter().position(|g| *g == f).expect("member");
            return Ok(match k {
                SIN => s.clone(),
                COS => c.clone(),
                TAN => div(s, c)?,
                COT => div(c, s)?,
                SEC => div(&one, c)?,
                _ => div(&one, s)?,
            });
        }
        // Head[u][k*x] trig-expanded, then x -> v
        let k = simp_quotient(&u.args()[0], v)?;
        let f = fun_of(u).expect("member");
        let multiple = sympy_extras_core::functions::apply_function(f, &[mul(&[k, x.clone()])?])?;
        let hints = sympy_extras_core::core::function::Hints { trig: true, ..sympy_extras_core::core::function::Hints::DEFAULT };
        let e = sympy_extras_core::core::function::expand_with(&multiple, true, hints)?;
        let e = sympy_extras_core::core::subs::subs(&e, x, v)?;
        let args: Vec<Basic> = e.args().iter().map(|t| subst_for_trig(fam, t, s, c, v, x)).collect::<R<_>>()?;
        return Ok(sympy_extras_core::core::function::rebuild_evaluated(&e, args)?);
    }
    if u.is_mul() {
        let half = div(v, &super::base::int(2))?;
        let args = u.args();
        let ci = args.iter().position(|a| fam.is(a, &[COS]) && a.args()[0] == half);
        let si = args.iter().position(|a| fam.is(a, &[SIN]) && a.args()[0] == half);
        if let (Some(ci), Some(si)) = (ci, si) {
            let rest: Vec<Basic> = args.iter().enumerate().filter(|(i, _)| *i != ci && *i != si).map(|(_, a)| a.clone()).collect();
            let r = subst_for_trig(fam, &mul(&rest)?, s, c, v, x)?;
            return Ok(mul(&[s.clone(), super::base::half(), r])?);
        }
    }
    let args: Vec<Basic> = u.args().iter().map(|t| subst_for_trig(fam, t, s, c, v, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `SubstForAux[u, v, x]`.
fn subst_for_aux(u: &Basic, v: &Basic, x: &Basic) -> R<Basic> {
    if u == v {
        return Ok(x.clone());
    }
    if u.args().is_empty() {
        if let Some((vb, ve)) = power_parts(v) {
            if is_free(&ve, x) && is_zero(&sub(u, &vb)?)? {
                return Ok(pow(x, &simplify_small(&div(&Basic::one(), &ve)?)?)?);
            }
        }
        return Ok(u.clone());
    }
    if let Some((ub, ue)) = power_parts(u) {
        if is_free(&ue, x) {
            if is_zero(&sub(&ub, v)?)? {
                return Ok(pow(x, &ue)?);
            }
            if let Some((vb, ve)) = power_parts(v) {
                if is_free(&ve, x) && is_zero(&sub(&ub, &vb)?)? {
                    return Ok(pow(x, &simplify_small(&div(&ue, &ve)?)?)?);
                }
            }
            return Ok(pow(&subst_for_aux(&ub, v, x)?, &ue)?);
        }
    }
    if u.is_mul() {
        let free: Vec<Basic> = u.args().iter().filter(|f| is_free(f, x)).cloned().collect();
        if !free.is_empty() {
            let nonfree: Vec<Basic> = u.args().iter().filter(|f| !is_free(f, x)).cloned().collect();
            return Ok(mul(&[mul(&free)?, subst_for_aux(&mul(&nonfree)?, v, x)?])?);
        }
        if v.is_mul() {
            return subst_for_aux(&u.args()[0], &v.args()[0], x);
        }
    }
    let args: Vec<Basic> = u.args().iter().map(|t| subst_for_aux(t, v, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `SubstFor[v, u, x]`: `u` (a function of `v`) with `x` for `v`;
/// `SubstFor[w, v, u, x]` is `SimplifyIntegrand[w*SubstFor[v, u, x], x]`.
pub fn subst_for(a: &[Basic]) -> R<Basic> {
    if a.len() == 4 {
        let s = subst_for(&a[1..])?;
        return super::rubi_utils::simplify_integrand(&[mul(&[a[0].clone(), s])?, a[3].clone()]);
    }
    subst_for3(&a[0], &a[1], &a[2])
}

fn subst_for3(v: &Basic, u: &Basic, x: &Basic) -> R<Basic> {
    if v.args().is_empty() {
        return Ok(sympy_extras_core::core::subs::subs(u, v, x)?);
    }
    if !truth(&inert_trig_free_q(std::slice::from_ref(u))?) {
        return subst_for3(v, &activate_trig(std::slice::from_ref(u))?, x);
    }
    if v.is_mul() && v.args().iter().any(|f| is_free(f, x)) {
        let free: Vec<Basic> = v.args().iter().filter(|f| is_free(f, x)).cloned().collect();
        let nonfree: Vec<Basic> = v.args().iter().filter(|f| !is_free(f, x)).cloned().collect();
        return subst_for3(&mul(&nonfree)?, u, &div(x, &mul(&free)?)?);
    }
    let one = Basic::one();
    let sq = |e: Basic| -> R<Basic> { Ok(pow(&e, &super::base::half())?) };
    let x2 = pow(x, &super::base::int(2))?;
    let one_minus = sq(sub(&one, &x2)?)?; // Sqrt[1-x^2]
    let one_plus = sq(add(&[one.clone(), x2.clone()])?)?; // Sqrt[1+x^2]
    let minus_one = sq(sub(&x2, &one)?)?; // Sqrt[-1+x^2]
    let inv = |e: &Basic| div(&one, e);
    for (fam, table) in [
        (
            CIRC,
            [
                (x.clone(), one_minus.clone()),
                (one_minus.clone(), x.clone()),
                (div(x, &one_plus)?, inv(&one_plus)?),
                (inv(&one_plus)?, div(x, &one_plus)?),
                (inv(&one_minus)?, inv(x)?),
                (inv(x)?, inv(&one_minus)?),
            ],
        ),
        (
            HYP,
            [
                (x.clone(), one_plus.clone()),
                (minus_one.clone(), x.clone()),
                (div(x, &one_minus)?, inv(&one_minus)?),
                (inv(&minus_one)?, div(x, &minus_one)?),
                (inv(&minus_one)?, inv(x)?),
                (inv(x)?, inv(&one_plus)?),
            ],
        ),
    ] {
        if fam.member(v) {
            let f = fun_of(v).expect("member");
            let k = fam.0.iter().position(|g| *g == f).expect("member");
            let (s, c) = &table[k];
            return subst_for_trig(fam, u, s, c, &v.args()[0], x);
        }
    }
    subst_for_aux(u, v, x)
}

/// Mathematica's `Expand[u]`: products and positive integer powers of sums
/// multiplied out at the top level, with sympy-extras-core's non-deep
/// `expand_multinomial` and `expand_mul` (the latter on the sums of a product
/// alone). Negative and fractional powers
/// (denominators, roots) and the arguments of functions are left alone;
/// sympy-extras-core's `expand_method` (SymPy's `expand`) also multiplies out
/// denominators: `1/(a + x)**2` becomes `1/(a**2 + 2*a*x + x**2)`.
pub fn expand_mma(u: &Basic) -> R<Basic> {
    use sympy_extras_core::core::function::{expand_mul, expand_multinomial};
    if u.is_add() {
        let ts: Vec<Basic> = u.args().iter().map(expand_mma).collect::<R<_>>()?;
        return Ok(add(&ts)?);
    }
    if u.is_mul() {
        // the sums multiplied out by expand_mul (on the sums alone: it also
        // distributes inside a denominator that is a product, as SymPy's),
        // then each term times the other factors
        let fs: Vec<Basic> = u.args().iter().map(expand_mma).collect::<R<_>>()?;
        let (sums, others): (Vec<Basic>, Vec<Basic>) = fs.into_iter().partition(|f| f.is_add());
        let rest = mul(&others)?;
        if sums.is_empty() {
            return Ok(rest);
        }
        let product = expand_mul(&mul(&sums)?, false)?;
        if !product.is_add() {
            return Ok(mul(&[product, rest])?);
        }
        let ts: Vec<Basic> = product.args().iter().map(|t| mul(&[t.clone(), rest.clone()])).collect::<Result<_, _>>()?;
        return Ok(add(&ts)?);
    }
    if u.is_pow() && rational(&u.args()[1]).is_some_and(|r| r.is_int() && *r > Rat::from(1)) {
        let b = expand_mma(&u.args()[0])?;
        return Ok(expand_multinomial(&pow(&b, &u.args()[1])?, false)?);
    }
    Ok(u.clone())
}

// ---- FunctionOfExponential (Rubi's fluid variables $base$, $expon$ and
// $exponFlag$ become a state passed along)

#[derive(Default)]
struct ExponState {
    base: Option<Basic>,
    expon: Option<Basic>,
    flag: bool,
}

fn coeff(u: &Basic, x: &Basic, k: i64) -> R<Basic> {
    coefficient(&[u.clone(), x.clone(), super::base::int(k)])
}

fn log_of(u: &Basic) -> R<Basic> {
    Ok(sympy_extras_core::functions::apply_function(Function::Log, std::slice::from_ref(u))?)
}

fn is_linear(u: &Basic, x: &Basic) -> R<bool> {
    Ok(poly_degree(u, x)? == Some(1))
}

fn is_pos_int(u: &Basic) -> bool {
    rational(u).is_some_and(|r| r.is_int() && *r > Rat::from(0))
}

/// `FunctionOfExponentialTestAux[base, expon, x]`.
fn expon_test_aux(st: &mut ExponState, base: &Basic, expon: &Basic, x: &Basic) -> R<bool> {
    let (Some(b0), Some(e0)) = (st.base.clone(), st.expon.clone()) else {
        st.base = Some(base.clone());
        st.expon = Some(expon.clone());
        return Ok(true);
    };
    let ratio = |c: i64| -> R<Basic> {
        simplify_small(&div(&mul(&[log_of(base)?, coeff(expon, x, c)?])?, &mul(&[log_of(&b0)?, coeff(&e0, x, c)?])?)?)
    };
    let mut tmp = ratio(1)?;
    if !is_rational_number(&tmp) {
        return Ok(false);
    }
    let swap = is_pos_int(base) && is_pos_int(&b0) && rational(base) < rational(&b0);
    let constant_free = is_zero(&coeff(&e0, x, 0)?)?;
    let differs = constant_free || !is_zero(&sub(&tmp, &ratio(0)?)?)?;
    if swap {
        st.base = Some(base.clone());
        st.expon = Some(expon.clone());
        tmp = div(&Basic::one(), &tmp)?;
    }
    let den = Basic::from_rational(Rat::from(denom(rational(&tmp).expect("rational"))));
    let e = st.expon.clone().expect("set");
    let mut e = if differs { div(&mul(&[coeff(&e, x, 1)?, x.clone()])?, &den)? } else { div(&e, &den)? };
    if rational(&tmp).is_some_and(|t| *t < Rat::from(0)) && truth(&neg_q(&[coeff(&e, x, 1)?])?) {
        e = mul(&[super::base::int(-1), e])?;
    }
    st.expon = Some(e);
    Ok(true)
}

/// `FunctionOfExponentialTest[u, x]`.
fn expon_test(st: &mut ExponState, u: &Basic, x: &Basic) -> R<bool> {
    if is_free(u, x) {
        return Ok(true);
    }
    if u == x || calculus_q(u) {
        return Ok(false);
    }
    if let Some((b, e)) = power_parts(u) {
        if is_free(&b, x) && is_linear(&e, x)? {
            st.flag = true;
            return expon_test_aux(st, &b, &e, x);
        }
    }
    if HYP.member(u) && is_linear(&u.args()[0], x)? {
        return expon_test_aux(st, &e_(), &u.args()[0], x);
    }
    if let Some((b, e)) = power_parts(u) {
        if is_free(&b, x) && e.is_add() {
            let (first, rest) = (e.args()[0].clone(), add(&e.args()[1..].to_vec())?);
            return Ok(expon_test(st, &pow(&b, &first)?, x)? && expon_test(st, &pow(&b, &rest)?, x)?);
        }
    }
    for a in u.args() {
        if !expon_test(st, a, x)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `FunctionOfExponentialQ[u, x]`: `u` is a function of `F^v` with `v`
/// linear in `x`, and has an explicit exponential.
pub fn function_of_exponential_q(a: &[Basic]) -> R<Basic> {
    let mut st = ExponState::default();
    Ok(boolean(expon_test(&mut st, &a[0], &a[1])? && st.flag))
}

/// `FunctionOfExponential[u, x]`: the `F^v` of which `u` is a function.
pub fn function_of_exponential(a: &[Basic]) -> R<Basic> {
    let mut st = ExponState::default();
    expon_test(&mut st, &a[0], &a[1])?;
    match (st.base, st.expon) {
        (Some(b), Some(e)) => Ok(pow(&b, &e)?),
        _ => Err(RubiError::ConditionFailed),
    }
}

/// `FunctionOfExponentialFunctionAux[u, x]`: `F^v` replaced by `x`.
fn expon_function_aux(st: &ExponState, u: &Basic, x: &Basic) -> R<Basic> {
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    let (b0, e0) = (st.base.clone().ok_or(RubiError::ConditionFailed)?, st.expon.clone().ok_or(RubiError::ConditionFailed)?);
    let scale = |c: &Basic| -> R<Basic> { simplify_small(&div(c, &mul(&[log_of(&b0)?, coeff(&e0, x, 1)?])?)?) };
    if let Some((b, e)) = power_parts(u) {
        if is_free(&b, x) && is_linear(&e, x)? {
            let t = pow(x, &scale(&mul(&[log_of(&b)?, coeff(&e, x, 1)?])?)?)?;
            return if is_zero(&coeff(&e0, x, 0)?)? { Ok(mul(&[pow(&b, &coeff(&e, x, 0)?)?, t])?) } else { Ok(t) };
        }
    }
    if HYP.member(u) && is_linear(&u.args()[0], x)? {
        let t = pow(x, &scale(&coeff(&u.args()[0], x, 1)?)?)?;
        let one = Basic::one();
        let half = super::base::half();
        let inv = div(&one, &t)?;
        let f = fun_of(u).expect("member");
        let k = HYP.0.iter().position(|g| *g == f).expect("member");
        let (p, m) = (add(&[t.clone(), inv.clone()])?, sub(&t, &inv)?);
        return Ok(match k {
            SIN => sub(&mul(&[half.clone(), t.clone()])?, &mul(&[half, inv])?)?,
            COS => add(&[mul(&[half.clone(), t.clone()])?, mul(&[half, inv])?])?,
            TAN => div(&m, &p)?,
            COT => div(&p, &m)?,
            SEC => div(&super::base::int(2), &p)?,
            _ => div(&super::base::int(2), &m)?,
        });
    }
    if let Some((b, e)) = power_parts(u) {
        if is_free(&b, x) && e.is_add() {
            let (first, rest) = (e.args()[0].clone(), add(&e.args()[1..].to_vec())?);
            return Ok(mul(&[expon_function_aux(st, &pow(&b, &first)?, x)?, expon_function_aux(st, &pow(&b, &rest)?, x)?])?);
        }
    }
    let args: Vec<Basic> = u.args().iter().map(|t| expon_function_aux(st, t, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `FunctionOfExponentialFunction[u, x]`: `u` with its `F^v` replaced by `x`.
pub fn function_of_exponential_function(a: &[Basic]) -> R<Basic> {
    let mut st = ExponState::default();
    expon_test(&mut st, &a[0], &a[1])?;
    let r = expon_function_aux(&st, &a[0], &a[1])?;
    super::rubi_utils::simplify_integrand(&[r, a[1].clone()])
}
