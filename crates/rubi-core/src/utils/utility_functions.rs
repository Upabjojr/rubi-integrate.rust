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
        // a value in double precision far above the rounding errors of its
        // terms settles it at once (the reliable evaluation below costs
        // ~1 ms, and EqQ/NeQ run it thousands of times per integral)
        if fast::clearly_nonzero(u, &values) {
            return true;
        }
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
    thread_local! {
        static CACHE: Memo = Default::default();
    }
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    memoized(&CACHE, u, |u| Ok(expand_method(u)?))
}

pub fn simplify_expr(u: &Basic) -> R<Basic> {
    thread_local! {
        static CACHE: Memo = Default::default();
    }
    memoized(&CACHE, u, |u| Ok(core_simplify(u, &Options::default())?))
}

type Memo = std::cell::RefCell<std::collections::HashMap<Basic, Basic>>;

/// `f(u)` through a cache per thread: sympy-extras-core's simplify (trigsimp,
/// fu), expand and together dominate the time of the rules' conditions,
/// and the backtracking computes them for the same expressions again and
/// again. The cache is cleared when it grows large; a failed or
/// interrupted computation is not cached.
fn memoized(cache: &'static std::thread::LocalKey<Memo>, u: &Basic, f: impl FnOnce(&Basic) -> R<Basic>) -> R<Basic> {
    if let Some(v) = cache.with(|c| c.borrow().get(u).cloned()) {
        return Ok(v);
    }
    let v = f(u)?;
    cache.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 20_000 {
            c.clear();
        }
        c.insert(u.clone(), v.clone());
    });
    Ok(v)
}

// ---- Constants in polynomial computations: sympy-extras-core's polynomial
// domains have no ZZ_I ("the domain ZZ_I of ... is not ported yet") nor
// EX ("the domain of ... (EX) is not ported yet"), so `I`, `pi`, `E`,
// `sqrt(2)`, `log(3)` ... are parameter symbols in the polynomial
// computations and come back after (they are constants: degrees,
// coefficients, quotients and partial fractions in `x` are the same, only
// not reduced by their relations such as `I^2 = -1`, which the arithmetic
// does once they are back). Before, `e + f x + pi/4` was no linear
// function of `x` and `a + I b x` no polynomial.

/// The subexpressions hidden so far, both ways (hash maps: a whole
/// scorecard hides thousands, and a list searched on every polynomial
/// computation slowed every integral of a long run down).
#[derive(Default)]
struct Hidden {
    symbol_of: std::collections::HashMap<Basic, Basic>,
    value_of: std::collections::HashMap<Basic, Basic>,
}

thread_local! {
    static HIDDEN: std::cell::RefCell<Hidden> = std::cell::RefCell::new(Hidden::default());
}

/// The largest irrational constants of `u` (none inside another): the
/// subexpressions with no symbols which are no rational numbers, atoms
/// (`pi`, `E`, `I`) or applications (`sqrt(2)`, `log(3)`), not sums or
/// products. Returns whether `u` has symbols (one pass, bottom up).
fn constants_of(u: &Basic, out: &mut Vec<Basic>) -> bool {
    if let Head::Symbol(_) | Head::Dummy(..) = u.head() {
        return true;
    }
    let mut inner: Vec<Basic> = Vec::new();
    let mut symbolic = false;
    for a in u.args() {
        symbolic |= constants_of(a, &mut inner);
    }
    let atomic = u.args().is_empty() || !matches!(u.head(), Head::Add | Head::Mul);
    let candidate = !symbolic
        && atomic
        && u.as_rational().is_none()
        && !matches!(u.head(), Head::BooleanTrue | Head::BooleanFalse | Head::Tuple);
    if candidate {
        if !out.contains(u) {
            out.push(u.clone());
        }
    } else {
        for c in inner {
            if !out.contains(&c) {
                out.push(c);
            }
        }
    }
    symbolic
}

/// `u` with its irrational constants as parameter symbols.
/// An A/B switch of the environment (read once).
pub fn switched_off(name: &'static str) -> bool {
    thread_local! {
        static SEEN: std::cell::RefCell<std::collections::HashMap<&'static str, bool>> = Default::default();
    }
    SEEN.with(|m| *m.borrow_mut().entry(name).or_insert_with(|| std::env::var(name).is_ok()))
}

pub fn hide_consts(u: &Basic) -> R<Basic> {
    if switched_off("RUBI_NO_HIDE") {
        // the Gaussian workaround alone, as before
        let i = Basic::imaginary_unit();
        return if u.has(&i) { Ok(sympy_extras_core::core::subs::subs(u, &i, &hidden_symbol(&i))?) } else { Ok(u.clone()) };
    }
    let mut found = Vec::new();
    constants_of(u, &mut found);
    let mut v = u.clone();
    for c in found {
        v = sympy_extras_core::core::subs::subs(&v, &c, &hidden_symbol(&c))?;
    }
    Ok(v)
}

/// The symbol standing for the hidden subexpression `c`.
fn hidden_symbol(c: &Basic) -> Basic {
    HIDDEN.with(|h| {
        let mut h = h.borrow_mut();
        if let Some(s) = h.symbol_of.get(c) {
            return s.clone();
        }
        let s = crate::expr::sym(&format!("rubi_const{}$", h.symbol_of.len()));
        h.symbol_of.insert(c.clone(), s.clone());
        h.value_of.insert(s.clone(), c.clone());
        s
    })
}

/// The largest subexpressions of `u` free of `x` which are no polynomials
/// in their symbols (`log(f)`, `sqrt(d)`, `sin(a)`, `pi`): the
/// coefficients of a polynomial in `x` which sympy-extras-core's domains
/// (ZZ, QQ and their polynomial rings) do not hold.
fn opaque_of(u: &Basic, x: &Basic, out: &mut Vec<Basic>) {
    let polynomial_node = match u.head() {
        Head::Add | Head::Mul | Head::Symbol(_) | Head::Dummy(..) => true,
        Head::Pow => u.args()[1].as_rational().is_some_and(|r| r.is_int() && !rat_negative(r)),
        _ => u.as_rational().is_some(),
    };
    if !polynomial_node && !u.has(x) {
        if !out.contains(u) {
            out.push(u.clone());
        }
        return;
    }
    for a in u.args() {
        opaque_of(a, x, out);
    }
}

