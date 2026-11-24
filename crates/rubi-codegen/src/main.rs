//! `rubi-codegen`: translate the Rubi rules into the Rust rule modules of
//! `rubi-integrate` (the Rust counterpart of the Python port's
//! `rubi_integrate/codegen/generate.py`).
//!
//! ```text
//! cargo run -p rubi-codegen --release -- [--rubi DIR] [--out DIR] [--utils DIR] [--filter PREFIX]
//! ```
//!
//! * `--rubi`: the Rubi checkout holding `rubi_fullformlist_results.json` and
//!   `Rubi/Rubi.m` (default `../Rubi`);
//! * `--out`: where the modules go (default `crates/rubi-rules/src`);
//! * `--utils`: the utility functions, scanned for the ones that exist
//!   (default `crates/rubi-core/src/utils`);
//! * `--filter`: only the modules whose name starts with the prefix (the
//!   others are still listed in `mod.rs`, empty).
//!
//! The modules are written in Rubi's load order (`LoadRules[...]` in
//! `Rubi.m`), which is its rule priority. A rule that cannot be translated yet
//! is kept as a comment with the reason, and `REPORT.md` sums the reasons up
//! (most wanted missing utility functions first).

mod fullform;
mod translate;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use fullform::FF;
use translate::{snake, translate_helper, translate_rule, Context, Skip};

struct Args {
    rubi: PathBuf,
    out: PathBuf,
    utils: PathBuf,
    filter: Option<String>,
}

fn parse_args() -> Args {
    let mut args = Args {
        rubi: PathBuf::from("../Rubi"),
        out: PathBuf::from("crates/rubi-rules/src"),
        utils: PathBuf::from("crates/rubi-core/src/utils"),
        filter: None,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        let value = it.next().unwrap_or_else(|| panic!("{a} needs a value"));
        match a.as_str() {
            "--rubi" => args.rubi = value.into(),
            "--out" => args.out = value.into(),
            "--utils" => args.utils = value.into(),
            "--filter" => args.filter = Some(value),
            other => panic!("unknown option {other}"),
        }
    }
    args
}

/// The module names in `Rubi.m` load order.
fn load_order(rubi_m: &Path) -> Vec<String> {
    let text = fs::read_to_string(rubi_m).unwrap_or_else(|e| panic!("{}: {e}", rubi_m.display()));
    text.lines()
        .filter(|l| l.contains("LoadRules[FileNameJoin[{\""))
        .filter_map(|l| {
            let inner = l.split("LoadRules[FileNameJoin[{").nth(1)?.split("}]]").next()?;
            let last = inner.rsplit(',').next()?.trim();
            Some(last.trim_matches('"').to_string())
        })
        .collect()
}

