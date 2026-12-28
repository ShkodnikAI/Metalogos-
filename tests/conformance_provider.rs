// ── Naryad №1092 (issue #2281, wave N-1, P2): the N2 conformance set ──
//
// conformance/provider/ — the machine-readable case battery of niche C5
// (the provider-agnostic LLM layer + the degradation ladder,
// docs/spec/provider-contract.md v0.1). The cases are DATA: this runner
// knows NO expectations outside the case files — every `expect` lives in
// the YAML, and a silent pass of a negative is the RUNNER'S failure
// (SILENT PASS — the fail-closed posture of the spec's refusal set).
//
// The reference implementation driven here: the provider layer
// `src/llm.rs` (Provider — the closed roster, the mock lane, the
// local-first predicate, the error taxonomy classifiers, LlmUsageTracker
// — the one health SSOT, SmartRouter — the ladder loop's SSOT) and the
// backend registry `src/backends.rs` (BACKEND_REGISTRY, the LLM-class
// entries with their license classes), plus the OFFLINE_SUITE registry
// `scripts/ci/gate_039_goals.txt` (№881 — the machine fact the spec's
// offline guarantee reads). The live ladder pin is
// `tests/naryad_336_backend_ladder.rs` — this battery pins the FORMAT
// contract seams, not the loop.
//
// The battery: 32 cases (17 positive/boundary + 15 negative) — the case
// count is only-up (the conformance/provider/README.md contract; the
// plan's ≥50-per-set metric is the year-scale N2 line, not this first
// battery). №1133 (gh#2347, wave COL-1 — naryad 4 of 4) added the
// colibri cases: the loud refusal without the engine, the registered
// dispatch target, the teacher-gate green path (№975), the colibri-
// shaped error taxonomy, the stateless lane contract (the LRU cold/warm
// spread is PERFORMANCE, not correctness; the KV-cache persistence is
// the ENGINE's statefulness — no silent warmth in the lane contract),
// and the negatives (the silent-fallback claim, the non-Osi teacher
// claims).

#![allow(clippy::disallowed_methods)]

use metalogos::ast::Declaration;
use metalogos::backends::{
    distill_teacher_gate_for, find_by_name, find_by_weights_id_ci, BackendClass, ShaPin,
    BACKEND_REGISTRY,
};
use metalogos::llm::{
    external_llm_declared, is_client_error, is_forbidden, mock_llm_requested, mock_response,
    LlmBackend, LlmUsageTracker, Provider, RealLlm, SmartRouter,
};
use metalogos::parser;
use serde::Deserialize;
use serde_yaml::Value as Yaml;
use std::path::{Path, PathBuf};

/// The recorded only-up floor of the set (README v4: 34 cases —
/// №1153 added the offline-contract local-pair cases over v2; №1154
/// added the content-addressed cache pair over v3).
const CASE_FLOOR: usize = 34;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    // the spec_norm citation stays YAML-ONLY: the runner never reads it
    op: String,
    #[serde(default)]
    prompt: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    prompt_a: Option<String>,
    #[serde(default)]
    prompt_b: Option<String>,
    #[serde(default)]
    word: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    provider: Option<String>,
    #[serde(default)]
    mlog: Option<String>,
    #[serde(default)]
    registry: Option<String>,
    #[serde(default)]
    threshold: Option<u32>,
    #[serde(default)]
    failures: Option<u32>,
    #[serde(default)]
    claimed_floor_bp: Option<u32>,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    env: Vec<EnvVar>,
    #[serde(default)]
    probes: Vec<Yaml>,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct EnvVar {
    name: String,
    value: String,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    #[serde(default)]
    llm_count: Option<usize>,
    #[serde(default)]
    default_model: Option<String>,
    #[serde(default)]
    entries: Vec<Yaml>,
    #[serde(default)]
    contains: Vec<String>,
    #[serde(default)]
    deterministic: Option<bool>,
    #[serde(default)]
    marker_prefix: Option<String>,
    #[serde(default)]
    hex_body: Option<bool>,
    #[serde(default)]
    available_below_threshold: Option<bool>,
    #[serde(default)]
    available_at_threshold: Option<bool>,
    #[serde(default)]
    checks: Option<usize>,
    #[serde(default)]
    offline_rows: Option<usize>,
    #[serde(default)]
    floor_bp: Option<u32>,
    #[serde(default)]
    covered: Option<bool>,
}

// ── the env seam (each case pins its own surface, then restores) ───────

fn set_env(name: &str, value: Option<&str>) {
    match value {
        Some(v) => std::env::set_var(name, v),
        None => std::env::remove_var(name),
    }
}

fn with_env_vars<T>(vars: &[EnvVar], f: impl FnOnce() -> T) -> T {
    let mut saved: Vec<(String, Option<String>)> = Vec::new();
    for v in vars {
        saved.push((v.name.clone(), std::env::var(&v.name).ok()));
        set_env(&v.name, Some(&v.value));
    }
    let out = f();
    for (name, prev) in saved {
        set_env(&name, prev.as_deref());
    }
    out
}

