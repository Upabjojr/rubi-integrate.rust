//! Rubi's integration utility functions, laid out as the Python port's
//! `rubi_integrate/utils` (`constraints_wolfram`, `constraints_rubi`,
//! `rubi_utils`, `utility_functions`), ported from Rubi's
//! `IntegrationUtilityFunctions.m`. `base` holds the building blocks of the
//! generated code.
//!
//! Every function callable from a generated rule has the signature
//! `pub fn snake_name(a: &[Basic]) -> R<Basic>` (`FreeQ` is `free_q`, `IGtQ`
//! is `i_gt_q`, `Mod` is `mod_`): `rubi-codegen` finds them by that
//! signature, and a rule calling a function that is not here is skipped (see
//! `rules/REPORT.md`). Predicates return `True`/`False`.

pub mod base;
pub mod constraints_rubi;
pub mod constraints_wolfram;
pub mod rubi_utils;
pub mod utility_functions;

pub use constraints_rubi::*;
pub use constraints_wolfram::*;
pub use rubi_utils::*;
pub use utility_functions::*;

use sympy_extras_core::core::basic::Basic;

use crate::error::R;

/// `Int[f, x]` on a right-hand side: integrate now (as Mathematica evaluates it).
pub fn int(a: &[Basic]) -> R<Basic> {
    crate::integrate::int(&a[0], &a[1])
}