/// `u` with its non-polynomial coefficients in `x` (see [`opaque_of`]) as
/// parameter symbols; [`show_consts`] puts them back.
pub fn hide_for(u: &Basic, x: &Basic) -> R<Basic> {
    if switched_off("RUBI_NO_HIDE_FOR") {
        return hide_consts(u);
    }
    let mut found = Vec::new();
    opaque_of(u, x, &mut found);
    let mut v = u.clone();
    for c in found {
        v = sympy_extras_core::core::subs::subs(&v, &c, &hidden_symbol(&c))?;
    }
    Ok(v)
}

/// `u` with the constants of [`hide_consts`] back.
pub fn show_consts(u: &Basic) -> R<Basic> {
    let back: Vec<(Basic, Basic)> = HIDDEN.with(|h| {
        let h = h.borrow();
        if h.value_of.is_empty() {
            return Vec::new();
        }
        u.free_symbols().into_iter().filter_map(|s| h.value_of.get(&s).map(|c| (c.clone(), s))).collect()
    });
    let mut v = u.clone();
    for (c, s) in back {
        v = sympy_extras_core::core::subs::subs(&v, &s, &c)?;
    }
    Ok(v)
}

/// sympy-extras-core's `together`, with Gaussian coefficients.
pub fn core_together(u: &Basic, deep: bool, fractions: bool) -> R<Basic> {
    thread_local! {
        static CACHE: Memo = Default::default();
    }
    let run = |u: &Basic| show_consts(&sympy_extras_core::polys::rationaltools::together(&hide_consts(u)?, deep, fractions)?);
    if deep || !fractions || u.args().is_empty() {
        return run(u);
    }
    memoized(&CACHE, u, run)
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
    match Poly::new(&hide_for(&e, x)?, std::slice::from_ref(x)) {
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
    let p = Poly::new(&hide_for(&e, x)?, std::slice::from_ref(x))?;
    let mut c: Vec<Basic> = p.all_coeffs()?.iter().map(show_consts).collect::<R<_>>()?;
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
    show_consts(&sympy_extras_core::polys::polytools::cancel(&hide_consts(&a[0])?, &[])?)
}

/// `Factor[u]`.
pub fn factor(a: &[Basic]) -> R<Basic> {
    show_consts(&sympy_extras_core::polys::polytools::factor(&hide_consts(&a[0])?, &[], false, true)?)
}

/// `Apart[u, x]`.
pub fn apart(a: &[Basic]) -> R<Basic> {
    show_consts(&sympy_extras_core::polys::partfrac::apart(&hide_consts(&a[0])?, a.get(1), false)?)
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
    // `Exponent[u, x, Min]`: the lowest exponent instead of the highest
    let order: i32 = match a.get(2).map(|h| h.head()) {
        Some(Head::Symbol(s)) if s.name == "Min" => -1,
        _ => 1,
    };
    let mut best: Option<Basic> = None;
    for t in terms {
        let k = match split_power(&t, x)? {
            Some((k, _)) => k,
            None => return Err(RubiError::Unsupported(format!("Exponent of a non-polynomial term {t:?}"))),
        };
        best = Some(match best {
            None => k,
            Some(b) => {
                if sympy_extras_core::core::relational::compare(&k, &b, &[order])? == Some(true) {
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
    core_together(u, false, true)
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
    let (pp, qq) = (Poly::new(&hide_for(&expand_expr(p)?, x)?, gens)?, Poly::new(&hide_for(&expand_expr(q)?, x)?, gens)?);
    let (quo, rem) = pp.div(&qq)?;
    Ok((show_consts(&quo.as_expr()?)?, show_consts(&rem.as_expr()?)?))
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
    show_consts(&sympy_extras_core::polys::polytools::discriminant_expr(
        &hide_for(&crate::utils::expand_expr(&a[0])?, &a[1])?,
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
    // rule 9.3 #13 and its kin try it on every factor pair of an integrand,
    // again on every path of the backtracking
    thread_local! {
        static CACHE: Memo = Default::default();
    }
    let key = Basic::new(Head::Tuple, a.to_vec());
    memoized(&CACHE, &key, |k| derivative_divides_uncached(k.args()))
}

fn derivative_divides_uncached(a: &[Basic]) -> R<Basic> {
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
    thread_local! {
        static CACHE: Memo = Default::default();
    }
    if u.args().is_empty() {
        return Ok(u.clone());
    }
    memoized(&CACHE, u, expand_mma_uncached)
}

fn expand_mma_uncached(u: &Basic) -> R<Basic> {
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

/// `PerfectSquareQ[u]` (from older Rubi versions, as in the Python port):
/// a rational with a rational square root, or a product of even powers.
pub fn perfect_square_q(a: &[Basic]) -> R<Basic> {
    fn perfect(u: &Basic) -> R<bool> {
        if let Some(r) = rational(u) {
            if *r <= Rat::from(0) {
                return Ok(false);
            }
            return Ok(is_rational_number(&pow(u, &super::base::half())?));
        }
        if u.is_pow() {
            return Ok(is_even(&u.args()[1]));
        }
        if u.is_mul() {
            for f in u.args() {
                if !perfect(f)? {
                    return Ok(false);
                }
            }
            return Ok(true);
        }
        if u.is_add() {
            let s = simplify_small(u)?;
            return if s.is_add() { Ok(false) } else { perfect(&s) };
        }
        Ok(false)
    }
    Ok(boolean(perfect(&a[0])?))
}

/// `PowerOfLinearQ[u, x]` (from older Rubi versions, as in the Python port):
/// `u` is `w^m` with `m` free of `x` and `w` a power of a linear binomial
/// (a polynomial whose square-free factorization is one linear factor).
pub fn power_of_linear_q(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let (w, m) = power_parts(u).unwrap_or((u.clone(), Basic::one()));
    if !is_free(&m, x) || poly_degree(&w, x)?.is_none() {
        return Ok(fls());
    }
    if poly_degree(&w, x)? == Some(1) {
        return Ok(tru());
    }
    if rational(&m).is_some_and(|r| r.is_int()) {
        let f = show_consts(&sympy_extras_core::polys::polytools::sqf(&hide_consts(&w)?, &[], false)?)?;
        let (base, n) = power_parts(&f).unwrap_or((f.clone(), Basic::one()));
        let base = super::rubi_utils::nonfree_factors(&[base, x.clone()])?;
        return Ok(boolean(is_free(&n, x) && poly_degree(&base, x)? == Some(1)));
    }
    Ok(fls())
}

/// `QuotientOfLinearsParts[u, x]`: `{a, b, c, d}` with `u = (a + b*x)/(c + d*x)`.
fn linears_parts(u: &Basic, x: &Basic) -> R<Option<[Basic; 4]>> {
    let (zero, one) = (Basic::zero(), Basic::one());
    if u == x {
        return Ok(Some([zero.clone(), one.clone(), one, zero]));
    }
    if is_free(u, x) {
        return Ok(Some([u.clone(), zero.clone(), one, zero]));
    }
    if poly_degree(u, x)? == Some(1) {
        return Ok(Some([coeff(u, x, 0)?, coeff(u, x, 1)?, one, zero]));
    }
    if u.is_mul() {
        let free: Vec<Basic> = u.args().iter().filter(|f| is_free(f, x)).cloned().collect();
        if !free.is_empty() {
            let k = mul(&free)?;
            let rest = super::rubi_utils::nonfree_factors(&[u.clone(), x.clone()])?;
            return Ok(linears_parts(&rest, x)?.map(|[p, q, r, s]| {
                [mul(&[k.clone(), p]).unwrap_or(Basic::zero()), mul(&[k.clone(), q]).unwrap_or(Basic::zero()), r, s]
            }));
        }
        let (n, d) = as_numer_denom(u)?;
        if poly_degree(&n, x)?.is_some_and(|k| k <= 1) && poly_degree(&d, x)? == Some(1) {
            return Ok(Some([coeff(&n, x, 0)?, coeff(&n, x, 1)?, coeff(&d, x, 0)?, coeff(&d, x, 1)?]));
        }
        return Ok(None);
    }
    if u.is_add() {
        let free: Vec<Basic> = u.args().iter().filter(|t| is_free(t, x)).cloned().collect();
        if !free.is_empty() {
            let k = add(&free)?;
            let rest: Vec<Basic> = u.args().iter().filter(|t| !is_free(t, x)).cloned().collect();
            let Some([p, q, r, s]) = linears_parts(&add(&rest)?, x)? else { return Ok(None) };
            return Ok(Some([add(&[p, mul(&[k.clone(), r.clone()])?])?, add(&[q, mul(&[k, s.clone()])?])?, r, s]));
        }
        return Ok(None);
    }
    if u.is_pow() && u.args()[1] == Basic::negative_one() {
        return Ok(linears_parts(&u.args()[0], x)?.map(|[p, q, r, s]| [r, s, p, q]));
    }
    Ok(None)
}

/// `QuotientOfLinearsQ[u, x]`: `u` is `(a + b*x)/(c + d*x)` with `b`, `d` not 0.
pub fn quotient_of_linears_q(a: &[Basic]) -> R<Basic> {
    let x = &a[1];
    for u in items(&a[0]) {
        match linears_parts(&u, x)? {
            Some([_, b, _, d]) if !is_zero(&b)? && !is_zero(&d)? => {}
            _ => return Ok(fls()),
        }
    }
    Ok(tru())
}

/// `QuotientOfLinearsParts[u, x]`, as a list.
pub fn quotient_of_linears_parts(a: &[Basic]) -> R<Basic> {
    match linears_parts(&a[0], &a[1])? {
        Some(p) => Ok(list(p.to_vec())),
        None => Ok(list(vec![a[0].clone(), Basic::zero(), Basic::one(), Basic::zero()])),
    }
}

/// `ExpandTrigToExp[u, x]` and `ExpandTrigToExp[u, v, x]`: `v` (times `u`)
/// with its trig and hyperbolic functions rewritten as exponentials
/// (sympy-extras-core's `rewrite(.., "exp")`), expanded.
pub fn expand_trig_to_exp(a: &[Basic]) -> R<Basic> {
    let (u, v, x) = if a.len() == 2 { (Basic::one(), a[0].clone(), a[1].clone()) } else { (a[0].clone(), a[1].clone(), a[2].clone()) };
    let hints = sympy_extras_core::core::rewriting::RewriteHints::default();
    let w = sympy_extras_core::core::rewriting::rewrite(&activate(&v)?, &[], "exp", &hints)?;
    let si = |t: &Basic| super::rubi_utils::simplify_integrand(&[mul(&[u.clone(), t.clone()])?, x.clone()]);
    let w = if w.is_add() { add(&w.args().iter().map(si).collect::<R<Vec<_>>>()?)? } else { si(&w)? };
    let free = super::rubi_utils::free_factors(&[w.clone(), x.clone()])?;
    let nonfree = super::rubi_utils::nonfree_factors(&[w, x.clone()])?;
    super::rubi_utils::expand_integrand(&[free, nonfree, x])
}

fn int_value(e: &Basic) -> Option<Int> {
    rational(e).filter(|r| r.is_int()).map(numer)
}

/// `PowerVariableDegree[u, m, c, x]`: `{n, c}` when every power of `c*x` in
/// `u` has a degree that is a multiple of `n`.
fn power_variable_degree(u: &Basic, m: Basic, c: Basic, x: &Basic) -> R<Option<(Basic, Basic)>> {
    if is_free(u, x) {
        return Ok(Some((m, c)));
    }
    if u.args().is_empty() || calculus_q(u) {
        return Ok(None);
    }
    if u.is_pow() {
        let q = div(&u.args()[0], x)?;
        if is_free(&q, x) {
            let e = &u.args()[1];
            if is_zero(&m)? || (m == *e && c == q) {
                return Ok(Some((e.clone(), q)));
            }
            if let (Some(a), Some(b)) = (int_value(e), int_value(&m)) {
                let g = sympy_extras_core::numbers::gcd(&a, &b);
                if g > Int::from(1) && c == q {
                    return Ok(Some((Basic::integer(g), c)));
                }
            }
            return Ok(None);
        }
    }
    let mut lst = (m, c);
    for v in u.args() {
        match power_variable_degree(v, lst.0, lst.1, x)? {
            Some(l) => lst = l,
            None => return Ok(None),
        }
    }
    Ok(Some(lst))
}

/// `PowerVariableSubst[u, m, x]`: `u` with `x^(n/m)` for each `(c*x)^n`.
fn power_variable_subst(u: &Basic, m: &Basic, x: &Basic) -> R<Basic> {
    if is_free(u, x) || u.args().is_empty() || calculus_q(u) {
        return Ok(u.clone());
    }
    if u.is_pow() && is_free(&div(&u.args()[0], x)?, x) {
        return Ok(pow(x, &div(&u.args()[1], m)?)?);
    }
    let args: Vec<Basic> = u.args().iter().map(|v| power_variable_subst(v, m, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `PowerVariableExpn[u, m, x]`: for `u` a function of `(c*x)^n`, the list
/// `{x^(m/n)*u', n, c}` with `x` for `(c*x)^n` in `u'`; else `False`.
pub fn power_variable_expn(a: &[Basic]) -> R<Basic> {
    let (u, m, x) = (&a[0], &a[1], &a[2]);
    if int_value(m).is_none() {
        return Ok(fls());
    }
    let Some((n, c)) = power_variable_degree(u, m.clone(), Basic::one(), x)? else { return Ok(fls()) };
    let v = mul(&[pow(x, &div(m, &n)?)?, power_variable_subst(u, &n, x)?])?;
    Ok(list(vec![v, n, c]))
}

/// `TryPureTanSubst[u, x]`: `u` is not `F[c*(a + b*G[v])]` for `F` an
/// inverse tangent or cotangent (circular or hyperbolic), `G` a tangent or
/// cotangent and `v` linear in `x`.
pub fn try_pure_tan_subst(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let head_is = |e: &Basic, fs: &[Function]| matches!(e.head(), Head::Function(f) if fs.contains(f));
    if !head_is(u, &[Function::Atan, Function::Acot, Function::Atanh, Function::Acoth]) || u.args().len() != 1 {
        return Ok(tru());
    }
    // c*(a + b*G[v]): strip the factors and then the terms free of x
    let mut w = u.args()[0].clone();
    if w.is_mul() {
        w = super::rubi_utils::nonfree_factors(&[w, x.clone()])?;
    }
    if w.is_add() {
        w = super::rubi_utils::nonfree_terms(&[w, x.clone()])?;
        if w.is_mul() {
            w = super::rubi_utils::nonfree_factors(&[w, x.clone()])?;
        }
    }
    let g = head_is(&w, &[Function::Tan, Function::Cot, Function::Tanh, Function::Coth]) && w.args().len() == 1;
    Ok(boolean(!(g && is_linear(&w.args()[0], x)?)))
}

/// `LeadFactor[u]` (the first factor of a product).
fn lead_factor(u: &Basic) -> Basic {
    if u.is_mul() { lead_factor(&u.args()[0]) } else { u.clone() }
}

/// `MinimumDegree[d1, d2]`.
fn minimum_degree(d1: &Basic, d2: &Basic) -> R<Basic> {
    match (rational(d1), rational(d2)) {
        (Some(p), Some(q)) => Ok(if p <= q { d1.clone() } else { d2.clone() }),
        (Some(_), None) => Ok(d1.clone()),
        (None, Some(_)) => Ok(d2.clone()),
        (None, None) => {
            let d = simplify_small(&sub(d1, d2)?)?;
            Ok(match rational(&d) {
                Some(r) if *r > Rat::from(0) => d2.clone(),
                _ => d1.clone(),
            })
        }
    }
}

/// `MonomialFactor[u, x]`: `{n, v}` with `u = x^n*v`.
fn monomial_factor(u: &Basic, x: &Basic) -> R<(Basic, Basic)> {
    let (zero, one) = (Basic::zero(), Basic::one());
    if u.args().is_empty() {
        return Ok(if u == x { (one.clone(), one) } else { (zero, u.clone()) });
    }
    if u.is_pow() {
        let (b, e) = (&u.args()[0], &u.args()[1]);
        if int_value(e).is_some() {
            let (n, v) = monomial_factor(b, x)?;
            return Ok((mul(&[n, e.clone()])?, pow(&v, e)?));
        }
        return Ok(if b == x && is_free(e, x) { (e.clone(), one) } else { (zero, u.clone()) });
    }
    if u.is_mul() {
        let (mut n, mut v) = (zero, Vec::new());
        for f in u.args() {
            let (k, w) = monomial_factor(f, x)?;
            n = add(&[n, k])?;
            v.push(w);
        }
        return Ok((n, mul(&v)?));
    }
    if u.is_add() {
        let parts: Vec<(Basic, Basic)> = u.args().iter().map(|t| monomial_factor(t, x)).collect::<R<_>>()?;
        let mut deg = parts[0].0.clone();
        for (k, _) in &parts[1..] {
            deg = minimum_degree(&deg, k)?;
        }
        if is_zero(&deg)? || rational(&deg).is_some_and(|r| *r < Rat::from(0)) {
            return Ok((zero, u.clone()));
        }
        let ts: Vec<Basic> = parts.iter().map(|(k, w)| Ok(mul(&[pow(x, &sub(k, &deg)?)?, w.clone()])?)).collect::<R<_>>()?;
        return Ok((deg, add(&ts)?));
    }
    Ok((zero, u.clone()))
}

/// `DivideDegreesOfFactors[u, n]`.
fn divide_degrees_of_factors(u: &Basic, n: &Basic) -> R<Basic> {
    let one = |f: &Basic| -> R<Basic> {
        let (b, d) = if f.is_pow() { (f.args()[0].clone(), f.args()[1].clone()) } else { (f.clone(), Basic::one()) };
        Ok(pow(&b, &div(&d, n)?)?)
    };
    if u.is_mul() {
        return Ok(mul(&u.args().iter().map(one).collect::<R<Vec<_>>>()?)?);
    }
    one(u)
}

/// The `{a, b}` of `FunctionOfLinear[u, a, b, x, flag]`: `None` for
/// `False`, `Some(None)` for `{False, False}`.
type LinearState = Option<(Basic, Basic)>;

fn function_of_linear_aux(u: &Basic, st: LinearState, x: &Basic, flag: bool) -> R<Option<LinearState>> {
    if is_free(u, x) {
        return Ok(Some(st));
    }
    if calculus_q(u) {
        return Ok(None);
    }
    if is_linear(u, x)? {
        let (c0, c1) = (coeff(u, x, 0)?, coeff(u, x, 1)?);
        let Some((a, b)) = st else { return Ok(Some(Some((c0, c1)))) };
        // CommonFactors[{b, c1}]: their sympy-extras-core gcd and b over it
        let g = show_consts(&sympy_extras_core::polys::polytools::gcd_expr(&hide_consts(&b)?, &hide_consts(&c1)?, &[])?)?;
        let b_rest = div(&b, &g)?;
        if is_zero(&c0)? && !flag {
            return Ok(Some(Some((Basic::zero(), g))));
        }
        if is_zero(&sub(&mul(&[b, c0])?, &mul(&[a.clone(), c1])?)?)? {
            return Ok(Some(Some((div(&a, &b_rest)?, g))));
        }
        return Ok(Some(Some((Basic::zero(), Basic::one()))));
    }
    if u.is_pow() && is_free(&u.args()[0], x) {
        return function_of_linear_aux(&mul(&[log_of(&u.args()[0])?, u.args()[1].clone()])?, st, x, false);
    }
    if u.is_mul() && !is_zero(&monomial_factor(u, x)?.0)? {
        return Ok(None);
    }
    let mut st = st;
    for v in u.args() {
        match function_of_linear_aux(v, st, x, u.is_add())? {
            Some(s) => st = s,
            None => return Ok(None),
        }
    }
    Ok(Some(st))
}

/// `FunctionOfLinearSubst[u, a, b, x]`.
fn function_of_linear_subst(u: &Basic, a: &Basic, b: &Basic, x: &Basic) -> R<Basic> {
    if is_free(u, x) {
        return Ok(u.clone());
    }
    if is_linear(u, x)? {
        let c1 = coeff(u, x, 1)?;
        let t = if c1 == *b { Basic::one() } else { div(&c1, b)? };
        return Ok(add(&[coeff(u, x, 0)?, mul(&[int(-1), a.clone(), t.clone()])?, mul(&[t, x.clone()])?])?);
    }
    if u.is_pow() && is_free(&u.args()[0], x) {
        let e = function_of_linear_subst(&mul(&[log_of(&u.args()[0])?, u.args()[1].clone()])?, a, b, x)?;
        return Ok(pow(&super::base::e_(), &simplify_small(&e)?)?);
    }
    if u.is_mul() {
        let (n, v) = monomial_factor(u, x)?;
        if !is_zero(&n)? {
            let neg = rational(&lead_factor(&v)).is_some_and(|r| *r < Rat::from(0));
            let w = if neg { mul(&[int(-1), v])? } else { v };
            let s = pow(&function_of_linear_subst(&mul(&[divide_degrees_of_factors(&w, &n)?, x.clone()])?, a, b, x)?, &n)?;
            return Ok(if neg { mul(&[int(-1), s])? } else { s });
        }
    }
    let args: Vec<Basic> = u.args().iter().map(|v| function_of_linear_subst(v, a, b, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `FunctionOfLinear[u, x]`: for `u` a function of some linear `a + b*x`,
/// `{f(x), a, b}` with `u = f(a + b*x)`; else `False`.
pub fn function_of_linear(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let Some(Some((p, q))) = function_of_linear_aux(u, None, x, false)? else { return Ok(fls()) };
    if is_zero(&p)? && q == Basic::one() {
        return Ok(fls());
    }
    Ok(list(vec![function_of_linear_subst(u, &p, &q, x)?, p, q]))
}

/// `InverseFunctionOfLinear[u, x]`: the first subexpression `g[a + b*x]` of
/// `u` with `g` an inverse function; else `False`.
pub fn inverse_function_of_linear(a: &[Basic]) -> R<Basic> {
    fn find(u: &Basic, x: &Basic) -> R<Option<Basic>> {
        if u.args().is_empty() || calculus_q(u) || is_free(u, x) {
            return Ok(None);
        }
        if is_inverse_function(u) && is_linear(&u.args()[0], x)? {
            return Ok(Some(u.clone()));
        }
        for v in u.args() {
            if let Some(w) = find(v, x)? {
                return Ok(Some(w));
            }
        }
        Ok(None)
    }
    Ok(find(&a[0], &a[1])?.unwrap_or_else(fls))
}

/// `FractionalPowerQ[u]`: a power with a fractional exponent.
fn is_fractional_power(u: &Basic) -> bool {
    u.is_pow() && rational(&u.args()[1]).is_some_and(|r| !r.is_int())
}

/// `FractionalPowerOfLinear[u, n, v, x]`: `{n, a + b*x}` for the powers
/// `(a + b*x)^(m/n)` of `u` (one linear base; `n` the lcm of the
/// denominators).
fn fractional_power_of_linear(u: &Basic, n: Int, v: Option<Basic>, x: &Basic) -> R<Option<(Int, Option<Basic>)>> {
    if u.args().is_empty() || is_free(u, x) {
        return Ok(Some((n, v)));
    }
    if calculus_q(u) {
        return Ok(None);
    }
    if is_fractional_power(u) && is_linear(&u.args()[0], x)? {
        let same = match &v {
            None => true,
            Some(w) => is_zero(&sub(&u.args()[0], w)?)?,
        };
        if same {
            let d = denom(rational(&u.args()[1]).expect("fractional"));
            return Ok(Some((int_lcm(&d, &n), Some(u.args()[0].clone()))));
        }
    }
    let mut lst = (n, v);
    for w in u.args() {
        match fractional_power_of_linear(w, lst.0, lst.1, x)? {
            Some(l) => lst = l,
            None => return Ok(None),
        }
    }
    Ok(Some(lst))
}

/// `SubstForFractionalPower[u, v, n, w, x]`: `u` with `x^(n*m)` for `v^m`
/// and `w` for `x`.
fn subst_for_fractional_power(u: &Basic, v: &Basic, n: &Basic, w: &Basic, x: &Basic) -> R<Basic> {
    if u.args().is_empty() {
        return Ok(if u == x { w.clone() } else { u.clone() });
    }
    if is_fractional_power(u) && is_zero(&sub(&u.args()[0], v)?)? {
        return Ok(pow(x, &mul(&[n.clone(), u.args()[1].clone()])?)?);
    }
    let args: Vec<Basic> = u.args().iter().map(|t| subst_for_fractional_power(t, v, n, w, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `SubstForFractionalPowerOfLinear[u, x]`: for `u` with powers
/// `(a + b*x)^(m/n)`, `{v, n, a + b*x, 1/b}` where `v` is `u` with `x^m` for
/// them, `-a/b + x^n/b` for `x`, times `x^(n-1)` (its factors free of `x`
/// moved to the last item); else `False`.
pub fn subst_for_fractional_power_of_linear(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let Some((n, Some(lin))) = fractional_power_of_linear(u, Int::from(1), None, x)? else { return Ok(fls()) };
    let nb = Basic::integer(n);
    let (c0, c1) = (coeff(&lin, x, 0)?, coeff(&lin, x, 1)?);
    let w = add(&[mul(&[int(-1), div(&c0, &c1)?])?, div(&pow(x, &nb)?, &c1)?])?;
    let s = subst_for_fractional_power(u, &lin, &nb, &w, x)?;
    let tmp = simplify_small(&mul(&[pow(x, &sub(&nb, &Basic::one())?)?, s])?)?;
    let nonfree = super::rubi_utils::nonfree_factors(&[tmp.clone(), x.clone()])?;
    let free = super::rubi_utils::free_factors(&[tmp, x.clone()])?;
    Ok(list(vec![nonfree, nb, lin, div(&free, &c1)?]))
}

/// `FractionalPowerOfQuotientOfLinears[u, n, v, x]`: `{n, (a+b*x)/(c+d*x)}`
/// for the powers `((a + b*x)/(c + d*x))^(m/n)` of `u` (one base).
fn fractional_power_of_quotient(u: &Basic, n: Int, v: Option<Basic>, x: &Basic) -> R<Option<(Int, Option<Basic>)>> {
    if u.args().is_empty() || is_free(u, x) {
        return Ok(Some((n, v)));
    }
    if calculus_q(u) {
        return Ok(None);
    }
    if is_fractional_power(u) {
        let b = &u.args()[0];
        let quotient = truth(&quotient_of_linears_q(&[b.clone(), x.clone()])?) && !is_linear(b, x)?;
        let same = match &v {
            None => true,
            Some(w) => is_zero(&sub(b, w)?)?,
        };
        if quotient && same {
            let d = denom(rational(&u.args()[1]).expect("fractional"));
            return Ok(Some((int_lcm(&d, &n), Some(b.clone()))));
        }
    }
    let mut lst = (n, v);
    for w in u.args() {
        match fractional_power_of_quotient(w, lst.0, lst.1, x)? {
            Some(l) => lst = l,
            None => return Ok(None),
        }
    }
    Ok(Some(lst))
}

/// `SubstForFractionalPowerOfQuotientOfLinears[u, x]`: for `u` with powers
/// `((a + b*x)/(c + d*x))^(m/n)`, `{v, n, (a + b*x)/(c + d*x), b*c - a*d}`
/// for the substitution `x -> (-a + c*x^n)/(b - d*x^n)`; else `False`.
pub fn subst_for_fractional_power_of_quotient_of_linears(a: &[Basic]) -> R<Basic> {
    let (u, x) = (&a[0], &a[1]);
    let Some((n, Some(tmp))) = fractional_power_of_quotient(u, Int::from(1), None, x)? else { return Ok(fls()) };
    let Some([p, q, r, s]) = linears_parts(&tmp, x)? else { return Ok(fls()) };
    if is_zero(&s)? {
        return Ok(fls());
    }
    let nb = Basic::integer(n);
    let xn = pow(x, &nb)?;
    let den = sub(&q, &mul(&[s.clone(), xn.clone()])?)?;
    let w = div(&add(&[mul(&[int(-1), p.clone()])?, mul(&[r.clone(), xn])?])?, &den)?;
    let body = mul(&[pow(x, &sub(&nb, &Basic::one())?)?, subst_for_fractional_power(u, &tmp, &nb, &w, x)?, pow(&den, &int(-2))?])?;
    let lst = simplify_small(&body)?;
    let nonfree = super::rubi_utils::nonfree_factors(&[lst.clone(), x.clone()])?;
    let free = super::rubi_utils::free_factors(&[lst, x.clone()])?;
    let det = sub(&mul(&[q, r])?, &mul(&[p, s])?)?;
    Ok(list(vec![nonfree, nb, tmp, mul(&[free, det])?]))
}

fn subst_for_fractional_power_aux_q(u: &Basic, v: &Basic, x: &Basic) -> R<bool> {
    if u.args().is_empty() {
        return Ok(false);
    }
    if is_fractional_power(u) && is_zero(&sub(&u.args()[0], v)?)? {
        return Ok(true);
    }
    for w in u.args() {
        if subst_for_fractional_power_aux_q(w, v, x)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn subst_for_fractional_power_test(u: &Basic, v: &Basic, x: &Basic) -> R<bool> {
    if u.args().is_empty() || is_free(u, x) {
        return Ok(true);
    }
    if is_fractional_power(u) {
        return subst_for_fractional_power_aux_q(u, v, x);
    }
    for w in u.args() {
        if !subst_for_fractional_power_test(w, v, x)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `SubstForFractionalPowerQ[u, v, x]`: the substitution `x = v^(1/n)`
/// does not complicate the algebraic subexpressions of `u`.
pub fn subst_for_fractional_power_q(a: &[Basic]) -> R<Basic> {
    Ok(boolean(subst_for_fractional_power_test(&a[0], &a[1], &a[2])?))
}

/// `InverseFunction[f][x]` for the inverse functions `f` of the rules.
fn inverse_function_of(f: Function, x: &Basic) -> R<Basic> {
    use Function as F;
    let g = match f {
        F::Log => return Ok(pow(&super::base::e_(), x)?),
        F::Asin => F::Sin,
        F::Acos => F::Cos,
        F::Atan => F::Tan,
        F::Acot => F::Cot,
        F::Asec => F::Sec,
        F::Acsc => F::Csc,
        F::Asinh => F::Sinh,
        F::Acosh => F::Cosh,
        F::Atanh => F::Tanh,
        F::Acoth => F::Coth,
        F::Asech => F::Sech,
        F::Acsch => F::Csch,
        other => return Err(RubiError::Type(format!("no inverse of {other:?}"))),
    };
    Ok(sympy_extras_core::functions::apply_function(g, std::slice::from_ref(x))?)
}

fn subst_for_inverse_aux(u: &Basic, v: &Basic, w: &Basic, x: &Basic) -> R<Basic> {
    if u.args().is_empty() {
        return Ok(if u == x { w.clone() } else { u.clone() });
    }
    let same_head = matches!((u.head(), v.head()), (Head::Function(f), Head::Function(g)) if f == g);
    if same_head && !u.args().is_empty() && is_zero(&sub(&u.args()[0], &v.args()[0])?)? {
        return Ok(x.clone());
    }
    let args: Vec<Basic> = u.args().iter().map(|t| subst_for_inverse_aux(t, v, w, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `SubstForInverseFunction[u, v, x]`: `u` with `x` for `v = g[a + b*x]` and
/// `(-a + h[x])/b` for `x` (`h` the inverse of `g`); with four arguments
/// `SubstForInverseFunction[u, v, w, x]`, `w` for `x`.
pub fn subst_for_inverse_function(a: &[Basic]) -> R<Basic> {
    if a.len() == 4 {
        return subst_for_inverse_aux(&a[0], &a[1], &a[2], &a[3]);
    }
    let (u, v, x) = (&a[0], &a[1], &a[2]);
    let Head::Function(f) = v.head() else { return Err(RubiError::Type(format!("SubstForInverseFunction of {v:?}"))) };
    let arg = &v.args()[0];
    let w = div(&sub(&inverse_function_of(*f, x)?, &coeff(arg, x, 0)?)?, &coeff(arg, x, 1)?)?;
    subst_for_inverse_aux(u, v, &w, x)
}

/// `FunctionOfSquareRootOfQuadratic[u, v, x]`: the quadratic under the
/// square roots of `u` (one), or `None` for `False`.
fn sqrt_quadratic_base(u: &Basic, v: Option<Basic>, x: &Basic) -> R<Option<Option<Basic>>> {
    if u.args().is_empty() || is_free(u, x) {
        return Ok(Some(v));
    }
    if u.is_pow() && is_free(&u.args()[1], x) {
        let half_power = rational(&u.args()[1]).is_some_and(|r| !r.is_int() && denom(r) == Int::from(2));
        if half_power && poly_degree(&u.args()[0], x)? == Some(2) {
            return Ok(match &v {
                Some(w) if *w != u.args()[0] => None,
                _ => Some(Some(u.args()[0].clone())),
            });
        }
        return sqrt_quadratic_base(&u.args()[0], v, x);
    }
    if u.is_mul() || u.is_add() {
        let mut v = v;
        for w in u.args() {
            match sqrt_quadratic_base(w, v, x)? {
                Some(s) => v = s,
                None => return Ok(None),
            }
        }
        return Ok(Some(v));
    }
    Ok(None)
}

/// `SquareRootOfQuadraticSubst[u, vv, xx, x]`: `u` with `vv^m` for the
/// powers `q^(m/2)` of the quadratic `q`, and `xx` for `x`.
fn sqrt_quadratic_subst(u: &Basic, vv: &Basic, xx: &Basic, x: &Basic) -> R<Basic> {
    if u.args().is_empty() || is_free(u, x) {
        return Ok(if u == x { xx.clone() } else { u.clone() });
    }
    if u.is_pow() && is_free(&u.args()[1], x) {
        if let Some(r) = rational(&u.args()[1]).filter(|r| !r.is_int() && denom(r) == Int::from(2)) {
            if poly_degree(&u.args()[0], x)? == Some(2) {
                return Ok(pow(vv, &Basic::integer(numer(r)))?);
            }
        }
        return Ok(pow(&sqrt_quadratic_subst(&u.args()[0], vv, xx, x)?, &u.args()[1])?);
    }
    let args: Vec<Basic> = u.args().iter().map(|t| sqrt_quadratic_subst(t, vv, xx, x)).collect::<R<_>>()?;
    Ok(sympy_extras_core::core::function::rebuild_evaluated(u, args)?)
}

/// `FunctionOfSquareRootOfQuadratic[u, x]`: for `u` a function of
/// `Sqrt[a + b*x + c*x^2]`, `{v, s, k}` for Euler's substitution `k`
/// (1, 2 or 3) with `s` the new variable; else `False`.
pub fn function_of_square_root_of_quadratic(a: &[Basic]) -> R<Basic> {
    use crate::rule::pat::{dot, lit, opt, plus, power, times};
    let pint = crate::rule::pat::int;
    let (u, x) = (&a[0], &a[1]);
    // x^m*(a + b*x^n)^p is integrated otherwise
    let xp = x.clone();
    let p = move || {
        times(vec![
            power(lit(xp.clone()), opt("m", pint(1))),
            power(plus(vec![dot("a"), times(vec![opt("b", pint(1)), power(lit(xp.clone()), opt("n", pint(1)))])]), dot("p")),
        ])
    };
    let binomial = match_q(u, p, |b| Ok(["a", "b", "m", "n", "p"].iter().all(|v| b.get(v).is_ok_and(|e| is_free(&e, x)))))?;
    if truth(&binomial) {
        return Ok(fls());
    }
    let Some(Some(tmp)) = sqrt_quadratic_base(u, None, x)? else { return Ok(fls()) };
    let (a0, b0, c0) = (coeff(&tmp, x, 0)?, coeff(&tmp, x, 1)?, coeff(&tmp, x, 2)?);
    let disc = sub(&pow(&b0, &int(2))?, &mul(&[int(4), a0.clone(), c0.clone()])?)?;
    if (is_zero(&a0)? && is_zero(&b0)?) || is_zero(&disc)? {
        return Ok(fls());
    }
    let x2 = pow(x, &int(2))?;
    let root = pow(&tmp, &super::base::half())?;
    let neg = |e: &Basic| mul(&[int(-1), e.clone()]);
    if is_pos(&c0)? {
        let s = rt(&[c0.clone(), int(2)])?;
        let q = add(&[mul(&[a0.clone(), s.clone()])?, mul(&[b0.clone(), x.clone()])?, mul(&[s.clone(), x2.clone()])?])?;
        let r = add(&[b0.clone(), mul(&[int(2), s.clone(), x.clone()])?])?;
        let body = sqrt_quadratic_subst(u, &div(&q, &r)?, &div(&add(&[neg(&a0)?, x2.clone()])?, &r)?, x)?;
        let v = simplify_small(&div(&mul(&[body, q])?, &pow(&r, &int(2))?)?)?;
        return Ok(list(vec![v, simplify_small(&add(&[mul(&[s, x.clone()])?, root])?)?, int(2)]));
    }
    if is_pos(&a0)? {
        let s = rt(&[a0.clone(), int(2)])?;
        let q = add(&[mul(&[c0.clone(), s.clone()])?, neg(&mul(&[b0.clone(), x.clone()])?)?, mul(&[s.clone(), x2.clone()])?])?;
        let r = sub(&c0, &x2)?;
        let body = sqrt_quadratic_subst(u, &div(&q, &r)?, &div(&add(&[neg(&b0)?, mul(&[int(2), s.clone(), x.clone()])?])?, &r)?, x)?;
        let v = simplify_small(&div(&mul(&[body, q])?, &pow(&r, &int(2))?)?)?;
        return Ok(list(vec![v, simplify_small(&div(&add(&[neg(&s)?, root])?, x)?)?, int(1)]));
    }
    let s = rt(&[disc, int(2)])?;
    let r = sub(&c0, &x2)?;
    let vv = div(&neg(&mul(&[s.clone(), x.clone()])?)?, &r)?;
    let xx_num = add(&[mul(&[b0.clone(), c0.clone()])?, mul(&[c0.clone(), s.clone()])?, mul(&[add(&[neg(&b0)?, s.clone()])?, x2])?])?;
    let xx = neg(&div(&xx_num, &mul(&[int(2), c0.clone(), r.clone()])?)?)?;
    let body = sqrt_quadratic_subst(u, &vv, &xx, x)?;
    let v = simplify_small(&div(&mul(&[neg(&s)?, body, x.clone()])?, &pow(&r, &int(2))?)?)?;
    let new = simplify_small(&div(&mul(&[int(2), c0.clone(), root])?, &add(&[b0, neg(&s)?, mul(&[int(2), c0, x.clone()])?])?)?)?;
    Ok(list(vec![v, new, int(3)]))
}


/// Double-precision complex values of expressions (for the quick zero
/// tests of `numerically_nonzero`).
mod fast {
    use sympy_extras_core::core::basic::{Basic, Function, Head};

    #[derive(Clone, Copy)]
    struct C(f64, f64);

    impl C {
        fn add(self, o: C) -> C {
            C(self.0 + o.0, self.1 + o.1)
        }
        fn mul(self, o: C) -> C {
            C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
        }
        fn div(self, o: C) -> C {
            let d = o.0 * o.0 + o.1 * o.1;
            C((self.0 * o.0 + self.1 * o.1) / d, (self.1 * o.0 - self.0 * o.1) / d)
        }
        fn abs(self) -> f64 {
            self.0.hypot(self.1)
        }
        fn exp(self) -> C {
            let r = self.0.exp();
            C(r * self.1.cos(), r * self.1.sin())
        }
        /// The principal logarithm.
        fn ln(self) -> C {
            C(self.abs().ln(), self.1.atan2(self.0))
        }
        fn sin(self) -> C {
            C(self.0.sin() * self.1.cosh(), self.0.cos() * self.1.sinh())
        }
        fn cos(self) -> C {
            C(self.0.cos() * self.1.cosh(), -self.0.sin() * self.1.sinh())
        }
        fn sinh(self) -> C {
            C(self.0.sinh() * self.1.cos(), self.0.cosh() * self.1.sin())
        }
        fn cosh(self) -> C {
            C(self.0.cosh() * self.1.cos(), self.0.sinh() * self.1.sin())
        }
    }

    const ONE: C = C(1.0, 0.0);

    /// The value of `e` and the largest magnitude met in its sums (the
    /// scale of the rounding errors); `None` for what is not evaluated here.
    fn eval(e: &Basic, values: &[(Basic, Basic)], scale: &mut f64) -> Option<C> {
        if let Some(r) = e.as_rational() {
            return Some(C(r.to_f64().value(), 0.0));
        }
        if *e == Basic::pi() {
            return Some(C(std::f64::consts::PI, 0.0));
        }
        if *e == Basic::e() {
            return Some(C(std::f64::consts::E, 0.0));
        }
        if *e == Basic::imaginary_unit() {
            return Some(C(0.0, 1.0));
        }
        if let Head::Symbol(_) = e.head() {
            let (_, v) = values.iter().find(|(s, _)| s == e)?;
            return eval(v, values, scale);
        }
        let args = e.args();
        let v = match e.head() {
            Head::Add => {
                let mut total = C(0.0, 0.0);
                for a in args {
                    let t = eval(a, values, scale)?;
                    *scale = scale.max(t.abs());
                    total = total.add(t);
                }
                total
            }
            Head::Mul => {
                let mut total = ONE;
                for a in args {
                    total = total.mul(eval(a, values, scale)?);
                }
                total
            }
            Head::Pow => {
                let b = eval(&args[0], values, scale)?;
                if let Some(n) = args[1].as_rational().filter(|r| r.is_int()) {
                    let n: i64 = n.to_f64().value() as i64;
                    if n.abs() <= 64 {
                        let mut p = ONE;
                        for _ in 0..n.abs() {
                            p = p.mul(b);
                        }
                        return Some(if n < 0 { ONE.div(p) } else { p });
                    }
                }
                let x = eval(&args[1], values, scale)?;
                if b.abs() == 0.0 {
                    return None;
                }
                x.mul(b.ln()).exp()
            }
            Head::Function(f) if args.len() == 1 => {
                let z = eval(&args[0], values, scale)?;
                match f {
                    Function::Exp => z.exp(),
                    Function::Log => {
                        if z.abs() == 0.0 {
                            return None;
                        }
                        z.ln()
                    }
                    Function::Sin => z.sin(),
                    Function::Cos => z.cos(),
                    Function::Tan => z.sin().div(z.cos()),
                    Function::Cot => z.cos().div(z.sin()),
                    Function::Sec => ONE.div(z.cos()),
                    Function::Csc => ONE.div(z.sin()),
                    Function::Sinh => z.sinh(),
                    Function::Cosh => z.cosh(),
                    Function::Tanh => z.sinh().div(z.cosh()),
                    Function::Coth => z.cosh().div(z.sinh()),
                    Function::Sech => ONE.div(z.cosh()),
                    Function::Csch => ONE.div(z.sinh()),
                    _ => return None,
                }
            }
            _ => return None,
        };
        Some(v)
    }

    /// `u` at `values` is far from zero in double precision: its magnitude
    /// is above `1e-6` of the largest term of its sums (rounding errors
    /// are ~1e-16 of those) and finite.
    pub(super) fn clearly_nonzero(u: &Basic, values: &[(Basic, Basic)]) -> bool {
        let mut scale: f64 = 0.0;
        match eval(u, values, &mut scale) {
            Some(v) if v.0.is_finite() && v.1.is_finite() => {
                let m = v.abs();
                m > 1e-6 * scale.max(1.0) && m > 1e-9
            }
            _ => false,
        }
    }
}