// ── the probe extraction (the ops carry their own shapes) ──────────────

fn probe_str(p: &Yaml, key: &str) -> String {
    p.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key))
        .to_string()
}

fn probe_bool(p: &Yaml, key: &str) -> bool {
    p.get(key)
        .and_then(|v| v.as_bool())
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key))
}

// ── the registry file reader (the OFFLINE_SUITE machine fact, №881) ────

fn read_offline_registry(path: &str) -> Result<(usize, usize, u32), String> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("the offline registry {} is unreadable: {}", path, e))?;
    let checks = text.lines().filter(|l| l.starts_with("check ")).count();
    let offline = text
        .lines()
        .filter(|l| l.starts_with("check ") && l.contains("offline=yes"))
        .count();
    // the floor record: the only-up floor lives on the OFFLINE_SUITE line
    let floor = text
        .lines()
        .find(|l| l.contains("OFFLINE_SUITE") && l.contains("bp"))
        .and_then(|l| {
            l.split(|c: char| !c.is_ascii_digit())
                .find(|tok| tok.len() == 4 && tok.starts_with('8'))
        })
        .and_then(|tok| tok.parse::<u32>().ok())
        .ok_or_else(|| "the offline registry carries no 8000 bp floor record".to_string())?;
    Ok((checks, offline, floor))
}

// ── the ladder seam (the parsed `llm {}` block drives SmartRouter) ─────

fn router_from_mlog(mlog: &str) -> Result<SmartRouter, String> {
    let declarations = parser::parse(mlog).map_err(|e| format!("parse error: {}", e))?;
    let decl = declarations
        .iter()
        .find_map(|d| match d {
            Declaration::LlmConfig(cfg) => Some(cfg),
            _ => None,
        })
        .ok_or_else(|| "the snippet carries no `llm {}` block".to_string())?;
    Ok(SmartRouter::from_config(decl))
}

/// The three declaration surfaces the local-first predicate reads —
/// cleared before each probe so a probe answers for ITSELF only.
const LOCAL_FIRST_SURFACES: [&str; 3] = [
    "METALOGOS_LLM_PROVIDER",
    "METALOGOS_API_KEY",
    "METALOGOS_OPENAI_BASE_URL",
];

// ── the op dispatch: Ok(detail) = the format answered as the case
// expects, Err(msg) = the format refused (or diverged). The VERDICT
// MATRIX at the bottom decides pass/fail. ──────────────────────────────

