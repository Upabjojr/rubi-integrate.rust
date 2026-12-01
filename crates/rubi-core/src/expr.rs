//! The bridge between sympy-extras-core expressions ([`Basic`]) and omnimatch
//! expressions ([`Expr`]); the Rust counterpart of `sympy_matching.conversion`.
//!
//! omnimatch identifies atoms by name only (the Python `SymbolWrapper` is not
//! ported), so an atom of `Basic` is encoded losslessly in the atom name:
//! `n:3`, `n:-1/2` for the numbers, `s:x` for a symbol, the bare names `E`,
//! `Pi`, `I`, ... for the constants. Equal atoms get equal names, so the
//! matcher compares them correctly, and [`from_expr`] decodes them back.
//!
//! The operations are named after Mathematica, so that the patterns emitted by
//! `rubi-codegen` from the Rubi rules and the subjects converted here share
//! their heads: `Plus`, `Times` (commutative, associative, one-identity),
//! `Power` (one-identity, so that a bare `x` matches `x^m_.`), the active
//! functions by their Mathematica names (`Sin`, `ArcTan`, `Log`, `Erf`, ...),
//! undefined functions (`Int`, the inert `sin`, `Subst`, ...) by their own
//! name. As in the Python port, `exp(u)` is carried as `Power(E, u)`, the
//! form Rubi's `F^u` patterns expect.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::{Arc, Mutex, OnceLock};

use omnimatch::{Expr, ExprKind, Head as MHead, Replacement};
use sympy_extras_core::core::add::add;
use sympy_extras_core::core::basic::{Basic, Function, Head, UndefinedFunction};
use sympy_extras_core::core::mul::mul;
use sympy_extras_core::core::power::pow;
use sympy_extras_core::core::symbol::Symbol;
use sympy_extras_core::numbers::{denom, numer, Int, Rat};

use crate::error::{RubiError, R};

/// The active functions and their Mathematica names.
pub const FUNCTION_NAMES: &[(Function, &str)] = &[
    (Function::Log, "Log"),
    (Function::Sin, "Sin"),
    (Function::Cos, "Cos"),
    (Function::Tan, "Tan"),
    (Function::Cot, "Cot"),
    (Function::Sec, "Sec"),
    (Function::Csc, "Csc"),
    (Function::Sinh, "Sinh"),
    (Function::Cosh, "Cosh"),
    (Function::Tanh, "Tanh"),
    (Function::Coth, "Coth"),
    (Function::Sech, "Sech"),
    (Function::Csch, "Csch"),
    (Function::Asin, "ArcSin"),
    (Function::Acos, "ArcCos"),
    (Function::Atan, "ArcTan"),
    (Function::Acot, "ArcCot"),
    (Function::Asec, "ArcSec"),
    (Function::Acsc, "ArcCsc"),
    (Function::Asinh, "ArcSinh"),
    (Function::Acosh, "ArcCosh"),
    (Function::Atanh, "ArcTanh"),
    (Function::Acoth, "ArcCoth"),
    (Function::Asech, "ArcSech"),
    (Function::Acsch, "ArcCsch"),
    (Function::Abs, "Abs"),
    (Function::Sign, "Sign"),
    (Function::Re, "Re"),
    (Function::Im, "Im"),
    (Function::Floor, "Floor"),
    (Function::Ceiling, "Ceiling"),
    (Function::Factorial, "Factorial"),
    (Function::Binomial, "Binomial"),
    (Function::Gamma, "Gamma"),
    (Function::LogGamma, "LogGamma"),
    (Function::PolyGamma, "PolyGamma"),
    (Function::Erf, "Erf"),
    (Function::Erfc, "Erfc"),
    (Function::Erfi, "Erfi"),
    (Function::FresnelS, "FresnelS"),
    (Function::FresnelC, "FresnelC"),
    (Function::Ei, "ExpIntegralEi"),
    (Function::Expint, "ExpIntegralE"),
    (Function::Si, "SinIntegral"),
    (Function::Ci, "CosIntegral"),
    (Function::Shi, "SinhIntegral"),
    (Function::Chi, "CoshIntegral"),
    (Function::LogIntegral, "LogIntegral"),
    (Function::LambertW, "ProductLog"),
    (Function::PolyLog, "PolyLog"),
    (Function::Zeta, "Zeta"),
    (Function::BesselJ, "BesselJ"),
    (Function::BesselY, "BesselY"),
    (Function::BesselI, "BesselI"),
    (Function::BesselK, "BesselK"),
    (Function::EllipticF, "EllipticF"),
    (Function::EllipticE, "EllipticE"),
    (Function::EllipticPi, "EllipticPi"),
    (Function::AppellF1, "AppellF1"),
];

