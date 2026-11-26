//! The building blocks of the generated code: constants, arithmetic, truth
//! values, lists. These are not Rubi utility functions (the codegen emits them
//! directly for Mathematica's `Plus`, `Times`, `Power`, `List`, `And`, ...).

use std::str::FromStr;

use sympy_extras_core::core::add::add;
use sympy_extras_core::core::basic::{Basic, Head};
use sympy_extras_core::core::logic;
use sympy_extras_core::core::mul::mul;
use sympy_extras_core::core::power::pow;
use sympy_extras_core::numbers::Int;

use crate::error::{RubiError, R};
use crate::expr::{apply_undefined, build, sym};

pub fn int(n: i64) -> Basic {
    Basic::int(n)
}

/// An integer too large for an `i64`.
pub fn big(digits: &str) -> Basic {
    Basic::integer(Int::from_str(digits).expect("integer literal"))
}

pub fn half() -> Basic {
    Basic::half()
}

pub fn e_() -> Basic {
    Basic::e()
}

pub fn pi() -> Basic {
    Basic::pi()
}

pub fn i_() -> Basic {
    Basic::imaginary_unit()
}

pub fn infinity() -> Basic {
    Basic::atom(Head::Infinity)
}

pub fn complex_infinity() -> Basic {
    Basic::atom(Head::ComplexInfinity)
}

pub fn euler_gamma() -> Basic {
    Basic::atom(Head::EulerGamma)
}

pub fn tru() -> Basic {
    logic::true_()
}

pub fn fls() -> Basic {
    logic::false_()
}

/// Mathematica's `Null`.
pub fn null() -> Basic {
    sym("Null")
}

pub fn boolean(b: bool) -> Basic {
    logic::boolean(b)
}

/// Mathematica's `TrueQ`: only `True` is true.
pub fn truth(e: &Basic) -> bool {
    matches!(e.head(), Head::BooleanTrue)
}

/// `List[items...]`.
pub fn list(items: Vec<Basic>) -> Basic {
    Basic::new(Head::Tuple, items)
}

/// The items of a list (a non-list is a list of itself).
pub fn items(e: &Basic) -> Vec<Basic> {
    match e.head() {
        Head::Tuple => e.args().to_vec(),
        _ => vec![e.clone()],
    }
}

pub fn is_list(e: &Basic) -> bool {
    matches!(e.head(), Head::Tuple)
}

/// A string literal (carried as a symbol).
pub fn string(s: &str) -> Basic {
    sym(s)
}

/// `Complex[re, im]`.
pub fn complex(re: Basic, im: Basic) -> R<Basic> {
    Ok(add(&[re, mul(&[im, i_()])?])?)
}

/// The inert (lowercase) trig function `name` applied to `args`.
pub fn inert(name: &str, args: Vec<Basic>) -> Basic {
    apply_undefined(name, args)
}

/// `F[args]` for a pattern variable `F` bound to a head (by its name).
pub fn apply_head(head: &Basic, args: Vec<Basic>) -> R<Basic> {
    match head.head() {
        Head::Symbol(s) => build(&s.name, args),
        _ => Err(RubiError::Type(format!("not a head: {head:?}"))),
    }
}

/// The integration variable of the rules.
pub fn x() -> Basic {
    sym("x")
}

pub fn plus(a: &[Basic]) -> R<Basic> {
    Ok(add(a)?)
}

pub fn times(a: &[Basic]) -> R<Basic> {
    Ok(mul(a)?)
}

pub fn power(b: &Basic, e: &Basic) -> R<Basic> {
    Ok(pow(b, e)?)
}

/// The rational `p/q` of two integer literals.
pub fn rat(p: Basic, q: Basic) -> R<Basic> {
    Ok(sympy_extras_core::core::mul::div(&p, &q)?)
}

/// `Err` unless `a` has `n` arguments (a call Mathematica would leave
/// unevaluated).
pub fn arity(a: &[Basic], n: usize, name: &str) -> R<()> {
    if a.len() == n {
        Ok(())
    } else {
        Err(RubiError::Type(format!("{name} with {} arguments", a.len())))
    }
}

/// `ReplaceAll[u, {a -> b, ...}]`: the rules applied simultaneously and
/// structurally (Mathematica's `/.`), the result evaluated.
pub fn replace_all(u: &Basic, rules: Vec<(Basic, Basic)>) -> R<Basic> {
    let map: std::collections::HashMap<Basic, Basic> = rules.into_iter().collect();
    Ok(sympy_extras_core::core::function::xreplace_evaluated(u, &map)?)
}

/// `MatchQ[u, pattern /; cond]`: whether some match of `pattern` (built by
/// `pattern`, its variables local to the `MatchQ`) against `u` satisfies
/// `cond`.
pub fn match_q(
    u: &Basic,
    pattern: impl Fn() -> omnimatch::Expr,
    cond: impl Fn(&crate::rule::Binds) -> R<bool>,
) -> R<Basic> {
    let Ok(subject) = crate::expr::to_expr(u) else { return Ok(fls()) };
    Ok(boolean(first_match(&subject, pattern(), cond).is_some()))
}

/// The bindings of the first match of `pattern` against `subject` that
/// satisfies `cond` (a condition that fails with an error is false).
pub fn first_match(
    subject: &omnimatch::Expr,
    pattern: omnimatch::Expr,
    cond: impl Fn(&crate::rule::Binds) -> R<bool>,
) -> Option<crate::rule::Binds> {
    let pattern = omnimatch::Pattern::new(pattern);
    let mut found = None;
    let _ = omnimatch::for_each_match(subject, &pattern, &mut |subst| {
        let mut binds = crate::rule::Binds::default();
        for (name, value) in subst.iter() {
            match crate::expr::from_replacement(value) {
                Ok(v) => {
                    binds.0.insert(name.clone(), v);
                }
                Err(_) => return std::ops::ControlFlow::Continue(()),
            }
        }
        if cond(&binds).unwrap_or(false) {
            found = Some(binds);
            std::ops::ControlFlow::Break(())
        } else {
            std::ops::ControlFlow::Continue(())
        }
    });
    found
}

/// `Sum[f[k], {k, lo, hi}]` over integer bounds.
pub fn sum_over(lo: &Basic, hi: &Basic, f: impl Fn(Basic) -> R<Basic>) -> R<Basic> {
    let bound = |e: &Basic| -> R<i64> {
        match e.head() {
            Head::Rational { value, .. } if value.is_int() => sympy_extras_core::numbers::numer(value)
                .to_string()
                .parse::<i64>()
                .map_err(|_| RubiError::Type("Sum bound too large".into())),
            _ => Err(RubiError::Type(format!("Sum over a non-integer bound {e:?}"))),
        }
    };
    let (lo, hi) = (bound(lo)?, bound(hi)?);
    if hi - lo > 10_000 {
        return Err(RubiError::Type("Sum of too many terms".into()));
    }
    let terms: Vec<Basic> = (lo..=hi).map(|k| f(Basic::int(k))).collect::<R<_>>()?;
    Ok(add(&terms)?)
}