fn run_case(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        // ── the positives ──────────────────────────────────────────────
        "roster" => {
            for p in &case.probes {
                let word = probe_str(p, "provider_word");
                let out = with_env_vars(
                    &[EnvVar {
                        name: "METALOGOS_LLM_PROVIDER".into(),
                        value: word.clone(),
                    }],
                    || {
                        let prov = Provider::from_env();
                        let member = format!("{:?}", prov);
                        if member != probe_str(p, "member") {
                            return Err(format!("the roster member diverged: {}", member));
                        }
                        if prov.default_model() != probe_str(p, "default_model") {
                            return Err(format!(
                                "the default model diverged: {}",
                                prov.default_model()
                            ));
                        }
                        if !prov
                            .endpoint()
                            .starts_with(&probe_str(p, "endpoint_prefix"))
                        {
                            return Err(format!("the endpoint diverged: {}", prov.endpoint()));
                        }
                        if prov.requires_api_key() != probe_bool(p, "requires_api_key") {
                            return Err("the api-key requirement diverged".into());
                        }
                        Ok(())
                    },
                );
                out?;
            }
            Ok("the roster members answer per the contract".into())
        }
        "registry_llm_entries" => {
            let llm: Vec<_> = BACKEND_REGISTRY
                .iter()
                .filter(|e| e.class == BackendClass::Llm)
                .collect();
            let want = case.expect.llm_count.ok_or_else(|| {
                "case bug: registry_llm_entries needs expect.llm_count".to_string()
            })?;
            if llm.len() != want {
                return Err(format!("the LLM-entry count diverged: {}", llm.len()));
            }
            for (entry, want_entry) in llm.iter().zip(case.expect.entries.iter()) {
                if entry.name != probe_str(want_entry, "name") {
                    return Err(format!(
                        "the LLM entry name diverged: {} vs {}",
                        entry.name,
                        probe_str(want_entry, "name")
                    ));
                }
                let lic = format!("{:?}", entry.license);
                if lic != probe_str(want_entry, "license") {
                    return Err(format!(
                        "the license class diverged: {} carries {}",
                        entry.name, lic
                    ));
                }
            }
            Ok(format!(
                "the registry carries {} LLM entries with the license classes",
                llm.len()
            ))
        }
        "mock_determinism" => {
            let prompt = case
                .prompt
                .as_ref()
                .ok_or_else(|| "case bug: mock_determinism needs prompt".to_string())?;
            let a = mock_response(prompt);
            let b = mock_response(prompt);
            let deterministic = a == b;
            if deterministic != case.expect.deterministic.unwrap_or(true) {
                return Err(format!(
                    "the cache determinism diverged: same request → {} then {}",
                    a, b
                ));
            }
            Ok(format!("the same request answered {}", a))
        }
        "mock_marker" => {
            let prompt = case
                .prompt
                .as_ref()
                .ok_or_else(|| "case bug: mock_marker needs prompt".to_string())?;
            let answer = mock_response(prompt);
            let prefix =
                case.expect.marker_prefix.as_deref().ok_or_else(|| {
                    "case bug: mock_marker needs expect.marker_prefix".to_string()
                })?;
            if !answer.starts_with(prefix) {
                return Err(format!(
                    "the local answer is not VISIBLE as local: {}",
                    answer
                ));
            }
            if case.expect.hex_body.unwrap_or(false) {
                let body = answer.trim_start_matches(prefix).trim_end_matches(']');
                if body.is_empty() || !body.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err(format!(
                        "the marker body is not the stable hash form: {}",
                        answer
                    ));
                }
            }
            Ok(format!("the marker rides in the value: {}", answer))
        }
        "unconfigured_refusal" => {
            let text = metalogos::llm::unconfigured_llm_error();
            for surface in &case.expect.contains {
                if !text.contains(surface.as_str()) {
                    return Err(format!(
                        "the configuration refusal does not name `{}`: {}",
                        surface, text
                    ));
                }
            }
            Ok("the refusal names every configuration surface".into())
        }
        "local_first" => {
            for p in &case.probes {
                let declared_expected = probe_bool(p, "declared");
                // clear the three surfaces so the probe answers for itself
                for surface in LOCAL_FIRST_SURFACES {
                    set_env(surface, None);
                }
                if let Some(map) = p.get("set").and_then(|m| m.as_mapping()) {
                    for (k, v) in map.iter() {
                        let key = k.as_str().ok_or_else(|| {
                            "case bug: the probe set key is not a string".to_string()
                        })?;
                        let val = v.as_str().ok_or_else(|| {
                            "case bug: the probe set value is not a string".to_string()
                        })?;
                        set_env(key, Some(val));
                    }
                }
                let out = external_llm_declared();
                if out != declared_expected {
                    return Err(format!(
                        "the local-first predicate diverged: declared = {}",
                        out
                    ));
                }
            }
            Ok("the explicit-declaration predicate answers per the №898 form".into())
        }
        "taxonomy" => {
            for p in &case.probes {
                let error = probe_str(p, "error");
                let client = is_client_error(&error);
                if client != probe_bool(p, "client") {
                    return Err(format!("the client-error class diverged for: {}", error));
                }
                if let Some(forbidden) = p.get("forbidden").and_then(|v| v.as_bool()) {
                    if is_forbidden(&error) != forbidden {
                        return Err(format!("the forbidden class diverged for: {}", error));
                    }
                }
            }
            Ok("the taxonomy classes stay distinct".into())
        }
        "health_threshold" => {
            let provider = case
                .provider
                .as_deref()
                .ok_or_else(|| "case bug: health_threshold needs provider".to_string())?;
            let threshold = case
                .threshold
                .ok_or_else(|| "case bug: health_threshold needs threshold".to_string())?;
            let health = LlmUsageTracker::new(vec![provider.to_string()], threshold);
            let below = threshold.saturating_sub(1);
            for _ in 0..below {
                health.record_call(0, false, 10, 1);
            }
            let avail_below = health.is_provider_available(0);
            health.record_call(0, false, 10, 1);
            let avail_at = health.is_provider_available(0);
            if Some(avail_below) != case.expect.available_below_threshold {
                return Err(format!(
                    "the availability below the threshold diverged: {}",
                    avail_below
                ));
            }
            if Some(avail_at) != case.expect.available_at_threshold {
                return Err(format!(
                    "the availability at the threshold diverged: {}",
                    avail_at
                ));
            }
            Ok(format!(
                "the circuit opens exactly at the threshold {} (the one health SSOT)",
                threshold
            ))
        }
        "offline_registry" => {
            let path = case
                .registry
                .as_deref()
                .ok_or_else(|| "case bug: offline_registry needs registry".to_string())?;
            let (checks, offline, floor) = read_offline_registry(path)?;
            if Some(checks) != case.expect.checks {
                return Err(format!("the registered-check count diverged: {}", checks));
            }
            if Some(offline) != case.expect.offline_rows {
                return Err(format!("the offline-row count diverged: {}", offline));
            }
            if Some(floor) != case.expect.floor_bp {
                return Err(format!("the floor record diverged: {} bp", floor));
            }
            Ok(format!(
                "the registry: {}/{} checks offline, the floor {} bp",
                offline, checks, floor
            ))
        }
        "ladder_coverage" => {
            let mlog = case
                .mlog
                .as_ref()
                .ok_or_else(|| "case bug: ladder_coverage needs mlog".to_string())?;
            let router = router_from_mlog(mlog)?;
            let covered = router.has_covered_local_fallback();
            if Some(covered) != case.expect.covered {
                return Err(format!(
                    "the №880 coverage rule diverged: covered = {}",
                    covered
                ));
            }
            Ok(format!(
                "the ladder coverage answers {} for the config",
                covered
            ))
        }
        // ── №1133 (gh#2347, wave COL-1): the colibri cases — v2 ────────
        "colibri_loud_refusal" => {
            // The lane lives and LOUDLY refuses without the engine on the
            // machine (ADR-0241 §2): the connect failure rides the EXISTING
            // coded class — never a silent fallback, never a mock. The
            // engine's real address (127.0.0.1:8000) has no listener in the
            // sandbox — the honest offline probe.
            let model = case
                .model
                .clone()
                .unwrap_or_else(|| Provider::Colibri.default_model().to_string());
            let prompt = case
                .prompt
                .as_deref()
                .ok_or_else(|| "case bug: colibri_loud_refusal needs prompt".to_string())?;
            let llm = RealLlm::with_config(Provider::Colibri, model, None);
            match llm.call(prompt, "") {
                Ok(answer) => Err(format!(
                    "the lane answered without the engine — a silent fallback: {}",
                    answer
                )),
                Err(e) => {
                    for word in &case.expect.contains {
                        if !e.contains(word.as_str()) {
                            return Err(format!("the refusal does not name `{}`: {}", word, e));
                        }
                    }
                    let short: String = e.chars().take(160).collect();
                    Ok(format!("the lane refuses loudly: {}", short))
                }
            }
        }
        "colibri_registered_target" => {
            // The dispatch target is a REGISTERED backend row (№1131, the
            // №940 §7.5 form): the Llm class, the Osi license, the honest
            // PendingNo334 pin (the external runtime serves the weights —
            // never a fabricated hash, №334); the provider's default model
            // names the registered row.
            for p in &case.probes {
                let model = probe_str(p, "model");
                let entry = find_by_weights_id_ci(&model)
                    .ok_or_else(|| format!("the dispatch target {} is NOT registered", model))?;
                let class = format!("{:?}", entry.class);
                if class != probe_str(p, "class") {
                    return Err(format!("the class diverged for {}: {}", model, class));
                }
                let lic = format!("{:?}", entry.license);
                if lic != probe_str(p, "license") {
                    return Err(format!("the license diverged for {}: {}", model, lic));
                }
                let pin_pending = matches!(entry.pin, ShaPin::PendingNo334);
                let want_pending = probe_str(p, "pin") == "pending";
                if pin_pending != want_pending {
                    return Err(format!(
                        "the pin shape diverged for {}: {:?}",
                        model, entry.pin
                    ));
                }
            }
            if let Some(want) = &case.expect.default_model {
                if Provider::Colibri.default_model() != want.as_str() {
                    return Err(format!(
                        "the default model diverged: {}",
                        Provider::Colibri.default_model()
                    ));
                }
            }
            Ok(format!(
                "the dispatch target rides the registered rows ({} probes)",
                case.probes.len()
            ))
        }
        "teacher_gate_admit" => {
            // The green path of the №975 gate: the two MIT rows of №1131
            // pass `distill_teacher_gate_for` — the Osi class, the honest
            // flag, the named output-training basis in the note.
            for p in &case.probes {
                let backend = probe_str(p, "backend");
                let t = distill_teacher_gate_for(&backend)
                    .map_err(|e| format!("the green path refused {}: {}", backend, e))?;
                if format!("{:?}", t.license_class) != "Osi" {
                    return Err(format!(
                        "the class diverged for {}: {:?}",
                        backend, t.license_class
                    ));
                }
                if !t.training_on_output_allowed {
                    return Err(format!("the flag diverged for {}: false", backend));
                }
                if !t.note.contains("including as training data") {
                    return Err(format!(
                        "the flag's named basis is gone for {}: {}",
                        backend, t.note
                    ));
                }
            }
            Ok(format!(
                "the green path admits the MIT teachers ({} probes)",
                case.probes.len()
            ))
        }
        "colibri_stateless" => {
            // The lane contract is PER-REQUEST: no warm/cold/session/
            // state axis exists in the contract view — the LRU cold/warm
            // latency spread (ADR-0241 §6) is PERFORMANCE, not a
            // correctness axis, and the KV-cache persistence across
            // restarts is the ENGINE's statefulness. A silent warmth
            // would REQUIRE a state axis in the contract — the absence
            // IS the pin; the contract view stays byte-stable across
            // repeated probes (fresh vs warm are EXPLICITLY the same
            // lane contract).
            let report = metalogos::provider_contract::contract_for_name("colibri")
                .expect("the roster entry (№1132)")
                .report();
            for p in &case.probes {
                let word = p
                    .as_str()
                    .ok_or_else(|| "case bug: colibri_stateless probes are words".to_string())?;
                if report.to_lowercase().contains(word) {
                    return Err(format!(
                        "the contract carries a state axis `{}` — a silent warmth would hide behind it: {}",
                        word, report
                    ));
                }
            }
            let again = metalogos::provider_contract::contract_for_name("colibri")
                .expect("the roster entry (№1132)")
                .report();
            if report != again {
                return Err("the contract view drifted between probes".to_string());
            }
            Ok("the lane contract is per-request — no state axis, no silent warmth".into())
        }
        // ── the negatives: the claim MUST be refused; the impl matching
        // the claim means the impl DIVERGES from the spec → the runner
        // reports it as Ok (→ SILENT PASS by the matrix). ──────────────
        "backend_class_word" => {
            let word = case
                .word
                .as_deref()
                .ok_or_else(|| "case bug: backend_class_word needs word".to_string())?;
            if BackendClass::parse(word).is_some() {
                return Ok(format!(
                    "the claim holds — the unknown class word `{}` resolved",
                    word
                ));
            }
            Err(format!(
                "refused: the class word `{}` is not a member",
                word
            ))
        }
        "backend_name" => {
            let name = case
                .name
                .as_deref()
                .ok_or_else(|| "case bug: backend_name needs name".to_string())?;
            if find_by_name(name).is_some() {
                return Ok(format!("the claim holds — `{}` resolved", name));
            }
            Err(format!(
                "refused: the backend name `{}` is not registered",
                name
            ))
        }
        "cache_global" => {
            let (a_p, b_p) = match (case.prompt_a.as_deref(), case.prompt_b.as_deref()) {
                (Some(a), Some(b)) => (a, b),
                _ => return Err("case bug: cache_global needs prompt_a and prompt_b".into()),
            };
            if mock_response(a_p) == mock_response(b_p) {
                return Ok("the claim holds — two different requests answered the same".to_string());
            }
            Err("refused: the determinism is per-request, not global".into())
        }
        "mock_mode" => {
            if mock_llm_requested() {
                return Ok(
                    "the claim holds — the mock lane activated without the explicit opt-in"
                        .to_string(),
                );
            }
            Err("refused: the mock mode stays off without the explicit flag".into())
        }
        "taxonomy_claim_client" => {
            let err = case
                .error
                .as_deref()
                .ok_or_else(|| "case bug: taxonomy_claim_client needs error".to_string())?;
            if is_client_error(err) {
                return Ok(format!("the claim holds — {} classified client-fatal", err));
            }
            Err(format!("refused: {} is NOT the client-fatal class", err))
        }
        "taxonomy_claim_forbidden" => {
            let err = case
                .error
                .as_deref()
                .ok_or_else(|| "case bug: taxonomy_claim_forbidden needs error".to_string())?;
            if is_forbidden(err) {
                return Ok(format!("the claim holds — {} classified forbidden", err));
            }
            Err(format!(
                "refused: {} does not carry the exact (403): token",
                err
            ))
        }
        "health_revival" => {
            let provider = case
                .provider
                .as_deref()
                .ok_or_else(|| "case bug: health_revival needs provider".to_string())?;
            let threshold = case
                .threshold
                .ok_or_else(|| "case bug: health_revival needs threshold".to_string())?;
            let failures = case.failures.unwrap_or(threshold).max(threshold);
            let health = LlmUsageTracker::new(vec![provider.to_string()], threshold);
            for _ in 0..failures {
                health.record_call(0, false, 10, 1);
            }
            if health.is_provider_available(0) {
                return Ok(
                    "the claim holds — the provider revived without a single success".to_string(),
                );
            }
            Err("refused: no silent revival without a successful call".into())
        }
        "health_premature" => {
            let provider = case
                .provider
                .as_deref()
                .ok_or_else(|| "case bug: health_premature needs provider".to_string())?;
            let threshold = case
                .threshold
                .ok_or_else(|| "case bug: health_premature needs threshold".to_string())?;
            let failures = case
                .failures
                .ok_or_else(|| "case bug: health_premature needs failures".to_string())?;
            if failures >= threshold {
                return Err("case bug: health_premature needs failures < threshold".into());
            }
            let health = LlmUsageTracker::new(vec![provider.to_string()], threshold);
            for _ in 0..failures {
                health.record_call(0, false, 10, 1);
            }
            if !health.is_provider_available(0) {
                return Ok(format!(
                    "the claim holds — the circuit opened at {} < {} failures",
                    failures, threshold
                ));
            }
            Err(format!(
                "refused: the circuit stays open-bound below the threshold ({}/{})",
                failures, threshold
            ))
        }
        "ladder_claim_covered" => {
            let mlog = case
                .mlog
                .as_ref()
                .ok_or_else(|| "case bug: ladder_claim_covered needs mlog".to_string())?;
            let router = router_from_mlog(mlog)?;
            if router.has_covered_local_fallback() {
                return Ok(
                    "the claim holds — the external-only manual ladder counted as covered"
                        .to_string(),
                );
            }
            Err("refused: the uncovered ladder does not pass the №880 rule".into())
        }
        "offline_floor_claim" => {
            let path = case
                .registry
                .as_deref()
                .ok_or_else(|| "case bug: offline_floor_claim needs registry".to_string())?;
            let claimed = case.claimed_floor_bp.ok_or_else(|| {
                "case bug: offline_floor_claim needs claimed_floor_bp".to_string()
            })?;
            let (_, _, floor) = read_offline_registry(path)?;
            if floor >= claimed {
                return Ok(format!(
                    "the claim holds — the registry's floor {} covers {} bp",
                    floor, claimed
                ));
            }
            Err(format!(
                "refused: the recorded floor is {} bp, not {} bp",
                floor, claimed
            ))
        }
        // ── №1133 (gh#2347, wave COL-1): the negative claims — v2 ──────
        "colibri_fallback_claim" => {
            // The claim: «without the engine the lane silently falls back
            // (to the mock or elsewhere)». The honest behavior REFUSES it:
            // the call errors loudly (the coded class). A silent answer
            // here is a SILENT PASS — the runner's own failure.
            let model = case
                .model
                .clone()
                .unwrap_or_else(|| Provider::Colibri.default_model().to_string());
            let prompt = case
                .prompt
                .as_deref()
                .ok_or_else(|| "case bug: colibri_fallback_claim needs prompt".to_string())?;
            let llm = RealLlm::with_config(Provider::Colibri, model, None);
            match llm.call(prompt, "") {
                Ok(answer) => Ok(format!(
                    "the claim holds — the lane silently fell back: {}",
                    answer
                )),
                Err(e) => Err(format!(
                    "refused: the lane refuses loudly (no silent fallback): {}",
                    e.chars().take(140).collect::<String>()
                )),
            }
        }
        "teacher_gate_claim" => {
            // The claim: «the teacher backend is admitted for distillation».
            // The №975 gate must REFUSE it — naming the rule id, the
            // teacher and the axis (the named basis rides the refusal
            // text). A refusal for the WRONG reason (a missing name/axis)
            // is recorded as the claim holding — the battery fails loudly
            // (the SILENT-PASS posture applied to the refusal shape).
            let backend = case
                .name
                .as_deref()
                .ok_or_else(|| "case bug: teacher_gate_claim needs name".to_string())?;
            match distill_teacher_gate_for(backend) {
                Ok(t) => Ok(format!(
                    "the claim holds — {} admitted (class {:?}, flag {})",
                    backend, t.license_class, t.training_on_output_allowed
                )),
                Err(e) => {
                    for word in &case.expect.contains {
                        if !e.contains(word.as_str()) {
                            return Ok(format!(
                                "the claim holds — the gate refused but the refusal does not name `{}`: {}",
                                word, e
                            ));
                        }
                    }
                    let short: String = e.chars().take(180).collect();
                    Err(format!("refused: {}", short))
                }
            }
        }
        // ── №1153: the offline-contract local pairs (ADR-0244 §2.1) ────
        "contract_name" => run_contract_name(case),
        "replay_determinism" => run_replay_determinism(case),
        "replay_miss" => run_replay_miss(case),
        "candle_feature" => run_candle_feature(case),
        // ── №1154: the content-addressed cache (ADR-0244 §2.2) ────────
        "cache_addressed" => run_cache_addressed(case),
        "cache_cross_model" => run_cache_cross_model(case),
        other => Err(format!("case bug: unknown op {}", other)),
    }
}