/// The Mathematica name of an active function.
pub fn function_name(f: Function) -> Option<&'static str> {
    FUNCTION_NAMES.iter().find(|(g, _)| *g == f).map(|(_, n)| *n)
}

/// The active function of a Mathematica name.
pub fn named_function(name: &str) -> Option<Function> {
    FUNCTION_NAMES.iter().find(|(_, n)| *n == name).map(|(f, _)| *f)
}

// ─── heads ──────────────────────────────────────────────────────────────────

fn head_cache() -> &'static Mutex<HashMap<String, MHead>> {
    static CACHE: OnceLock<Mutex<HashMap<String, MHead>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The omnimatch head named `name` (shared by patterns and subjects).
pub fn head(name: &str) -> MHead {
    let mut cache = head_cache().lock().expect("head cache");
    if let Some(h) = cache.get(name) {
        return h.clone();
    }
    let h = match name {
        "Plus" | "Times" => MHead::builder(name).commutative(true).associative(true).one_identity(true).build_unchecked(),
        // variadic so that one_identity lets a bare base match `b^m_.`
        "Power" => MHead::builder(name).one_identity(true).build_unchecked(),
        _ => MHead::builder(name).build_unchecked(),
    };
    cache.insert(name.to_string(), h.clone());
    h
}

fn undefined_cache() -> &'static Mutex<HashMap<String, Arc<UndefinedFunction>>> {
    static CACHE: OnceLock<Mutex<HashMap<String, Arc<UndefinedFunction>>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

/// The undefined function `name` (`Int`, `Subst`, the inert `sin`, ...).
pub fn undefined(name: &str) -> Arc<UndefinedFunction> {
    let mut cache = undefined_cache().lock().expect("undefined cache");
    cache.entry(name.to_string()).or_insert_with(|| Arc::new(UndefinedFunction::new(name, None, &[]))).clone()
}

/// The unevaluated application `name(args)` of an undefined function.
pub fn apply_undefined(name: &str, args: Vec<Basic>) -> Basic {
    Basic::new(Head::Undefined(undefined(name)), args)
}

/// The name of the undefined function at the head of `e`, if any.
pub fn undefined_name(e: &Basic) -> Option<&str> {
    match e.head() {
        Head::Undefined(u) => Some(u.name.as_str()),
        _ => None,
    }
}

/// The symbol named `name` (no assumptions).
pub fn sym(name: &str) -> Basic {
    Symbol::new(name, &[]).0
}

// ─── Basic -> Expr ──────────────────────────────────────────────────────────

fn atom_name(e: &Basic) -> R<String> {
    Ok(match e.head() {
        Head::Rational { value, .. } => format!("n:{}", rat_text(value)),
        Head::Symbol(s) => format!("s:{}", s.name),
        Head::Pi => "Pi".into(),
        Head::Exp1 => "E".into(),
        Head::ImaginaryUnit => "I".into(),
        Head::Infinity => "Infinity".into(),
        Head::NegativeInfinity => "NegativeInfinity".into(),
        Head::ComplexInfinity => "ComplexInfinity".into(),
        Head::NaN => "Indeterminate".into(),
        Head::EulerGamma => "EulerGamma".into(),
        Head::Catalan => "Catalan".into(),
        Head::GoldenRatio => "GoldenRatio".into(),
        Head::BooleanTrue => "True".into(),
        Head::BooleanFalse => "False".into(),
        other => return Err(RubiError::Type(format!("no omnimatch atom for {other:?}"))),
    })
}

