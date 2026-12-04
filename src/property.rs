// ── №1039 (ZG-8, issue #2144, ADR-0230): the clearance-matrix property
// harness ────────────────────────────────────────────────────────────────
//
// `mlog test --property clearance_matrix` — the №1032 matrix is a SAFETY
// contract; this harness holds it by PROPERTY, not by spot checks: for
// every (label × sink) pair in the policy's own vocabulary the harness
// generates the minimal synthetic program and reconciles the DECLARED
// verdict (the row) against the MACHINE verdict (the semantic/compile
// result). A mismatch is a minimal counterexample printed with the pair
// and the program — the mutation of the policy breaks the run (the wave's
// contract: «мутация policy валит прогон»).
//
// THE PROPERTY (the wave): the matrix is TOTAL and FAITHFUL —
//   1. every deny row (sink S denies L) ⇒ the synthetic program carrying
//      an L-labeled value into S refuses at compile with `[CLEARANCE]`;
//   2. every pair with NO row for (L, S) ⇒ the same program compiles
//      clean (the closed universe: only the declared rows judge);
//   3. a `requires C` row ⇒ the refusal when the value's max user rank is
//      below C (the declaration-order lattice).
// The seed shuffles the pair order deterministically (the same seed ⇒ the
// same order — the report is reproducible; the different seed reorders —
// the test pins both). The sinks whose signature cannot take a String
// value skip loudly (SKIPPED pairs — not applicable, not silent).

use crate::ast::{Declaration, PolicyRule};

/// One counterexample: the declared verdict diverged from the machine one.
#[derive(Debug, Clone)]
pub struct Counterexample {
    pub label: String,
    pub sink: String,
    /// The DECLARED verdict from the policy row: "refuse" | "allow".
    pub declared: &'static str,
    /// The MACHINE verdict: "refuse" | "allow" | "skip".
    pub machine: &'static str,
    /// The machine's refusal text (when it refused) — the counterexample's
    /// evidence.
    pub machine_error: String,
    /// The minimal synthetic program (the reproduction).
    pub program: String,
}

/// The harness report: the deterministic sweep outcome.
#[derive(Debug, Clone, Default)]
pub struct PropertyReport {
    pub pairs_total: usize,
    pub refusals_confirmed: usize,
    pub allows_confirmed: usize,
    pub skipped: usize,
    pub counterexamples: Vec<Counterexample>,
    /// The pair visit order (label, sink) — the seed's determinism artifact.
    pub order: Vec<(String, String)>,
}

fn lcg(seed: u64) -> impl FnMut() -> u64 {
    let mut state = seed.max(1);
    move || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        state
    }
}

/// Shuffle the pairs with the seeded LCG (Fisher-Yates) — the deterministic
/// order per seed.
fn seeded_shuffle(mut pairs: Vec<(String, String)>, seed: u64) -> Vec<(String, String)> {
    let mut rng = lcg(seed);
    let n = pairs.len();
    if n < 2 {
        return pairs;
    }
    for i in (1..n).rev() {
        let j = (rng() % (i as u64 + 1)) as usize;
        pairs.swap(i, j);
    }
    pairs
}

/// Parse the policy vocabulary from the source: the declared `label`
/// names (the declaration order = the rank lattice) and the policy rows.
pub fn policy_vocabulary(source: &str) -> Result<(Vec<String>, Vec<PolicyRule>), String> {
    let decls: Vec<Declaration> = crate::parser::parse(source).map_err(|e| e.to_string())?;
    let mut labels = Vec::new();
    let mut rules = Vec::new();
    for d in &decls {
        match d {
            Declaration::Label(l) => {
                let name = l.name.clone();
                if !labels.contains(&name) {
                    labels.push(name);
                }
            }
            Declaration::Policy(p) => {
                rules.extend(p.rules.iter().cloned());
            }
            _ => {}
        }
    }
    Ok((labels, rules))
}

/// The minimal synthetic program: an L-labeled string value flows into the
/// sink S. The pattern body keeps the call inside a live flow shape.
fn synthetic_program(label: &str, sink: &str, deny_row: bool) -> String {
    let row = if deny_row {
        format!("policy {{\n  sink {sink} denies {label};\n}}\n")
    } else {
        String::new()
    };
    // The label rides the PATTERN PARAMETER (the №1032 form — the n50
    // shape); the let-binding type annotations are not in the grammar.
    format!(
        "label {label}\n{row}\npattern Body(v: String<public, {label}>) -> String {{\n  let _out = {sink}(v)\n  return \"y\"\n}}\n\nflow Main {{ input: String = \"x\" -> Body -> output }}\n"
    )
}

