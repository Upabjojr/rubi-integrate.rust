//! The engine of `rubi-integrate` (the Rust port of the Python package
//! `rubi_integrate`): everything but the generated rules, which live in
//! `rubi-rules` (the facade crate `rubi-integrate` puts the two together).
//!
//! * [`expr`]: the bridge between `Basic` and omnimatch's `Expr`;
//! * [`rule`]: the rule type and the pattern builders of the generated code;
//! * [`utils`]: Rubi's utility functions (`FreeQ`, `Subst`, `Simp`, ...);
//! * [`integrate`]: the integrator.

pub mod error;
pub mod expr;
pub mod integrate;
pub mod rule;
pub mod utils;

pub use error::{RubiError, R};
pub use expr::sym;
pub use integrate::{rubi_integrate_with, Options, RuleSet, Status, Step};