fn rat_text(value: &Rat) -> String {
    let (n, d) = (numer(value), denom(value));
    if d == Int::from(1) {
        format!("{n}")
    } else {
        format!("{n}/{d}")
    }
}

/// `(g, n)` when `e` is `f(u)^(-n)`, `f` a trig or hyperbolic function, `g`
/// its reciprocal and `n` a positive integer.
pub fn reciprocal_power(e: &Basic) -> Option<(Function, i64)> {
    use Function as F;
    if !matches!(e.head(), Head::Pow) || e.args().len() != 2 {
        return None;
    }
    let (base, exponent) = (&e.args()[0], &e.args()[1]);
    let Head::Function(f) = base.head() else { return None };
    let g = match f {
        F::Sin => F::Csc,
        F::Cos => F::Sec,
        F::Tan => F::Cot,
        F::Cot => F::Tan,
        F::Sec => F::Cos,
        F::Csc => F::Sin,
        F::Sinh => F::Csch,
        F::Cosh => F::Sech,
        F::Tanh => F::Coth,
        F::Coth => F::Tanh,
        F::Sech => F::Cosh,
        F::Csch => F::Sinh,
        _ => return None,
    };
    let Head::Rational { value, .. } = exponent.head() else { return None };
    if !value.is_int() {
        return None;
    }
    let n: i64 = numer(value).to_string().parse().ok()?;
    (n < 0 && base.args().len() == 1).then_some((g, -n))
}

/// The omnimatch expression of `e`.
pub fn to_expr(e: &Basic) -> R<Expr> {
    let ops = |args: &[Basic]| -> R<Vec<Expr>> { args.iter().map(to_expr).collect() };
    Ok(match e.head() {
        Head::Add => op("Plus", ops(e.args())?),
        Head::Mul => match merged_powers(e)? {
            Some(m) => to_expr(&m)?,
            None => match trig_ratios(e)? {
                Some(m) => to_expr(&m)?,
                None => op("Times", ops(e.args())?),
            },
        },
        Head::Pow => match reciprocal_power(e) {
            // Mathematica's form of a negative integer power of a trig or
            // hyperbolic function: Sin[u]^-n is Csc[u]^n
            Some((f, n)) => {
                let g = op(function_name(f).expect("reciprocal name"), ops(e.args()[0].args())?);
                if n == 1 {
                    g
                } else {
                    op("Power", vec![g, Expr::atom(format!("n:{n}"))])
                }
            }
            None => op("Power", ops(e.args())?),
        },
        Head::Function(Function::Exp) => op("Power", vec![Expr::atom("E"), to_expr(&e.args()[0])?]),
        Head::Function(Function::UpperGamma) => op("Gamma", ops(e.args())?),
        Head::Function(Function::Atan2) => op("ArcTan", vec![to_expr(&e.args()[1])?, to_expr(&e.args()[0])?]),
        Head::Function(f) => match function_name(*f) {
            Some(name) => op(name, ops(e.args())?),
            None => return Err(RubiError::Type(format!("no Mathematica name for {f:?}"))),
        },
        Head::Undefined(u) => op(&u.name, ops(e.args())?),
        Head::Tuple => op("List", ops(e.args())?),
        // Derivative(f(x), (x, n)) of an undefined f: Mathematica's
        // Derivative[n][f][x], as the operation Derivative[n, f, x]
        Head::Derivative if e.args().len() == 2 && e.args()[1].args().len() == 2 => {
            let (g, count) = (&e.args()[0], &e.args()[1]);
            match g.head() {
                Head::Undefined(u) if g.args().len() == 1 && g.args()[0] == count.args()[0] => op(
                    "Derivative",
                    vec![to_expr(&count.args()[1])?, Expr::atom(&format!("s:{}", u.name)), to_expr(&count.args()[0])?],
                ),
                _ => return Err(RubiError::Type(format!("no omnimatch form for {e:?}"))),
            }
        }
        _ if e.args().is_empty() => Expr::atom(atom_name(e)?),
        other => return Err(RubiError::Type(format!("no omnimatch form for {other:?}"))),
    })
}

