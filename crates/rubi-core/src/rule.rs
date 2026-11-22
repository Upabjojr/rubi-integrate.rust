//! A Rubi rule as emitted by `rubi-codegen`, and the pattern builders the
//! generated code calls.
//!
//! A generated rule is plain data plus function pointers:
//!
//! * `pattern` builds the omnimatch pattern of the integrand `Int[f, x]`
//!   (the integration variable is the fixed symbol `x`, as in the Python port);
//! * `constraints` are the top-level conjuncts of the rule's condition that
//!   only read pattern variables: they are attached to the omnimatch pattern,
//!   so the many-to-one matcher prunes with them while it enumerates;
//! * `replacement` evaluates the right-hand side. A condition that could not
//!   be attached (one under `With`, or reading a `With` local) is checked
//!   there, and fails with [`RubiError::ConditionFailed`].

use std::collections::HashMap;
use std::sync::Arc;

use omnimatch::{Constraint, CustomConstraint, Expr, Head as MHead, Pattern, Replacement};
use sympy_extras_core::core::basic::Basic;

use crate::error::{RubiError, R};
use crate::expr::{from_replacement, head, op, sym, to_expr};

/// The values bound to the pattern variables of a match.
#[derive(Debug, Clone, Default)]
pub struct Binds(pub HashMap<String, Basic>);

impl Binds {
    /// The value of the pattern variable `name`.
    pub fn get(&self, name: &str) -> R<Basic> {
        self.0.get(name).cloned().ok_or_else(|| RubiError::Type(format!("unbound pattern variable {name}")))
    }
}

/// A constraint of a rule: the variables it reads and the check.
pub struct RuleConstraint {
    pub vars: &'static [&'static str],
    pub check: fn(&Binds) -> R<bool>,
}

/// One Rubi rule.
pub struct Rule {
    /// The Rubi module (file) the rule comes from, e.g. `1.1.1.1 (a+b x)^m`.
    pub module: &'static str,
    /// The position of the rule in its module, from 1.
    pub number: u32,
    pub pattern: fn() -> Expr,
    pub constraints: &'static [RuleConstraint],
    pub replacement: fn(&Binds) -> R<Basic>,
}

impl Rule {
    /// The omnimatch pattern with the constraints attached.
    pub fn omnimatch_pattern(&self) -> Pattern {
        let constraints: Vec<Arc<dyn Constraint>> = self
            .constraints
            .iter()
            .map(|c| {
                let vars = c.vars;
                let check = c.check;
                let constraint = CustomConstraint::new(vars.iter().copied(), move |args: &[&Replacement]| {
                    let mut binds = Binds::default();
                    for (name, value) in vars.iter().zip(args) {
                        match from_replacement(value) {
                            Ok(v) => {
                                binds.0.insert(name.to_string(), v);
                            }
                            Err(_) => return false,
                        }
                    }
                    // an error (an unported utility, a math error) or a panic refuses the rule
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(&binds)))
                        .map(|r| r.unwrap_or(false))
                        .unwrap_or(false)
                })
                .with_label(format!("{}:[{}]", self.module, self.number));
                Arc::new(constraint) as Arc<dyn Constraint>
            })
            .collect();
        Pattern::with_constraints((self.pattern)(), constraints)
    }

    pub fn label(&self) -> String {
        format!("{}:[{}]", self.module, self.number)
    }
}

/// The builders of patterns used by the generated rules.
pub mod pat {
    use super::*;

    /// The integration variable `x`.
    pub fn x() -> Expr {
        Expr::atom("s:x")
    }

    /// A literal (wildcard-free) subexpression.
    pub fn lit(e: Basic) -> Expr {
        to_expr(&e).unwrap_or_else(|err| panic!("pattern literal {e:?}: {err}"))
    }

    /// The integer `n`.
    pub fn int(n: i64) -> Expr {
        Expr::atom(format!("n:{n}"))
    }

    /// A symbol of the rule (`Pi`, a selector, ...).
    pub fn symbol(name: &str) -> Expr {
        lit(sym(name))
    }

    /// `name_` (Mathematica `Pattern[name, Blank[]]`).
    pub fn dot(name: &str) -> Expr {
        Expr::dot(Some(name))
    }

    /// `name_.` with the default `default`.
    pub fn opt(name: &str, default: Expr) -> Expr {
        Expr::optional(name, default)
    }

    /// `name(operands)`, a Mathematica head.
    pub fn call(name: &str, operands: Vec<Expr>) -> Expr {
        op(name, operands)
    }

    pub fn plus(operands: Vec<Expr>) -> Expr {
        op("Plus", operands)
    }

    pub fn times(operands: Vec<Expr>) -> Expr {
        op("Times", operands)
    }

    pub fn power(base: Expr, exp: Expr) -> Expr {
        op("Power", vec![base, exp])
    }

    /// `F_[operands]`: an application of any head, bound to `name`.
    pub fn wild_head(name: &str, operands: Vec<Expr>) -> Expr {
        Expr::operation(MHead::any(Some(name)), operands)
    }

    /// `Int[integrand, x]`.
    pub fn int_x(integrand: Expr) -> Expr {
        Expr::operation(head("Int"), vec![integrand, x()])
    }
}