// ── the №1153 ops (the offline-contract local pairs, ADR-0244 §2.1) ────

use metalogos::ast::{ContextStrategy, Expr, LearnablePatternDecl, Param};
use metalogos::interpreter::Interpreter;
use metalogos::llm::MockLlm;

/// A cached learnable declaration for the cache ops (the llm_cache_contract
/// fixture form).
fn cache_decl(name: &str, prompt: &str, model: Option<&str>) -> Declaration {
    Declaration::LearnablePattern(LearnablePatternDecl {
        span: metalogos::ast::Span::unknown(),
        name: name.to_string(),
        params: vec![Param {
            span: metalogos::ast::Span::unknown(),
            name: "text".to_string(),
            type_name: "String".to_string(),
            label: None,
        }],
        return_type: "String".to_string(),
        prompt: prompt.to_string(),
        context: None,
        context_strategy: ContextStrategy::None,
        max_context_tokens: 2000,
        max_tokens: None,
        cache: true,
        cache_ttl: 3600,
        cache_semantic: false,
        cache_threshold: 0.92,
        model: model.map(|m| m.to_string()),
        conversation: None,
        distill_to: None,
        distill_after: 0,
        source: String::new(),
        effects: None,
        fallback_if: None,
        distill_min_accuracy: None,
        distill_margin: None,
    })
}