/// Mathematica's `Times` adds the exponents of equal bases (`x^(2 p) x^-4`
/// is `x^(2 p - 4)`), SymPy's `Mul` only numeric ones: the product with the
/// factors of each (non-numeric) base merged, `None` when there are none to
/// merge.
fn merged_powers(e: &Basic) -> R<Option<Basic>> {
    let split = |f: &Basic| -> (Basic, Basic) {
        if f.is_pow() {
            (f.args()[0].clone(), f.args()[1].clone())
        } else {
            (f.clone(), Basic::one())
        }
    };
    let mut groups: Vec<(Basic, Vec<Basic>)> = Vec::new();
    for f in e.args() {
        let (base, exponent) = split(f);
        match groups.iter_mut().find(|(b, _)| *b == base) {
            Some((_, exponents)) if !base.is_number_class() => exponents.push(exponent),
            _ => groups.push((base, vec![exponent])),
        }
    }
    if groups.len() == e.args().len() {
        return Ok(None);
    }
    let factors: Vec<Basic> = groups
        .into_iter()
        .map(|(b, es)| if es.len() == 1 && es[0] == Basic::one() { Ok(b) } else { Ok(pow(&b, &add(&es)?)?) })
        .collect::<R<_>>()?;
    let m = mul(&factors)?;
    // a product SymPy splits again (a power of a product) is left as it is
    Ok(if m.is_mul() && merged_dup(&m) { None } else { Some(m) })
}

/// Mathematica's `Times` writes the integer powers of the trig (and of the
/// hyperbolic) functions of one argument as a power of `Tan` (or `Cot`)
/// times the rest: `Sin[z]/Cos[z]` is `Tan[z]`, `Cos[z] Csc[z]` is `Cot[z]`,
/// `Sin[z]^2 Sec[z]` is `Sin[z] Tan[z]`, `Cosh[z] Csch[z]` is `Coth[z]`;
/// SymPy's `Mul` keeps the factors. The product so rewritten, `None` when
/// no argument has two such factors.
fn trig_ratios(e: &Basic) -> R<Option<Basic>> {
    use Function as F;
    if crate::utils::utility_functions::switched_off("RUBI_NO_TRIG_RATIOS") {
        return Ok(None);
    }
    // (hyperbolic, sin exponent, cos exponent) of one power of a function
    let unit = |f: &Function| -> Option<(bool, i64, i64)> {
        Some(match f {
            F::Sin => (false, 1, 0),
            F::Cos => (false, 0, 1),
            F::Tan => (false, 1, -1),
            F::Cot => (false, -1, 1),
            F::Sec => (false, 0, -1),
            F::Csc => (false, -1, 0),
            F::Sinh => (true, 1, 0),
            F::Cosh => (true, 0, 1),
            F::Tanh => (true, 1, -1),
            F::Coth => (true, -1, 1),
            F::Sech => (true, 0, -1),
            F::Csch => (true, -1, 0),
            _ => return None,
        })
    };
    let part = |f: &Basic| -> Option<(bool, Basic, i64, i64)> {
        let (base, n) = if f.is_pow() {
            let n = f.args()[1].as_rational().filter(|r| r.is_int())?;
            (&f.args()[0], n.to_f64().value() as i64)
        } else {
            (f, 1)
        };
        let Head::Function(g) = base.head() else { return None };
        if base.args().len() != 1 {
            return None;
        }
        let (h, s, c) = unit(g)?;
        Some((h, base.args()[0].clone(), s * n, c * n))
    };
    // (hyperbolic, argument, sin exponent, cos exponent, factors)
    let mut groups: Vec<(bool, Basic, i64, i64, usize)> = Vec::new();
    let mut rest: Vec<Basic> = Vec::new();
    for f in e.args() {
        match part(f) {
            Some((h, z, s, c)) => match groups.iter_mut().find(|g| g.0 == h && g.1 == z) {
                Some(g) => {
                    g.2 += s;
                    g.3 += c;
                    g.4 += 1;
                }
                None => groups.push((h, z, s, c, 1)),
            },
            None => rest.push(f.clone()),
        }
    }
    if groups.iter().all(|g| g.4 < 2) {
        return Ok(None);
    }
    let apply = |f: Function, z: &Basic, n: i64| -> R<Basic> {
        let g = sympy_extras_core::functions::apply_function(f, std::slice::from_ref(z))?;
        Ok(pow(&g, &Basic::int(n))?)
    };
    for (h, z, s, c, _) in groups {
        let (sin, cos, tan, cot) = if h { (F::Sinh, F::Cosh, F::Tanh, F::Coth) } else { (F::Sin, F::Cos, F::Tan, F::Cot) };
        let (mut s, mut c) = (s, c);
        if s > 0 && c < 0 {
            let k = s.min(-c);
            rest.push(apply(tan, &z, k)?);
            s -= k;
            c += k;
        } else if s < 0 && c > 0 {
            let k = (-s).min(c);
            rest.push(apply(cot, &z, k)?);
            s += k;
            c -= k;
        }
        if s != 0 {
            rest.push(apply(sin, &z, s)?);
        }
        if c != 0 {
            rest.push(apply(cos, &z, c)?);
        }
    }
    let m = mul(&rest)?;
    // a product which SymPy takes back to the same factors is left alone
    Ok(if m == *e { None } else { Some(m) })
}

