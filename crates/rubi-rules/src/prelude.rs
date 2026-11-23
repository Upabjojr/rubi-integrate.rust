//! What the generated rule modules use (hand-written, not generated).

pub use omnimatch::Expr;
pub use sympy_extras_core::core::basic::Basic;

pub use rubi_core::error::{RubiError, R};
pub use rubi_core::expr::{build, sym};
pub use rubi_core::rule::{pat, Binds, Rule, RuleConstraint};
pub use rubi_core::utils::base::{
    apply_head, big, boolean, complex, complex_infinity, e_, euler_gamma, fls, half, i_, inert, infinity, int, list,
    match_q, null, pi, plus, power, rat, replace_all, string, sum_over, times, tru, truth, x,
};

/// The utility functions the rules call: rubi-core's and the generated helpers.
pub mod u {
    pub use crate::helpers::*;
    pub use rubi_core::utils::*;
}