/// The utility functions of `rubi-integrate`: `pub fn name(a: &[Basic]) -> R<Basic>`.
fn scan_utils(dir: &Path) -> HashSet<String> {
    let mut out = HashSet::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = fs::read_dir(&d) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = fs::read_to_string(&path).unwrap_or_default();
                for line in text.lines() {
                    let line = line.trim_start();
                    if let Some(rest) = line.strip_prefix("pub fn ") {
                        if let Some((name, sig)) = rest.split_once('(') {
                            if sig.starts_with("a: &[Basic]) -> R<Basic>") {
                                out.insert(name.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

/// `a b-c` is `a_b_c` (lowercase; runs of other characters are one `_`).
fn clean(text: &str) -> String {
    let mut out = String::new();
    for c in text.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').to_string()
}

/// The Python regex `^(\d+(?:\.\d+)*(?:\.[a-z])?)[\s.]*(.*)`: the section
/// number with `_` for `.`, and the description.
fn section_number(part: &str) -> Option<(String, &str)> {
    let c: Vec<char> = part.chars().collect();
    let digits = |mut i: usize| {
        while i < c.len() && c[i].is_ascii_digit() {
            i += 1;
        }
        i
    };
    let mut i = digits(0);
    if i == 0 {
        return None;
    }
    while i + 1 < c.len() && c[i] == '.' && c[i + 1].is_ascii_digit() {
        i = digits(i + 1);
    }
    if i + 1 < c.len() && c[i] == '.' && c[i + 1].is_ascii_lowercase() {
        i += 2;
    }
    let num: String = c[..i].iter().collect::<String>().replace('.', "_");
    let mut j = i;
    while j < c.len() && (c[j].is_whitespace() || c[j] == '.') {
        j += 1;
    }
    let byte = part.char_indices().nth(j).map_or(part.len(), |(b, _)| b);
    Some((num, &part[byte..]))
}

/// The module path of a Rubi rule file, as the Python port's
/// `_make_output_path` names it: `.../IntegrationRules/1 Algebraic
/// functions/1.1 Binomial products/1.1.1 Linear/1.1.1.1 (a+b x)^m.m` is
/// `r_1_algebraic_functions/r_1_1_binomial_products/r_1_1_1_linear/r_1_1_1_1`.
fn output_path(file: &str) -> Option<Vec<String>> {
    let rel = file.split("Rubi/IntegrationRules/").nth(1)?;
    let parts: Vec<&str> = rel.split('/').filter(|p| !p.is_empty()).collect();
    let mut out = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let last = i + 1 == parts.len();
        let part = if last { part.trim_end_matches(".m") } else { part };
        match section_number(part) {
            Some((num, desc)) => {
                let desc = clean(desc);
                out.push(if last || desc.is_empty() { format!("r_{num}") } else { format!("r_{num}_{desc}") });
            }
            None => out.push(clean(part)),
        }
    }
    Some(out)
}

/// `If[TrueQ[$LoadShowSteps], <step rule>, <rule>]` is the plain rule (as
/// installed with `$LoadShowSteps` false).
fn unwrap_show_steps(e: &FF) -> &FF {
    if e.is("If") && e.args().len() == 3 && e.args()[2].is("SetDelayed") {
        return &e.args()[2];
    }
    e
}

/// The helper predicates defined in the rule files (`IntLinearQ`, ...) go to
/// `helpers.rs`, as utility functions the rules can call; definitions of one
/// name with different arities become one function dispatching on the arity.
fn write_helpers(order: &[String], by_name: &HashMap<String, (String, Vec<FF>)>, ctx: &mut Context, out: &Path) {
    let mut defs: BTreeMap<String, Vec<(usize, String)>> = BTreeMap::new();
    for name in order {
        for e in by_name.get(name).map(|(_, e)| e).into_iter().flatten() {
            let e = unwrap_show_steps(e);
            if !e.is("SetDelayed") || e.args().len() != 2 || e.args()[0].is("Int") {
                continue;
            }
            match translate_helper(&e.args()[0], &e.args()[1], ctx) {
                Ok((rust, arity, body)) => {
                    let list = defs.entry(rust).or_default();
                    if !list.iter().any(|(n, _)| *n == arity) {
                        list.push((arity, body));
                    }
                }
                Err(why) => eprintln!("  helper {} not translated: {why:?}", e.args()[0].head_name().unwrap_or("?")),
            }
        }
    }
    let mut code = String::from(
        "// AUTO-GENERATED by rubi-codegen -- DO NOT EDIT.\n//! The helper predicates defined in the Rubi rule files.\n#![allow(unused, nonstandard_style, clippy::all)]\nuse crate::prelude::*;\n\n",
    );
    for (rust, list) in &defs {
        let _ = writeln!(code, "pub fn {rust}(a: &[Basic]) -> R<Basic> {{");
        for (arity, body) in list {
            let _ = writeln!(code, "    if a.len() == {arity} {{ return (|| -> R<Basic> {{ {body} }})(); }}");
        }
        let _ = writeln!(code, "    Err(RubiError::Type(format!(\"{rust}: {{}} arguments\", a.len())))\n}}\n");
        ctx.utils.insert(rust.clone());
    }
    fs::write(out.join("helpers.rs"), code).expect("write helpers.rs");
    let _ = snake;
}

/// The crate of a section: `r_1_algebraic_functions` is `rubi-rules-r1`.
fn section_crate(section: &str) -> String {
    let number = section.trim_start_matches("r_").split('_').next().unwrap_or(section);
    format!("rubi-rules-r{number}")
}

/// The target size of a rule crate: `rustc` holds a whole crate in memory
/// while it checks it, so the rules are compiled as many small crates (about
/// 500 KB of source each, never across a section), which build in parallel
/// with a peak memory of about `-j` times that of one crate.
const CHUNK_BYTES: usize = 500_000;

/// A rule crate: consecutive rule files (module paths) of one section.
struct Chunk {
    name: String,
    section: String,
    files: Vec<Vec<String>>,
}

impl Chunk {
    fn dir(&self) -> &str {
        self.name.trim_start_matches("rubi-rules-")
    }
    fn ident(&self) -> String {
        self.name.replace('-', "_")
    }
}

/// The rule files packed into chunks, in load order within each section.
fn chunks(reports: &[ModuleReport]) -> Vec<Chunk> {
    let mut sections: Vec<String> = Vec::new();
    for r in reports {
        if !sections.contains(&r.path[0]) {
            sections.push(r.path[0].clone());
        }
    }
    let mut out = Vec::new();
    for sec in &sections {
        let mut groups: Vec<(usize, Vec<Vec<String>>)> = Vec::new();
        for r in reports.iter().filter(|r| r.path[0] == *sec) {
            match groups.last_mut() {
                Some((bytes, files)) if *bytes + r.bytes <= CHUNK_BYTES || files.is_empty() => {
                    *bytes += r.bytes;
                    files.push(r.path.clone());
                }
                _ => groups.push((r.bytes, vec![r.path.clone()])),
            }
        }
        let base = section_crate(sec);
        let single = groups.len() == 1;
        for (k, (_, files)) in groups.into_iter().enumerate() {
            let name = if single { base.clone() } else { format!("{base}-{:02}", k + 1) };
            out.push(Chunk { name, section: sec.clone(), files });
        }
    }
    out
}

/// The manifests and roots of the rule crates: `rubi-rules-base` (prelude,
/// helpers), one crate per chunk (its `lib.rs` includes the rule files of the
/// rules tree with `#[path]`, the tree is not moved), and the `rubi-rules`
/// facade depending on them all. Also the profiles of the root `Cargo.toml`.
fn write_crates(out: &Path, chunks: &[Chunk]) {
    let crates = out.parent().and_then(Path::parent).expect("crates/").to_path_buf();
    let dir = crates.join("rubi-rules-sections");
    if dir.exists() {
        fs::remove_dir_all(&dir).expect("remove the old rule crates");
    }
    let manifest = |name: &str, description: &str, path: &str, deps: &str| {
        format!(
            "# AUTO-GENERATED by rubi-codegen -- DO NOT EDIT.\n[package]\nname = \"{name}\"\ndescription = \"{description}\"\nversion.workspace = true\nedition.workspace = true\nlicense.workspace = true\nauthors.workspace = true\n\n[lib]\npath = \"{path}\"\n\n[dependencies]\n{deps}rubi-core.workspace = true\nsympy-extras-core.workspace = true\nomnimatch.workspace = true\n"
        )
    };
    let base_dir = dir.join("base");
    fs::create_dir_all(&base_dir).expect("base crate");
    fs::write(
        base_dir.join("Cargo.toml"),
        manifest("rubi-rules-base", "The prelude and helper predicates of the generated Rubi rules", "../../rubi-rules/src/base.rs", ""),
    )
    .expect("write base manifest");
    let mut facade_deps = String::from("rubi-rules-base = { path = \"../rubi-rules-sections/base\" }\n");
    let mut profiles = String::new();
    for name in ["rubi-rules", "rubi-rules-base"].into_iter().map(String::from).chain(chunks.iter().map(|c| c.name.clone())) {
        for (profile, opt) in [("dev", 0), ("release", 1)] {
            let _ = writeln!(profiles, "[profile.{profile}.package.{name}]\nopt-level = {opt}\ncodegen-units = 16\ndebug = 0");
        }
    }
    for c in chunks {
        let cdir = dir.join(c.dir());
        fs::create_dir_all(&cdir).expect("chunk crate");
        fs::write(
            cdir.join("Cargo.toml"),
            manifest(&c.name, &format!("Generated Rubi rules of {}", c.section), "lib.rs", "rubi-rules-base = { path = \"../base\" }\n"),
        )
        .expect("write chunk manifest");
        let mut lib = format!(
            "// AUTO-GENERATED by rubi-codegen -- DO NOT EDIT.\n//! Generated Rubi rules of `{}` ({} rule files of the rules tree).\n#![allow(unused, nonstandard_style, clippy::all)]\npub(crate) use rubi_rules_base::prelude;\n\n",
            c.section,
            c.files.len()
        );
        for f in &c.files {
            let _ = writeln!(lib, "#[path = \"../../rubi-rules/src/rules/{}.rs\"]\npub mod {};", f.join("/"), f.last().expect("a file"));
        }
        fs::write(cdir.join("lib.rs"), lib).expect("write chunk root");
        let _ = writeln!(facade_deps, "{} = {{ path = \"../rubi-rules-sections/{}\" }}", c.name, c.dir());
    }
    fs::write(
        crates.join("rubi-rules").join("Cargo.toml"),
        format!(
            "# AUTO-GENERATED by rubi-codegen -- DO NOT EDIT.\n[package]\nname = \"rubi-rules\"\ndescription = \"The Rubi integration rules, generated by rubi-codegen for rubi-core (DO NOT EDIT the sources)\"\nversion.workspace = true\nedition.workspace = true\nlicense.workspace = true\nauthors.workspace = true\n\n[dependencies]\n{facade_deps}rubi-core.workspace = true\n"
        ),
    )
    .expect("write rubi-rules manifest");
    // the profiles, between the markers of the root Cargo.toml
    let root = crates.parent().expect("the workspace").join("Cargo.toml");
    let text = fs::read_to_string(&root).expect("read Cargo.toml");
    let (begin, end) = ("# BEGIN rubi-codegen profiles\n", "# END rubi-codegen profiles\n");
    if let (Some(i), Some(j)) = (text.find(begin), text.find(end)) {
        let text = format!("{}{begin}{profiles}{}", &text[..i], &text[j..]);
        fs::write(&root, text).expect("write Cargo.toml");
    } else {
        eprintln!("  Cargo.toml has no rubi-codegen profile markers; profiles not written");
    }
}

/// The facade's module tree: `rules::r_4_trig_functions::r_4_1_sine::r_4_1_1`
/// re-exports the module of the chunk crate that compiles that file.
fn facade_tree(tree: &BTreeMap<Vec<String>, Vec<String>>, owner: &HashMap<Vec<String>, String>, dir: &[String], depth: usize, out: &mut String) {
    let pad = "    ".repeat(depth);
    for child in tree.get(dir).into_iter().flatten() {
        let mut path = dir.to_vec();
        path.push(child.clone());
        if tree.contains_key(&path) {
            let _ = writeln!(out, "{pad}pub mod {child} {{");
            facade_tree(tree, owner, &path, depth + 1, out);
            let _ = writeln!(out, "{pad}}}");
        } else if let Some(krate) = owner.get(&path) {
            let _ = writeln!(out, "{pad}pub use {krate}::{child};");
        }
    }
}

struct ModuleReport {
    name: String,
    file: String,
    path: Vec<String>,
    bytes: usize,
    translated: usize,
    skipped: usize,
}

fn main() {
    let args = parse_args();
    let json_path = args.rubi.join("rubi_fullformlist_results.json");
    let order = load_order(&args.rubi.join("Rubi").join("Rubi.m"));
    eprintln!("{} modules in the Rubi.m load order", order.len());
    let mut ctx = Context { utils: scan_utils(&args.utils), shared: Default::default() };
    eprintln!("{} utility functions in {}", ctx.utils.len(), args.utils.display());

    let text = fs::read_to_string(&json_path).unwrap_or_else(|e| panic!("{}: {e}", json_path.display()));
    let entries: serde_json::Value = serde_json::from_str(&text).expect("JSON");
    let mut by_name: HashMap<String, (String, Vec<FF>)> = HashMap::new();
    for entry in entries.as_array().expect("a list of files") {
        let file = entry["file"].as_str().unwrap_or("");
        let base = file.rsplit('/').next().unwrap_or(file).trim_end_matches(".m").to_string();
        let exprs: Vec<FF> = entry["expressions"]
            .as_array()
            .map(|a| a.iter().filter_map(|e| FF::from_json(e).ok()).collect())
            .unwrap_or_default();
        // a file under Rubi/IntegrationRules (the one Rubi.m loads) wins over
        // a namesake elsewhere (IntegrationRuleNotebooks); else the first one
        let loaded = file.contains("Rubi/IntegrationRules/");
        match by_name.get(&base) {
            Some((f, _)) if f.contains("Rubi/IntegrationRules/") || !loaded => {}
            _ => {
                by_name.insert(base, (file.to_string(), exprs));
            }
        }
    }

    fs::create_dir_all(&args.out).expect("output directory");
    // the generated tree is rewritten from scratch
    let rules_dir = args.out.join("rules");
    if rules_dir.exists() {
        fs::remove_dir_all(&rules_dir).expect("remove the old rules");
    }
    write_helpers(&order, &by_name, &mut ctx, &args.out);
    let mut taken: HashSet<Vec<String>> = HashSet::new();
    // directory (as a module path) -> its child modules, in order
    let mut tree: BTreeMap<Vec<String>, Vec<String>> = BTreeMap::new();
    let mut reports = Vec::new();
    let mut missing: BTreeMap<String, usize> = BTreeMap::new();
    let mut forms: BTreeMap<String, usize> = BTreeMap::new();
    let mut mod_rs = String::from(
        "// AUTO-GENERATED by rubi-codegen -- DO NOT EDIT.\n//! The Rubi rules, one module per Rubi rule file, in `Rubi.m` load order\n//! (generated by `rubi-codegen` from `rubi_fullformlist_results.json`).\n\n#![allow(clippy::all)]\n\npub use rubi_rules_base::{helpers, prelude};\n\n",
    );
    let mut all = String::from("/// Every rule, in Rubi's priority order.\npub fn all_rules() -> Vec<&'static rubi_core::rule::Rule> {\n    let mut v = Vec::new();\n");

    for name in &order {
        let Some((json_file, exprs)) = by_name.get(name) else {
            eprintln!("  missing from the JSON: {name}");
            continue;
        };
        let Some(mut path) = output_path(json_file) else {
            eprintln!("  not under IntegrationRules: {json_file}");
            continue;
        };
        let base = path.last().expect("a file").clone();
        let mut k = 1;
        while taken.contains(&path) {
            k += 1;
            *path.last_mut().expect("a file") = format!("{base}_{k}");
        }
        taken.insert(path.clone());
        for depth in 0..path.len() {
            let children = tree.entry(path[..depth].to_vec()).or_default();
            if !children.contains(&path[depth]) {
                children.push(path[depth].clone());
            }
        }
        let file = path.join("/");
        ctx.shared.borrow_mut().clear();
        let selected = args.filter.as_ref().is_none_or(|f| name.starts_with(f.as_str()));
        let mut code = String::new();
        let mut entries_code = Vec::new();
        let (mut translated, mut skipped) = (0, 0);
        let mut number = 0;
        for e in exprs {
            let e = unwrap_show_steps(e);
            if !e.is("SetDelayed") || e.args().len() != 2 {
                continue;
            }
            number += 1;
            if !selected {
                continue;
            }
            let (lhs, rhs) = (&e.args()[0], &e.args()[1]);
            let fixed;
            let rhs = if ERRATA.iter().any(|(m, n)| name.starts_with(m) && *n == number) {
                fixed = int_in_subst(rhs);
                &fixed
            } else {
                rhs
            };
            match translate_rule(lhs, rhs, number, &ctx) {
                Ok(rule) => {
                    translated += 1;
                    let _ = writeln!(code, "// Rule {number}\n{}", rule.items);
                    entries_code.push(rule.entry);
                }
                Err(Skip::NotIntRule) => {
                    let _ = writeln!(code, "// Rule {number}: not an integration rule (a definition of {})\n", lhs.head_name().unwrap_or("?"));
                }
                Err(reason) => {
                    skipped += 1;
                    let why = match &reason {
                        Skip::Missing(f) => {
                            *missing.entry(f.clone()).or_default() += 1;
                            format!("missing utility function {f}")
                        }
                        Skip::Form(f) => {
                            let key: String = f.chars().take(60).collect();
                            *forms.entry(key).or_default() += 1;
                            format!("unsupported form: {f}")
                        }
                        Skip::NotIntRule => unreachable!(),
                    };
                    let shown: String = format!("{lhs} := {rhs}").chars().take(300).collect();
                    let _ = writeln!(code, "// Rule {number}: SKIPPED ({why})\n//   {}\n", shown.replace('\n', " "));
                }
            }
        }
        let header = format!(
            "// AUTO-GENERATED by rubi-codegen -- DO NOT EDIT.\n// Source: {name}.m\n// {translated} rules translated, {skipped} skipped.\n#![allow(unused, nonstandard_style, clippy::all)]\nuse crate::prelude::*;\n\npub const MODULE: &str = {name:?};\n\n"
        );
        let rules = format!("pub static RULES: &[Rule] = &[\n    {}\n];\n", entries_code.join(",\n    "));
        let target = rules_dir.join(format!("{file}.rs"));
        fs::create_dir_all(target.parent().expect("a directory")).expect("rule directory");
        let content = format!("{header}{code}{rules}");
        fs::write(&target, &content).expect("write module");
        let _ = writeln!(all, "    v.extend(rules::{}::RULES.iter());", path.join("::"));
        reports.push(ModuleReport { name: name.clone(), file, path: path.clone(), bytes: content.len(), translated, skipped });
    }
    all.push_str("    v\n}\n");
    // the rules compile as chunk crates (no mod.rs: the chunk roots include
    // the files, and the facade rebuilds the module tree)
    let chunks = chunks(&reports);
    write_crates(&args.out, &chunks);
    let mut owner: HashMap<Vec<String>, String> = HashMap::new();
    for c in &chunks {
        for f in &c.files {
            owner.insert(f.clone(), c.ident());
        }
    }
    let mut rules_mod = String::from("/// The rules, one module per Rubi rule file (compiled in the chunk crates of\n/// `crates/rubi-rules-sections`).\npub mod rules {\n");
    facade_tree(&tree, &owner, &[], 1, &mut rules_mod);
    rules_mod.push_str("}\n\n");
    mod_rs.push_str(&rules_mod);
    mod_rs.push_str(&all);
    fs::write(args.out.join("lib.rs"), mod_rs).expect("write lib.rs");
    fs::write(args.out.join("base.rs"), "// AUTO-GENERATED by rubi-codegen -- DO NOT EDIT.\n//! What the section crates share: the prelude and the helper predicates.\n\npub mod helpers;\npub mod prelude;\n").expect("write base.rs");

    // the report
    let total_t: usize = reports.iter().map(|r| r.translated).sum();
    let total_s: usize = reports.iter().map(|r| r.skipped).sum();
    let mut rep = format!(
        "# rubi-codegen report\n\nAUTO-GENERATED by rubi-codegen -- DO NOT EDIT.\n\n**{total_t} rules translated, {total_s} skipped** ({} modules).\n\n## Missing utility functions\n\nPort these into `crates/rubi-core/src/utils` (as `pub fn snake_name(a: &[Basic]) -> R<Basic>`) and re-run the generator. Count = rules blocked by it (as the first missing function met).\n\n| function | rules |\n|---|---|\n",
        reports.len()
    );
    let mut ms: Vec<_> = missing.into_iter().collect();
    ms.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (f, n) in ms {
        let _ = writeln!(rep, "| `{f}` | {n} |");
    }
    rep.push_str("\n## Unsupported forms\n\n| form | rules |\n|---|---|\n");
    let mut fs_: Vec<_> = forms.into_iter().collect();
    fs_.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    for (f, n) in fs_ {
        let _ = writeln!(rep, "| `{}` | {n} |", f.replace('|', "\\|"));
    }
    rep.push_str("\n## Modules\n\n| module | file | translated | skipped |\n|---|---|---|---|\n");
    for r in &reports {
        let _ = writeln!(rep, "| {} | `{}` | {} | {} |", r.name, r.file, r.translated, r.skipped);
    }
    fs::write(args.out.join("REPORT.md"), rep).expect("write report");
    eprintln!("{total_t} rules translated, {total_s} skipped; see {}", args.out.join("REPORT.md").display());
}

/// Rules whose Rubi source lacks the `Int` in `Subst[Int[F[d*(a + b*x)], x],
/// x, Log[c*x^n]]` (it substitutes the integrand itself, a wrong result):
/// (module, rule number).
const ERRATA: &[(&str, usize)] = &[("8.1 Error functions", 52), ("8.3 Exponential integral functions", 21)];

/// `rhs` with `Subst[Int[e, x], x, v]` for each `Subst[e, x, v]`.
fn int_in_subst(rhs: &FF) -> FF {
    match rhs {
        FF::Node(head, args) => {
            let args: Vec<FF> = args.iter().map(int_in_subst).collect();
            if rhs.is("Subst") && args.len() == 3 && !args[0].is("Int") {
                let int = FF::Node(Box::new(FF::Atom("Int".into())), vec![args[0].clone(), args[1].clone()]);
                return FF::Node(head.clone(), vec![int, args[1].clone(), args[2].clone()]);
            }
            FF::Node(head.clone(), args)
        }
        other => other.clone(),
    }
}
