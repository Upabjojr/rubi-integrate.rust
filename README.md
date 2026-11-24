# rubi-integrate (Rust)

> **Experimental**: a work-in-progress Rust port of the Python package
> [`rubi_integrate`](../rubi-integrate) (Rubi on SymPy/OmniMatch).

Symbolic integration with the [Rubi](https://rulebasedintegration.org/) rule
set (Rule-Based Integration), on the expressions of
[`sympy-extras-core`](../sympy-extras/crates/sympy-extras-core) and the
many-to-one matcher of [`omnimatch`](../omnimatch/rust) (Rust ports).

```rust
use rubi_integrate::{rubi_integrate, sym};
use sympy_extras_core::core::parsing::parse;

let x = sym("x");
let f = parse("(a + b*x)**m", true).unwrap();
let r = rubi_integrate(&f, &x).unwrap(); // (a + b*x)**(m + 1)/(b*(m + 1))
```

If the rules do not integrate the integrand it comes back as `Int(f, x)`
(unevaluated), or with Rubi's give-up marker `Unintegrable(f, x)` inside.

## Layout

| crate / path | what |
|---|---|
| `crates/rubi-codegen` | the code generator: Rubi rules (FullForm JSON) → Rust (the Python port's `codegen/generate.py`) |
| `crates/rubi-core/src/expr.rs` | the bridge `Basic` ↔ omnimatch `Expr` (the Rust `sympy_matching.conversion`) |
| `crates/rubi-core/src/rule.rs` | the rule type and the pattern builders the generated code calls |
| `crates/rubi-core/src/integrate.rs` | the integrator |
| `crates/rubi-core/src/utils/` | Rubi's utility functions, hand-ported, in the Python port's files: `constraints_wolfram.rs`, `constraints_rubi.rs`, `rubi_utils.rs`, `utility_functions.rs` (plus `base.rs`, the building blocks of the generated code) |
| `crates/rubi-rules/src/rules/` | **generated** rule modules (DO NOT EDIT), in the Python port's `rules/` tree: `r_1_algebraic_functions/r_1_1_binomial_products/r_1_1_1_linear/r_1_1_1_1.rs`, ... |
| `crates/rubi-rules/src/` | also generated: `lib.rs` (`all_rules()` in priority order), `base.rs`, `helpers.rs`, `REPORT.md`; `prelude.rs` is hand-written |
| `crates/rubi-rules-sections/` | **generated** crates that compile the rules tree: about 44 chunk crates of ~400 KB (`rubi-rules-r4-03`: consecutive rule files of one section, included with `#[path]`), and `rubi-rules-base` (prelude, helpers) |
| `crates/rubi-integrate` | the public crate: `rubi_integrate(f, x)` with all the rules, tests, `examples/integrate.rs`, the `rubi` CLI (`src/bin/rubi.rs`) |

`rustc` holds a whole crate in memory while it checks it (the crate, not the
file, is Rust's unit of compilation), so the generated rules (~17 MB) are
compiled as many small crates, cheaply (opt-level 0/1, no debuginfo). They
build in parallel, and the peak memory is about `-j` times that of one crate:
`cargo build -j 4` keeps it low on a busy machine. The generator writes the
crates and their profiles (between the markers of the root `Cargo.toml`).

## How it works

**Code generation.** `rubi-codegen` reads `../Rubi/rubi_fullformlist_results.json`
(the Rubi `.m` rule files already parsed into FullForm lists by the Python
tooling) and `../Rubi/Rubi/Rubi.m` (for the `LoadRules` order, which is Rubi's
rule priority). It writes one Rust module per rule file. Every
`Int[pattern, x_Symbol] := rhs /; condition` becomes:

* `pN()`: the omnimatch pattern (`b_.` gets the default of its context: `0`
  in `Plus`, `1` in `Times` or an exponent; `x_` is the fixed symbol `x`;
  `F_[...]` is a wildcard head);
* `cN_k()`: one constraint per top-level `And` conjunct of the condition, each
  declared with the pattern variables it reads, so the many-to-one matcher
  prunes with them while it enumerates;
* `rN()`: the right-hand side as Rust. `With` becomes `let` blocks, a nested
  `Condition` an early `Err(ConditionFailed)`, `And`/`Or`/`If`
  short-circuit, and a call `FooBarQ[...]` becomes `u::foo_bar_q(&[...])?`.

The generator scans `src/utils` for functions with the signature
`pub fn snake_name(a: &[Basic]) -> R<Basic>`. A rule that calls a function not
there yet (or uses a form not handled yet) is kept as a comment with the
reason. `rules/REPORT.md` counts the skipped rules per missing function, so
the most wanted utilities are listed first. The helper predicates defined in
the rule files themselves (`IntLinearQ`, `IntQuadraticQ`, `IntBinomialQ`) are
translated too, into `rules/helpers.rs`.

**Matching and reduction.** All rules go into one `ManyToOneMatcher`. To
integrate, `Int[f, x]` is converted to an omnimatch subject, every matching
rule is collected, and the matches are tried in Rubi's priority order.
Replacements evaluate eagerly, as in Mathematica: an `Int[...]` on a
right-hand side integrates at once. As in the Python port the search is depth
first. A rule whose reduction re-enters an integrand already on the current
path is rejected (a cycle). A clean antiderivative is preferred over one that
still has an `Int`. A step budget stops runaway reductions.

## Workflow

```
cargo run -p rubi-codegen --release            # regenerate src/rules (all modules)
cargo run -p rubi-codegen --release -- --filter "1.1.1"   # only some modules
cargo test -p rubi-integrate
cargo run -p rubi-integrate --example integrate -- "x*exp(x)" "1/(1 + x**2)"   # RUBI_TRACE=1 for the steps
```

**Manual testing.** The `rubi` binary integrates the integrands given as
arguments, or reads one per line (an interactive prompt on a terminal, where
`:help` lists the commands such as `:x y`, `:time 10`, `:trace`, `:check`):

```
cargo run -p rubi-integrate --release --bin rubi -- --check --time 10 "x**2*exp(x)"
cargo run -p rubi-integrate --release --bin rubi            # Int> x*sin(x)
./target/release/rubi --trace --var t < integrands.txt      # one integrand per line, # comments
```

Options: `-x/--var`, `-t/--time`, `-b/--budget`, `--trace`, `--first-rule` (keep the first applicable rule, as Rubi does; by default later rules are tried when a result is not clean),
`-c/--check` (differentiate back and simplify with sympy-extras-core). The exit
status is 1 when an argument is not integrated or fails the check.

**Scorecard.** `tools/export_test_suite.py` exports the Rubi test suite
(`../rubi-integration-test-suite`, 70k cases) once to
`target/test-suite/cases.jsonl` (it only prints the cases; the mathematics is
all sympy-extras-core's). Then

```
cargo run -p rubi-integrate --release --example scorecard -- --stride 20 --limit 3
```

integrates every 20th case and checks each result by differentiating it
back numerically; `docs/scorecards/` keeps the results over time.

To unblock rules: pick a function at the top of `rules/REPORT.md`, port it
into `src/utils` (Rubi's definition is in
`../Rubi/Rubi/IntegrationUtilityFunctions.m`; the Python port's
`rubi_integrate/utils/utility_functions.py` has notes on the pitfalls), and
regenerate.

## Status

7426 of Rubi's 7434 rules translate (all 200 modules `Rubi.m` loads; the
live count and the missing functions are in `crates/rubi-rules/src/REPORT.md`).
The latest scorecard (`docs/scorecards/2026-11-24-shared-constraints.md`) integrates
49.1% of a 1-in-20 sample of the test suite correctly.
The trig dispatch works (`DeactivateTrig`/`ActivateTrig`, with the core of
`UnifyInertTrigFunction`; its 75 special cases and `FixInertTrigFunction` are
not ported yet). Several of Rubi's normalizers (`Simp`, `Dist`, `Rt`,
`Subst`'s simplifications, `ExpandIntegrand`'s special cases,
`MergeMonomials`, `ExpandCleanup`) are first versions or the identity. They return
mathematically equal values, but not yet Rubi's chosen forms.

## License

MIT; see `LICENSE` (Rubi's MIT license is included for the rule-derived content).
