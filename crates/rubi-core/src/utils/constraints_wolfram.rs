//! Mathematica's standard predicates as Rubi uses them (`FreeQ`, `IntegerQ`, `MemberQ`, the comparisons, ...); the Python port's `utils/constraints_wolfram.py`.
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
use super::constraints_rubi::*;
use super::rubi_utils::*;
use super::utility_functions::*;

/// `FreeQ[u, x]`: no subexpression of `u` (or of any element of a list `u`)
/// is `x` (or an element of a list `x`).
pub fn free_q(a: &[Basic]) -> R<Basic> {
    b(is_free(&a[0], &a[1]))
}

/// `AtomQ[u]`.
pub fn atom_q(a: &[Basic]) -> R<Basic> {
    b(a[0].args().is_empty() && !is_list(&a[0]))
}

/// `SymbolQ` (the head test `x_Symbol`).
pub fn symbol_q(a: &[Basic]) -> R<Basic> {
    b(matches!(a[0].head(), Head::Symbol(_)))
}

/// `TrueQ[u]`.
pub fn true_q(a: &[Basic]) -> R<Basic> {
    b(truth(&a[0]))
}

/// `FalseQ[u]`.
pub fn false_q(a: &[Basic]) -> R<Basic> {
    b(matches!(a[0].head(), Head::BooleanFalse))
}

/// `ListQ[u]`.
pub fn list_q(a: &[Basic]) -> R<Basic> {
    b(is_list(&a[0]))
}

/// `IntegerQ[u]` (an explicit integer; on a list, every element).
pub fn integer_q(a: &[Basic]) -> R<Basic> {
    b(a.iter().all(|u| if is_list(u) { u.args().iter().all(is_integer) } else { is_integer(u) }))
}

/// Mathematica's `Greater`, `Less`, ... (as conditions: decided or false).
pub fn greater(a: &[Basic]) -> R<Basic> {
    gt_q(a)
}

pub fn less(a: &[Basic]) -> R<Basic> {
    lt_q(a)
}

pub fn greater_equal(a: &[Basic]) -> R<Basic> {
    ge_q(a)
}

pub fn less_equal(a: &[Basic]) -> R<Basic> {
    le_q(a)
}

pub fn equal(a: &[Basic]) -> R<Basic> {
    eq_q(a)
}

pub fn unequal(a: &[Basic]) -> R<Basic> {
    ne_q(a)
}

/// `UnsameQ[u, v]` (structural).
pub fn unsame_q(a: &[Basic]) -> R<Basic> {
    b(a[0] != a[1])
}

/// `SameQ[u, v]` (structural).
pub fn same_q(a: &[Basic]) -> R<Basic> {
    b(a[0] == a[1])
}

/// `PolynomialQ[u, x]`.
pub fn polynomial_q(a: &[Basic]) -> R<Basic> {
    b(is_polynomial(&a[0], &a[1])?)
}

/// `MemberQ[list, e]`.
pub fn member_q(a: &[Basic]) -> R<Basic> {
    b(items(&a[0]).contains(&a[1]))
}

/// `OddQ[u]`.
pub fn odd_q(a: &[Basic]) -> R<Basic> {
    b(rational(&a[0]).is_some_and(|v| v.is_int() && (numer(v) % Int::from(2)) != Int::from(0)))
}

/// `EvenQ[u]`.
pub fn even_q(a: &[Basic]) -> R<Basic> {
    b(rational(&a[0]).is_some_and(|v| v.is_int() && (numer(v) % Int::from(2)) == Int::from(0)))
}