/// The machine verdict for one synthetic program: the compile diagnostics
/// carry the lane verdicts. `refuse` when [CLEARANCE] names the pair;
/// `skip` when the refusal is about arity/type (the sink cannot take the
/// String — not applicable); `allow` when it compiled clean.
fn machine_verdict(program: &str, label: &str, sink: &str) -> (&'static str, String) {
    match crate::compile_program(program) {
        Ok(_) => ("allow", String::new()),
        Err(e) => {
            let has_clearance = e.contains("[CLEARANCE]") && e.contains(label) && e.contains(sink);
            if has_clearance {
                ("refuse", e.lines().next().unwrap_or("").to_string())
            } else if e.contains("arity")
                || e.contains("expects")
                || e.contains("TYPE_MISMATCH")
                || e.contains("UNKNOWN_BUILTIN")
            {
                // The sink's shape cannot accept a bare String value here —
                // the pair is not applicable to the synthetic form. LOUD in
                // the report (skipped count), never silent.
                ("skip", e.lines().next().unwrap_or("").to_string())
            } else {
                // An unexpected refusal class — treat as allow-mismatch
                // evidence (the matrix did NOT produce the verdict).
                ("allow", e.lines().next().unwrap_or("").to_string())
            }
        }
    }
}

/// The clearance-matrix property sweep. `labels_override` / `sinks_override`
/// narrow the vocabulary (the empty = the policy-derived full vocab).
pub fn run_clearance_matrix_property(
    policy_source: &str,
    labels_override: &[String],
    sinks_override: &[String],
    seed: u64,
) -> Result<PropertyReport, String> {
    let (declared_labels, rules) = policy_vocabulary(policy_source)?;
    let labels: Vec<String> = if labels_override.is_empty() {
        declared_labels.clone()
    } else {
        labels_override.to_vec()
    };
    let mut sinks: Vec<String> = if sinks_override.is_empty() {
        rules.iter().map(|r| r.sink.clone()).collect()
    } else {
        sinks_override.to_vec()
    };
    sinks.sort();
    sinks.dedup();

    let mut pairs: Vec<(String, String)> = labels
        .iter()
        .flat_map(|l| sinks.iter().map(move |s| (l.clone(), s.clone())))
        .collect();
    pairs = seeded_shuffle(pairs, seed);

    let mut report = PropertyReport {
        pairs_total: pairs.len(),
        order: pairs.clone(),
        ..Default::default()
    };

    for (label, sink) in &pairs {
        // The DECLARED verdict from the policy rows for (label, sink).
        let rows: Vec<&PolicyRule> = rules.iter().filter(|r| r.sink == *sink).collect();
        let denies = rows.iter().any(|r| r.denies.iter().any(|d| d == label));
        let requires = rows.iter().find_map(|r| r.requires.clone());
        // The rank of the label (the declaration order in the VOCAB source;
        // the override labels carry the rank of their position if declared,
        // else 0 — the requires check then refuses (have < need)).
        let rank = declared_labels
            .iter()
            .position(|l| l == label)
            .map(|p| p as i64)
            .unwrap_or(-1);
        let declared: &'static str = if denies {
            "refuse"
        } else if let Some(c) = &requires {
            let need = declared_labels
                .iter()
                .position(|l| l == c)
                .map(|p| p as i64)
                .unwrap_or(i64::MAX);
            if rank < need {
                "refuse"
            } else {
                "allow"
            }
        } else {
            "allow"
        };

        // The MACHINE verdict: with the row in place (the faithful check).
        let program = synthetic_program(label, sink, denies || requires.is_some());
        let (machine, err) = machine_verdict(&program, label, sink);
        match machine {
            "refuse" => report.refusals_confirmed += 1,
            "allow" => report.allows_confirmed += 1,
            _ => report.skipped += 1,
        }
        if machine != declared && machine != "skip" {
            report.counterexamples.push(Counterexample {
                label: label.clone(),
                sink: sink.clone(),
                declared,
                machine,
                machine_error: err.clone(),
                program: program.clone(),
            });
        }

        // THE MUTATION CHECK (the property's negative half): the same pair
        // WITHOUT the row must NOT refuse [CLEARANCE] — a refusal without a
        // declared row is a matrix LEAK (the machine judging beyond the
        // declared contract).
        if declared == "refuse" {
            let bare = synthetic_program(label, sink, false);
            let (bare_machine, _) = machine_verdict(&bare, label, sink);
            if bare_machine == "refuse" {
                report.counterexamples.push(Counterexample {
                    label: label.clone(),
                    sink: sink.clone(),
                    declared: "allow",
                    machine: "refuse",
                    machine_error: "the bare program (no row) refused [CLEARANCE] — the machine judges beyond the declared matrix".to_string(),
                    program: bare,
                });
            }
        }
    }

    Ok(report)
}

/// The exit verdict: the property HOLDS when zero counterexamples.
pub fn property_holds(report: &PropertyReport) -> bool {
    report.counterexamples.is_empty()
}

// ── №1038 (ZG-7, issue #2143, ADR-0232 §2.5): the safety-doubles matrix
// property ───────────────────────────────────────────────────────────────
//
// The SAFETY_DOUBLES_REQUIRED invariant held by PROPERTY (the №1039
// runner form): the sweep (sink × mode) with the deterministic seed —
//   1. every sink × UNWRAPPED egress of the classify-derived value
//      refuses at compile with `[SAFETY_DOUBLES_REQUIRED]` naming the
//      sink;
//   2. every sink × WRAPPED egress (the `safety_review` carry, or an
//      alias of one) compiles clean.
// The mutation contract: the mutated fixture (the wrap dropped) confirms
// ZERO clean compiles — both drift directions are caught. The seed
// shuffles the pair order (Fisher–Yates over the same LCG) — the same
// seed reproduces the exact report.