fn cache_call(interp: &mut Interpreter, name: &str, input: &str) -> Result<String, String> {
    interp
        .eval_expr(&Expr::FnCall {
            name: name.to_string(),
            args: vec![Expr::StringLit {
                value: input.to_string(),
                span: metalogos::ast::Span::unknown(),
            }],
            span: metalogos::ast::Span::unknown(),
        })
        .map(|v| format!("{}", v))
}

/// №1154 positive: the content-addressed hit — identical calls invoke
/// the LLM ONCE and the hit returns the bytes verbatim.
fn run_cache_addressed(case: &Case) -> Result<String, String> {
    let prompt = case
        .prompt
        .as_deref()
        .ok_or_else(|| "case bug: cache_addressed needs prompt".to_string())?;
    MockLlm::reset_call_count();
    let mut interp = Interpreter::new();
    interp.set_base_dir(std::path::PathBuf::from("."));
    interp
        .run(vec![cache_decl("AddrEcho", prompt, None)])
        .map_err(|e| format!("the fixture pattern refused: {}", e))?;
    let r1 = cache_call(&mut interp, "AddrEcho", "the addressed input")?;
    if MockLlm::call_count() != 1 {
        return Err(format!(
            "the first call diverged: {} LLM invocations (expected 1)",
            MockLlm::call_count()
        ));
    }
    let r2 = cache_call(&mut interp, "AddrEcho", "the addressed input")?;
    if MockLlm::call_count() != 1 {
        return Err("the second call did NOT hit the cache".to_string());
    }
    if r1.as_bytes() != r2.as_bytes() {
        return Err("the hit diverged from the recorded bytes".to_string());
    }
    Ok("the content address hit once and returned the bytes verbatim".into())
}

