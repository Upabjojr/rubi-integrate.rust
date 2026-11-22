//! Errors of rule application.
//!
//! A rule whose replacement returns `Err` is treated as not applicable and
//! the next matching rule is tried. That covers Mathematica's failed
//! `Condition` (a `/;` inside `With`/`Module` that does not hold), a reduction
//! re-entering an integrand already on the current path (a cycle), utility
//! functions that are not ported yet, and math errors (division by zero, ...).

use std::fmt;

use sympy_extras_core::error::PolyError;

#[derive(Debug, Clone)]
pub enum RubiError {
    /// A `Condition` (`/;`) evaluated at replacement time did not hold.
    ConditionFailed,
    /// The reduction re-entered an integrand already on the current path.
    Cycle,
    /// The step budget of the integration is exhausted.
    Budget,
    /// A utility function or form that is not ported yet.
    Unsupported(String),
    /// A value of the wrong kind (a list where an expression was expected, ...).
    Type(String),
    /// An error of the algebra of sympy-extras-core.
    Math(PolyError),
}

pub type R<T> = Result<T, RubiError>;

impl From<PolyError> for RubiError {
    fn from(e: PolyError) -> Self {
        RubiError::Math(e)
    }
}

impl fmt::Display for RubiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RubiError::ConditionFailed => write!(f, "condition failed"),
            RubiError::Cycle => write!(f, "cycle"),
            RubiError::Budget => write!(f, "step budget exhausted"),
            RubiError::Unsupported(s) => write!(f, "unsupported: {s}"),
            RubiError::Type(s) => write!(f, "type error: {s}"),
            RubiError::Math(e) => write!(f, "math error: {e:?}"),
        }
    }
}

impl std::error::Error for RubiError {}

/// Shorthand for an unported utility function.
pub fn unsupported<T>(what: &str) -> R<T> {
    Err(RubiError::Unsupported(what.to_string()))
}