fn merged_dup(m: &Basic) -> bool {
    let bases: Vec<Basic> = m.args().iter().map(|f| if f.is_pow() { f.args()[0].clone() } else { f.clone() }).collect();
    bases.iter().enumerate().any(|(i, b)| !b.is_number_class() && bases[..i].contains(b))
}

/// The operation `name(operands)` (raw: no one-identity collapse).
pub fn op(name: &str, operands: Vec<Expr>) -> Expr {
    Expr::operation(head(name), operands)
}

// ─── Expr -> Basic ──────────────────────────────────────────────────────────

fn atom_from_name(name: &str) -> R<Basic> {
    if let Some(n) = name.strip_prefix("n:") {
        let value = match n.split_once('/') {
            Some((p, q)) => {
                let p = Int::from_str(p).map_err(|e| RubiError::Type(format!("{e:?}")))?;
                let q = Int::from_str(q).map_err(|e| RubiError::Type(format!("{e:?}")))?;
                return Ok(Basic::rational(p, q)?);
            }
            None => Int::from_str(n).map_err(|e| RubiError::Type(format!("{e:?}")))?,
        };
        return Ok(Basic::integer(value));
    }
    if let Some(s) = name.strip_prefix("s:") {
        return Ok(sym(s));
    }
    Ok(match name {
        "Pi" => Basic::pi(),
        "E" => Basic::e(),
        "I" => Basic::imaginary_unit(),
        "Infinity" => Basic::atom(Head::Infinity),
        "NegativeInfinity" => Basic::atom(Head::NegativeInfinity),
        "ComplexInfinity" => Basic::atom(Head::ComplexInfinity),
        "Indeterminate" => Basic::atom(Head::NaN),
        "EulerGamma" => Basic::atom(Head::EulerGamma),
        "Catalan" => Basic::atom(Head::Catalan),
        "GoldenRatio" => Basic::atom(Head::GoldenRatio),
        "True" => sympy_extras_core::core::logic::true_(),
        "False" => sympy_extras_core::core::logic::false_(),
        // an atom the codegen made from a Mathematica symbol it has no meaning for
        other => sym(other),
    })
}