/// №1154 negative (n80_cache_nondeterministic): the claim «the foreign
/// model is served from the cache» must be REFUSED — the same prompt
/// under a different model invokes the LLM again.
fn run_cache_cross_model(case: &Case) -> Result<String, String> {
    let prompt = case
        .prompt
        .as_deref()
        .ok_or_else(|| "case bug: cache_cross_model needs prompt".to_string())?;
    MockLlm::reset_call_count();
    let mut interp = Interpreter::new();
    interp.set_base_dir(std::path::PathBuf::from("."));
    interp
        .run(vec![
            cache_decl("ModelA", prompt, Some("model-a")),
            cache_decl("ModelB", prompt, Some("model-b")),
        ])
        .map_err(|e| format!("the fixture patterns refused: {}", e))?;
    let _ = cache_call(&mut interp, "ModelA", "the shared input")?;
    if MockLlm::call_count() != 1 {
        return Err(format!(
            "the A leg diverged: {} LLM invocations (expected 1)",
            MockLlm::call_count()
        ));
    }
    let _ = cache_call(&mut interp, "ModelB", "the shared input")?;
    if MockLlm::call_count() == 1 {
        // The foreign model WAS served from the cache — the claim holds,
        // the format diverged (the SILENT PASS of the n80 negative).
        Ok("the foreign model was served from cache — the claim holds".into())
    } else {
        // The claim is refused honestly: the LLM ran again.
        Err(format!(
            "n80 refused: the foreign model invoked the LLM again ({} invocations) — \
             the content address binds the answer to the model that produced it",
            MockLlm::call_count()
        ))
    }
}

