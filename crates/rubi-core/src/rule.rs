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

thread_local! {
    /// The constraint objects built so far (each thread builds its matcher).
    static SHARED: std::cell::RefCell<HashMap<(usize, String), Arc<dyn Constraint>>> = std::cell::RefCell::new(HashMap::new());
}

impl Rule {
    /// The omnimatch pattern with the constraints attached.
    pub fn omnimatch_pattern(&self) -> Pattern {
        let constraints: Vec<Arc<dyn Constraint>> = self
            .constraints
            .iter()
            .map(|c| {
                // one constraint object per check function and variables: equal
                // conditions of different rules are then the same omnimatch
                // constraint (its identity is the closure's address)
                let key = (c.check as usize, c.vars.join(","));
                if let Some(shared) = SHARED.with(|m| m.borrow().get(&key).cloned()) {
                    return shared;
                }
                let vars = c.vars;
                let check = c.check;
                let label = format!("{}:[{}]", self.module, self.number);
                let constraint = CustomConstraint::new(vars.iter().copied(), move |args: &[&Replacement]| {
                    let started = crate::integrate::profile::enabled().then(std::time::Instant::now);
                    // the matcher meets the same bindings in many partial
                    // matches: a check (a pure function of them) runs once;
                    // the key is the matcher's own bindings, so that a known
                    // value costs no conversion to Basic
                    let key = (check as usize, args.iter().map(|r| (*r).clone()).collect::<Vec<Replacement>>());
                    if let Some(known) = constraint_cache::get(&key) {
                        if let Some(t) = started {
                            crate::integrate::profile::add_constraint(t.elapsed(), true);
                        }
                        return known;
                    }
                    let mut values = Vec::with_capacity(args.len());
                    for value in args {
                        match from_replacement(value) {
                            Ok(v) => values.push(v),
                            Err(_) => return false,
                        }
                    }
                    let mut binds = Binds::default();
                    for (name, v) in vars.iter().zip(&values) {
                        binds.0.insert(name.to_string(), v.clone());
                    }
                    // an error (an unported utility, a math error) or a panic refuses the rule
                    let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| check(&binds)))
                        .map(|r| r.unwrap_or(false))
                        .unwrap_or(false);
                    // a check cut short by the time limit is not its value
                    if sympy_extras_core::timeout::check().is_ok() {
                        constraint_cache::put(key, ok);
                    }
                    if let Some(t) = started {
                        crate::integrate::profile::add_constraint(t.elapsed(), false);
                        crate::integrate::profile::add_rule_check(&label, t.elapsed());
                    }
                    ok
                })
                .with_label(format!("{}:[{}]", self.module, self.number));
                let constraint = Arc::new(constraint) as Arc<dyn Constraint>;
                SHARED.with(|m| m.borrow_mut().insert(key, constraint.clone()));
                constraint
            })
            .collect();
        Pattern::with_constraints((self.pattern)(), constraints)
    }

    pub fn label(&self) -> String {
        format!("{}:[{}]", self.module, self.number)
    }
}

/// The results of the rule constraints for the bindings met so far (per
/// thread, cleared at the start of each integration).
pub mod constraint_cache {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use omnimatch::Replacement;

    type Key = (usize, Vec<Replacement>);

    thread_local! {
        static CACHE: RefCell<HashMap<Key, bool>> = RefCell::new(HashMap::new());
    }

    /// The entries kept at most (the cache restarts past them).
    const MAX: usize = 200_000;

    pub(crate) fn get(key: &Key) -> Option<bool> {
        CACHE.with(|c| c.borrow().get(key).copied())
    }

    pub(crate) fn put(key: Key, value: bool) {
        CACHE.with(|c| {
            let mut c = c.borrow_mut();
            if c.len() >= MAX {
                c.clear();
            }
            c.insert(key, value);
        })
    }

    pub fn clear() {
        CACHE.with(|c| c.borrow_mut().clear())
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