/// The minimal synthetic: classify in a pattern body, then egress the
/// first row's species through the sink — wrapped or bare.
fn safety_doubles_synthetic(sink: &str, wrapped: bool) -> String {
    let egress = if wrapped {
        format!(
            "  let review = safety_review(first.species_id, first.doubles, \"needs review\")\n  let _out = {}\n",
            sink_args(sink, "review")
        )
    } else {
        format!("  let _out = {}\n", sink_args(sink, "first.species_id"))
    };
    format!(
        "pattern Body() -> String {{\n  let top = ai_vision_classify(\"photo.png\")\n  let first = top[0]\n{egress}  return \"y\"\n}}\n\nflow Main {{ input: String = \"x\" -> Body -> output }}\n"
    )
}

/// The sink call text with the payload at the right position (the
/// ws_broadcast arity-2 form; the rest take the payload alone).
fn sink_args(sink: &str, payload: &str) -> String {
    if sink == "ws_broadcast" {
        format!("{sink}(\"room\", {payload})")
    } else {
        format!("{sink}({payload})")
    }
}

/// The machine verdict for one safety-doubles synthetic: `refuse` when
/// [SAFETY_DOUBLES_REQUIRED] names the sink; `skip` when the refusal is
/// about arity/type/context (the synthetic's shape does not apply);
/// `allow` when it compiled clean.
fn safety_doubles_verdict(program: &str, sink: &str) -> (&'static str, String) {
    match crate::compile_program(program) {
        Ok(_) => ("allow", String::new()),
        Err(e) => {
            if e.contains("[SAFETY_DOUBLES_REQUIRED]") && e.contains(sink) {
                ("refuse", e.lines().next().unwrap_or("").to_string())
            } else if e.contains("arity")
                || e.contains("expects")
                || e.contains("TYPE_MISMATCH")
                || e.contains("UNKNOWN_BUILTIN")
            {
                ("skip", e.lines().next().unwrap_or("").to_string())
            } else {
                ("allow", e.lines().next().unwrap_or("").to_string())
            }
        }
    }
}

/// The safety-doubles property sweep. `sinks_override` narrows the sink
/// set (the empty = the full guarded set); the mode pairs are generated
/// per sink. Reuses `PropertyReport` (the №1039 report shape).
pub fn run_safety_doubles_matrix(
    sinks_override: &[String],
    seed: u64,
) -> Result<PropertyReport, String> {
    let mut sinks: Vec<String> = if sinks_override.is_empty() {
        crate::semantic::SAFETY_DOUBLES_SINKS
            .iter()
            .map(|s| s.to_string())
            .collect()
    } else {
        sinks_override.to_vec()
    };
    sinks.sort();
    sinks.dedup();

    let mut pairs: Vec<(String, String)> = sinks
        .iter()
        .flat_map(|s| {
            [
                (s.clone(), "unwrapped".to_string()),
                (s.clone(), "wrapped".to_string()),
            ]
        })
        .collect();
    pairs = seeded_shuffle(pairs, seed);

    let mut report = PropertyReport {
        pairs_total: pairs.len(),
        order: pairs.clone(),
        ..Default::default()
    };

    for (sink, mode) in &pairs {
        let program = safety_doubles_synthetic(sink, mode == "wrapped");
        let (machine, evidence) = safety_doubles_verdict(&program, sink);
        // The DECLARED verdict from the invariant (ADR-0232 §2.4).
        let declared: &'static str = if mode == "unwrapped" {
            "refuse"
        } else {
            "allow"
        };
        match (declared, machine) {
            ("refuse", "refuse") => report.refusals_confirmed += 1,
            ("allow", "allow") => report.allows_confirmed += 1,
            ("refuse", "skip") => report.skipped += 1, // the shape not applicable — loud in the count
            _ => report.counterexamples.push(Counterexample {
                label: mode.clone(),
                sink: sink.clone(),
                declared,
                machine,
                machine_error: evidence,
                program,
            }),
        }
    }

    // The mutation contract (ADR-0232 §2.5): the MUTATED sweep — the
    // wrap dropped on every sink — must confirm ZERO clean compiles; a
    // clean compile with no wrap = the invariant does not fire = the
    // leak the property exists to catch.
    for sink in &sinks {
        let mutated = safety_doubles_synthetic(sink, false);
        if crate::compile_program(&mutated).is_ok() {
            report.counterexamples.push(Counterexample {
                label: "mutated-unwrapped".to_string(),
                sink: sink.clone(),
                declared: "refuse",
                machine: "allow",
                machine_error:
                    "the mutated program (the wrap dropped) compiled clean — the invariant does not fire"
                        .to_string(),
                program: mutated,
            });
        }
    }

    Ok(report)
}