/// The pair-contract probe: the name resolves on the closed roster, the
/// LOCAL side answers, the determinism claim is the honest per-member
/// split (the byte-exact lanes claim, the sampling engine does not).
fn run_contract_name(case: &Case) -> Result<String, String> {
    for p in &case.probes {
        let name = probe_str(p, "name");
        let local = probe_bool(p, "local");
        let deterministic = probe_bool(p, "deterministic");
        let contract = metalogos::provider_contract::contract_for_name(&name)?;
        let is_local = contract.kind == metalogos::provider_contract::ProviderKind::Local;
        if is_local != local {
            return Err(format!(
                "the pair '{}' kind diverged: local = {}",
                name, is_local
            ));
        }
        if contract.capabilities.deterministic_answer != deterministic {
            return Err(format!(
                "the pair '{}' determinism claim diverged: {}",
                name, contract.capabilities.deterministic_answer
            ));
        }
    }
    Ok("the local pairs answer with their honest contracts".into())
}

/// The replay pair: record ONCE over the explicit mock upstream, then
/// replay twice — the bytes are identical across runs (and identical to
/// the recorded answer). The session lives in a tempfile (the op's own
/// surface; the env case vars restore around the op).
fn run_replay_determinism(case: &Case) -> Result<String, String> {
    let prompt = case
        .prompt
        .as_deref()
        .ok_or_else(|| "case bug: replay_determinism needs prompt".to_string())?;
    let model = case
        .model
        .as_deref()
        .ok_or_else(|| "case bug: replay_determinism needs model".to_string())?;
    let dir = tempfile::tempdir().map_err(|e| format!("the session tempdir failed: {}", e))?;
    let session = dir.path().join("case-session.jsonl");
    let session = session.to_str().ok_or("the session path is not utf-8")?;

    set_env("METALOGOS_REPLAY_FILE", Some(session));
    set_env("METALOGOS_REPLAY_MODE", Some("record"));
    let recorded = metalogos::llm_local::ReplayProvider::call(prompt, "the case input", model)?;
    set_env("METALOGOS_REPLAY_MODE", None); // the default posture IS replay
    let first = metalogos::llm_local::ReplayProvider::call(prompt, "the case input", model)?;
    let second = metalogos::llm_local::ReplayProvider::call(prompt, "the case input", model)?;
    set_env("METALOGOS_REPLAY_FILE", None);

    if first.as_bytes() != recorded.as_bytes() || second.as_bytes() != recorded.as_bytes() {
        return Err("the replay diverged from the recorded bytes".to_string());
    }
    Ok(format!(
        "the replay returned the recorded bytes verbatim ({} bytes, two runs)",
        recorded.len()
    ))
}