/// The `Basic` of an omnimatch expression, evaluated (`Plus` is `add`, ...).
pub fn from_expr(e: &Expr) -> R<Basic> {
    match e.kind() {
        ExprKind::Atom { name } => atom_from_name(name),
        ExprKind::Wildcard(_) => Err(RubiError::Type(format!("unbound wildcard {e}"))),
        ExprKind::Operation { head, operands } => {
            let args: Vec<Basic> = operands.iter().map(from_expr).collect::<R<_>>()?;
            build(&head.name, args)
        }
    }
}

/// The evaluated application of the head named `name` (a Mathematica name) to
/// `args`.
pub fn build(name: &str, args: Vec<Basic>) -> R<Basic> {
    Ok(match name {
        "Plus" => add(&args)?,
        "Times" => mul(&args)?,
        "Power" if args.len() == 1 => args.into_iter().next().expect("one operand"),
        "Power" => pow(&args[0], &args[1])?,
        "List" => Basic::new(Head::Tuple, args),
        // Derivative[n, f, x]: the n-th derivative of f(x) (f itself for n = 0)
        "Derivative" if args.len() == 3 => {
            let name = match args[1].head() {
                Head::Symbol(s) => s.name.to_string(),
                _ => undefined_name(&args[1]).map(str::to_string).ok_or_else(|| RubiError::Type(format!("Derivative of {:?}", args[1])))?,
            };
            let g = apply_undefined(&name, vec![args[2].clone()]);
            let n = match args[0].head() {
                Head::Rational { value, .. } if value.is_int() => sympy_extras_core::numbers::numer(value).to_string().parse::<u64>().ok(),
                _ => None,
            }
            .ok_or_else(|| RubiError::Type(format!("Derivative of order {:?}", args[0])))?;
            if n == 0 { g } else { sympy_extras_core::core::function::derivative_node(&g, &[(args[2].clone(), n)]) }
        }
        // Gamma[a, z] is the upper incomplete gamma function (sympy-extras-core's
        // uppergamma), Gamma[a, z0, z1] = Gamma[a, z0] - Gamma[a, z1]
        // Mathematica's ArcTan[x, y] is atan2(y, x) (the one-argument atan
        // took x alone)
        "ArcTan" if args.len() == 2 => {
            sympy_extras_core::functions::apply_function(Function::Atan2, &[args[1].clone(), args[0].clone()])?
        }
        // Log[b, z] is the logarithm of z to the base b (SymPy's log(z, b))
        "Log" if args.len() == 2 => {
            let log = |v: &Basic| sympy_extras_core::functions::apply_function(Function::Log, std::slice::from_ref(v));
            mul(&[log(&args[1])?, pow(&log(&args[0])?, &Basic::negative_one())?])?
        }
        "Gamma" if args.len() == 2 => sympy_extras_core::functions::apply_function(Function::UpperGamma, &args)?,
        "Gamma" if args.len() == 3 => {
            let g0 = sympy_extras_core::functions::apply_function(Function::UpperGamma, &[args[0].clone(), args[1].clone()])?;
            let g1 = sympy_extras_core::functions::apply_function(Function::UpperGamma, &[args[0].clone(), args[2].clone()])?;
            sympy_extras_core::core::add::sub(&g0, &g1)?
        }
        _ => match named_function(name) {
            Some(f) => sympy_extras_core::functions::apply_function(f, &args)?,
            None => apply_undefined(name, args),
        },
    })
}

/// The `Basic` bound to a wildcard.
pub fn from_replacement(r: &Replacement) -> R<Basic> {
    match r {
        Replacement::Single(e) => from_expr(e),
        // a wildcard head: carried as the symbol of its name (see utils::base::apply_head)
        Replacement::Head(h) => Ok(sym(&h.name)),
        other => Err(RubiError::Type(format!("sequence binding {other}"))),
    }
}