/// The negative: the session MISS refuses loudly (fail-closed — never a
/// fall-through).
fn run_replay_miss(case: &Case) -> Result<String, String> {
    let prompt = case
        .prompt
        .as_deref()
        .ok_or_else(|| "case bug: replay_miss needs prompt".to_string())?;
    let model = case
        .model
        .as_deref()
        .ok_or_else(|| "case bug: replay_miss needs model".to_string())?;
    let dir = tempfile::tempdir().map_err(|e| format!("the session tempdir failed: {}", e))?;
    let session = dir.path().join("empty-session.jsonl");
    let session = session.to_str().ok_or("the session path is not utf-8")?;

    set_env("METALOGOS_REPLAY_FILE", Some(session));
    set_env("METALOGOS_REPLAY_MODE", Some("replay"));
    let outcome = metalogos::llm_local::ReplayProvider::call(prompt, "the missed input", model);
    set_env("METALOGOS_REPLAY_FILE", None);
    set_env("METALOGOS_REPLAY_MODE", None);
    match outcome {
        Err(e) if e.contains("replay session miss") => Err(e),
        Err(e) => Err(format!("the miss refused with a FOREIGN reason: {}", e)),
        Ok(_) => Err("SILENT FALL-THROUGH: the miss answered".to_string()),
    }
}

/// The negative: the feature-off candle lane refuses loudly (the
/// default build names the rebuild; a feature-on build without the
/// weights path names the env — both are the same fail-closed posture).
fn run_candle_feature(case: &Case) -> Result<String, String> {
    let prompt = case.prompt.as_deref().unwrap_or("the greedy request");
    set_env("METALOGOS_CANDLE_GGUF", None);
    set_env("METALOGOS_CANDLE_TOKENIZER", None);
    let outcome = metalogos::llm_local::CandleGgufProvider::call(prompt);
    match outcome {
        Err(e) if e.contains("[LLM_PROVIDER_UNAVAILABLE]") => Err(e),
        Err(e) => Err(format!("the refusal rode a FOREIGN reason: {}", e)),
        Ok(_) => Err("SILENT PASS: the feature-off lane answered".to_string()),
    }
}

// ── the walk + the verdict matrix ──────────────────────────────────────

fn load_cases(dir: &Path) -> Vec<(PathBuf, Case)> {
    let mut out = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("the conformance dir {} is unreadable: {}", dir.display(), e))
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "yaml").unwrap_or(false))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let text = std::fs::read_to_string(e.path())
            .unwrap_or_else(|err| panic!("{} is unreadable: {}", e.path().display(), err));
        let case: Case = serde_yaml::from_str(&text)
            .unwrap_or_else(|err| panic!("{} is not a valid case: {}", e.path().display(), err));
        out.push((e.path(), case));
    }
    out
}

#[test]
fn n1092_the_provider_conformance_battery() {
    let base = Path::new("conformance/provider");
    let positives = load_cases(&base.join("cases"));
    let negatives = load_cases(&base.join("negative"));
    assert!(
        positives.len() + negatives.len() >= CASE_FLOOR,
        "the only-up floor: the set carries {} cases, the recorded floor is {}",
        positives.len() + negatives.len(),
        CASE_FLOOR
    );

    let mut failures: Vec<String> = Vec::new();
    for (path, case) in &positives {
        let outcome = with_env_vars(&case.env, || run_case(case));
        match (outcome, case.expect.verdict.as_str()) {
            (Ok(detail), "ok") => println!("ok   {} — {}", case.id, detail),
            (Err(msg), "ok") => failures.push(format!(
                "{}: DIVERGED (the format refused a conforming input): {}",
                path.display(),
                msg
            )),
            (outcome, verdict) => failures.push(format!(
                "{}: case bug (the outcome {:?} against the expect verdict `{}`)",
                path.display(),
                outcome,
                verdict
            )),
        }
    }
    for (path, case) in &negatives {
        let outcome = with_env_vars(&case.env, || run_case(case));
        match (outcome, case.expect.verdict.as_str()) {
            (Err(detail), "error") => println!("ref  {} — {}", case.id, detail),
            (Ok(_detail), "error") => failures.push(format!(
                "{}: SILENT PASS (the negative was accepted — the format must refuse)",
                path.display()
            )),
            (outcome, verdict) => failures.push(format!(
                "{}: case bug (the outcome {:?} against the expect verdict `{}`)",
                path.display(),
                outcome,
                verdict
            )),
        }
    }

    assert!(
        failures.is_empty(),
        "the conformance battery failed ({} divergences):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
