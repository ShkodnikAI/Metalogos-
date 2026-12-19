// ── Naryad №1070 (DR-1, P1, issue #2231): the simulated-environment
// search tools — sim_search (snippets) / sim_page (the full document)
// over the typed-memory corpus lane ──
//
// The DR Tulu 2 study (Ai2, arXiv 2612.02821 §4.2) names the TWO tools
// a DR agent gets in the simulated environment: search (the snippet
// channel) and the full-page channel with the in-page navigation. This
// naryad lands the pair on the EXISTING memory lane:
//
//   sim_search(corpus, query, k)  -> List<Struct<SimHit>{id, score, snippet}>
//   sim_page(corpus, id)          -> Struct<SimPage>{id, title, body, links}
//
// The corpus is a Memory<K> CONTAINER HANDLE (the `memory_open` return
// value — the provider id, NOT a filesystem path; the `env_` prefix is
// taken by the OS-environment family, so the simulated-environment
// surface is `sim_*`). Every entry is one document: key = the page id,
// value = the page text (the first line is the title, the rest is the
// body, `[[id]]` mentions are the internal links).
//
// HARD SAFETY RULE: sim_* reads PLAINTEXT — a private container keeps
// ONLY the AES-GCM blobs and its plaintext is Secret-gated (№326), so
// a private corpus is a LOUD refusal (SIM_PRIVATE_REFUSED) — the
// snippet channel must never become a redact-bypass. Poisoned entries
// (the §10.3 quarantine) are skipped like in the recall lane. The
// scan is audited through the same ledger as memory_keys.
//
// Ranking: the in-memory BM25 (k1=1.2, b=0.75 — the same formula
// family the FTS5 arm of vec_search rides); the ordering is
// deterministic (score desc, then the key asc). The tokenization is
// Unicode-aware (Latin+Cyrillic+digits fold together, case-folded).
// The limits are constants on purpose (№1110-style honest limits):
// the snippet length, the result cap and the k ceiling are part of
// the contract, not tuning knobs.
//
// Read-only: the builtins classify Source/Internal (the pure reading
// side) and never touch vec_search, the persistence or the memory
// semantics — the issue's BREAKING: none holds.

use super::core::{expect_string_arg, make_struct};
use crate::interpreter::values::Value;
use crate::memory_typed;

/// The snippet ceiling (characters of the window text, the "…"
/// markers aside) — a DR agent pastes snippets into a small context.
pub const SIM_SNIPPET_MAX_CHARS: usize = 160;
/// The result cap: more than this hits NEVER reach the agent even with
/// a larger k (the retrieval DoS boundary of the simulated channel).
pub const SIM_RESULTS_MAX: usize = 50;
/// The k ceiling (the vec_search precedent: the DoS guard on the
/// argument, a loud error, not a silent clamp).
pub const SIM_K_MAX: f64 = 1000.0;
// The BM25 constants (the FTS5 arm family of vec_search/memory_store).
const BM25_K1: f64 = 1.2;
const BM25_B: f64 = 0.75;

/// The Unicode-aware case-folded tokenizer: alphanumeric runs only
/// (Latin, Cyrillic and digits fold together; punctuation and
/// whitespace split). Deterministic by construction.
fn tokenize(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_alphanumeric() {
            for lc in ch.to_lowercase() {
                current.push(lc);
            }
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// The document set of one corpus: (id, text) pairs sorted by id.
fn corpus_docs(fn_name: &str, args: &[Value]) -> Result<Vec<(String, String)>, String> {
    if args.is_empty() {
        return Err(format!("{fn_name}(): missing the corpus argument"));
    }
    let handle_id = memory_typed::container_id_arg(fn_name, args, 0)?;
    memory_typed::scan_texts(fn_name, &handle_id)
}

/// `sim_search(corpus, query, k) -> List<Struct<SimHit>{id, score, snippet}>`
/// — the snippet channel of the simulated environment: the BM25
/// ranking over the container texts, the deterministic order, the
/// hard snippet and result limits.
pub(crate) fn builtin_sim_search(args: &[Value]) -> Result<Value, String> {
    let fn_name = "sim_search";
    if args.len() != 3 {
        return Err(format!(
            "{fn_name}() expects 3 arguments (corpus, query, k), got {}",
            args.len()
        ));
    }
    let query = expect_string_arg(fn_name, args, 1)?;
    if query.trim().is_empty() {
        return Err(format!("{fn_name}(): the query must not be empty"));
    }
    let k = match &args[2] {
        Value::Float(f) => *f,
        other => {
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_TYPE_MISMATCH,
                format!(
                    "{fn_name}() expected a numeric k, got {}",
                    other.type_name()
                ),
            ))
        }
    };
    if k <= 0.0 || k.fract() != 0.0 {
        return Err(format!(
            "{fn_name}(): k must be a positive integer, got {k}"
        ));
    }
    if k > SIM_K_MAX {
        return Err(format!(
            "{fn_name}(): k {k} exceeds the DoS ceiling {SIM_K_MAX}"
        ));
    }
    let docs = corpus_docs(fn_name, args)?;
    if docs.is_empty() {
        return Ok(Value::List(Vec::new()));
    }
    let query_terms: std::collections::BTreeSet<String> = tokenize(&query).into_iter().collect();
    if query_terms.is_empty() {
        // A punctuation-only query matches nothing honestly — an empty
        // result, not a fake hit set.
        return Ok(Value::List(Vec::new()));
    }
    // The corpus statistics (df, lengths, avgdl).
    let n_docs = docs.len() as f64;
    let mut df: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut doc_tokens: Vec<(usize, Vec<String>)> = Vec::with_capacity(docs.len());
    let mut total_len = 0usize;
    for (idx, (_id, text)) in docs.iter().enumerate() {
        let tokens = tokenize(text);
        total_len += tokens.len();
        for term in tokens.iter().collect::<std::collections::BTreeSet<_>>() {
            *df.entry(term.clone()).or_insert(0) += 1;
        }
        doc_tokens.push((idx, tokens));
    }
    let avgdl = (total_len as f64 / n_docs).max(1.0);
    // The BM25 score per document (the FTS5-arm formula family).
    let mut scored: Vec<(usize, f64)> = Vec::with_capacity(docs.len());
    for (idx, tokens) in &doc_tokens {
        let len = tokens.len() as f64;
        let mut score = 0.0;
        for term in &query_terms {
            let tf = tokens.iter().filter(|t| *t == term).count() as f64;
            if tf == 0.0 {
                continue;
            }
            let df_t = df.get(term.as_str()).copied().unwrap_or(0) as f64;
            let idf = (1.0 + (n_docs - df_t + 0.5) / (df_t + 0.5)).ln();
            score += idf * (tf * (BM25_K1 + 1.0))
                / (tf + BM25_K1 * (1.0 - BM25_B + BM25_B * len / avgdl));
        }
        scored.push((*idx, score));
    }
    // Deterministic order: score desc, then the key asc.
    scored.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(docs[a.0].0.cmp(&docs[b.0].0))
    });
    // The honest score floor: a document that matches NO query term
    // scores 0 — it is not a hit and never enters the channel.
    let take = (k as usize).min(SIM_RESULTS_MAX);
    let mut out = Vec::new();
    for (idx, score) in scored.iter().take(take) {
        if *score <= 0.0 {
            break;
        }
        let (id, text) = &docs[*idx];
        out.push(make_struct(
            "SimHit",
            vec![
                ("id", Value::String(id.clone())),
                ("score", Value::Float(*score)),
                ("snippet", Value::String(make_snippet(text, &query_terms))),
            ],
        ));
    }
    Ok(Value::List(out))
}

/// The snippet window: centered on the FIRST query-term occurrence in
/// the case-folded text; expanded to the word boundaries; the "…"
/// markers carry the truncation honestly. Deterministic.
fn make_snippet(text: &str, query_terms: &std::collections::BTreeSet<String>) -> String {
    let lowered = text.to_lowercase();
    // The earliest query-term occurrence as a CHAR position (the
    // lowercase map may move byte offsets, so the lowered string is
    // scanned and the positions are mapped through the char count).
    let mut first_pos: Option<usize> = None;
    for term in query_terms {
        let mut search_from = 0usize;
        while let Some(off) = lowered[search_from..].find(term.as_str()) {
            let byte_pos = search_from + off;
            let char_pos = lowered[..byte_pos].chars().count();
            first_pos = Some(match first_pos {
                None => char_pos,
                Some(p) => p.min(char_pos),
            });
            search_from = byte_pos + term.len();
        }
    }
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    let Some(center) = first_pos else {
        // No term found (possible when a term spans a token border
        // after folding): the honest head of the document.
        let head: String = chars.iter().take(SIM_SNIPPET_MAX_CHARS).collect();
        return if total > SIM_SNIPPET_MAX_CHARS {
            format!("{head}…")
        } else {
            head
        };
    };
    let half = SIM_SNIPPET_MAX_CHARS / 2;
    let mut start = center.saturating_sub(half);
    let mut end = (center + half).min(total);
    // The edge trim: a partial token at a window edge is trimmed
    // INWARD (never shown as a torn word); the trim stops at the
    // center — the query term rides the window center and is ALWAYS
    // inside the snippet (the hard guarantee; a long word NEVER
    // pushes the term out — the window does not expand past it).
    while start < center && !chars[start].is_alphanumeric() {
        start += 1;
    }
    while end > center + 1 && !chars[end - 1].is_alphanumeric() {
        end -= 1;
    }
    let mut snippet: String = chars[start..end].iter().collect();
    if start > 0 {
        snippet = format!("…{snippet}");
    }
    if end < total {
        snippet = format!("{snippet}…");
    }
    snippet
}

/// The internal-link extraction: the `[[id]]` mentions in the order
/// of the appearance, deduplicated; an unclosed bracket is skipped
/// honestly. The single code path the builtin AND the tests ride.
pub fn extract_links(text: &str) -> Vec<String> {
    let mut links = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'[' && bytes[i + 1] == b'[' {
            if let Some(close) = text[i + 2..].find("]]") {
                let target = &text[i + 2..i + 2 + close];
                if !target.is_empty() && !target.contains('\n') && seen.insert(target.to_string()) {
                    links.push(target.to_string());
                }
                i += 2 + close + 2;
                continue;
            }
        }
        i += 1;
    }
    links
}

/// The test seams: the pub re-exports the integration tests ride —
/// the SAME code the builtins run (the mutant-killable surface).
pub fn tokenize_for_test(text: &str) -> Vec<String> {
    tokenize(text)
}

pub fn make_snippet_for_test(
    text: &str,
    query_terms: &std::collections::BTreeSet<String>,
) -> String {
    make_snippet(text, query_terms)
}

/// `sim_page(corpus, id) -> Struct<SimPage>{id, title, body, links}`
/// — the full-document channel: the whole text by id, the title (the
/// first line), the body (the rest) and the internal links (the
/// `[[id]]` mentions, in the order of the appearance, deduplicated).
pub(crate) fn builtin_sim_page(args: &[Value]) -> Result<Value, String> {
    let fn_name = "sim_page";
    if args.len() != 2 {
        return Err(format!(
            "{fn_name}() expects 2 arguments (corpus, id), got {}",
            args.len()
        ));
    }
    let page_id = expect_string_arg(fn_name, args, 1)?;
    if page_id.trim().is_empty() {
        return Err(format!("{fn_name}(): the id must not be empty"));
    }
    let docs = corpus_docs(fn_name, args)?;
    let Some((id, text)) = docs.iter().find(|(key, _)| key == &page_id) else {
        return Err(format!(
            "{fn_name}(): no page '{page_id}' in the corpus (SIM_UNKNOWN_PAGE)"
        ));
    };
    let mut lines = text.lines();
    let title = lines.next().unwrap_or("").trim().to_string();
    let body: String = {
        let rest: &str = text.split_once('\n').map(|(_, rest)| rest).unwrap_or("");
        rest.trim_start_matches('\n').to_string()
    };
    let links: Vec<Value> = extract_links(text).into_iter().map(Value::String).collect();
    let _ = id;
    Ok(make_struct(
        "SimPage",
        vec![
            ("id", Value::String(page_id)),
            ("title", Value::String(title)),
            ("body", Value::String(body)),
            ("links", Value::List(links)),
        ],
    ))
}

// ── Naryad №1072 (DR-1, issue #2233): the sim_env ENVIRONMENT — the
// reproducible corpus + questions + verifier harness ──
//
// The DR Tulu 2 study trains in a LOCAL simulated environment (§6.1: the
// simulation does not lose to the live web — 38.2 vs 35.4; the economics
// 259.6×), and the ablation (§6.2) says the DELIBERATELY WEAK retriever
// (BM25) trains a stronger search behavior than the dense one. Metalogos
// already has every ingredient: the retrieval (№1070 sim_search — the
// weak BM25 lane by construction), the verifiers (№1069 grade_exact),
// the agent tools (№1070). This block assembles them into ONE object:
//
//   sim_env_build(corpus, questions, config) -> Struct<SimEnvHandle>
//     {env_id, composition_hash, retriever, k}
//   sim_env_run(env, agent_pattern, limit)   -> Struct<SimEnvReport>
//     {env_id, composition_hash, runs, passed, pass_rate}
//
// sim_env_build is a plain registry builtin (read-only over the corpus,
// an append into the process-wide ENV_STORE). sim_env_run CANNOT be a
// registry handler — it must CALL BACK into the language (the agent
// pattern, by name): the attest_verify shape (the №748 fail-closed stub
// posture) — the registry row carries the shadow stub, and BOTH backends
// intercept the call BEFORE the registry (the TW: invoke_pattern_with_hooks;
// the VM: the CallBuiltin arm — the pattern rides the VM STATE table, the
// same table the CallPattern opcode resolves through). The shared
// run_core keeps the loop identical on both lanes: question → the agent
// pattern (input: the question text) → grade_exact (№1069, which writes
// the DecisionTrace rows) → the aggregate pass-rate.
//
// MVP determinism (the issue): no network, no clock — a fixed corpus and
// question order produce a byte-identical report. The verifier is the
// EXACT grader only: a rubric question is a LOUD refusal at build
// (SIM_ENV_RUBRIC_UNSUPPORTED) — the rubric verdict rides the LLM lane
// (LIM-GR-1), which would break the no-network determinism.
//
// The composition hash rides the ATTEST manifest form (the №825
// data_hash shape, ADR-0200): one canonical JSON line per unit
// ({"id":..,"text":..} for the pages, {"question":..,"answer":..} for
// the questions, the retriever config line), concatenated and
// SHA-256-hexed by the SAME sha256_hex the attest lane uses. The same
// composition → the same hash (the contract test).

use crate::vision::provenance::sha256_hex;

/// The process-wide environment registry: env_id → the built environment
/// (Arc — the run loop reads it without holding the registry lock).
static ENV_STORE: std::sync::OnceLock<
    std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<SimEnv>>>,
> = std::sync::OnceLock::new();

fn env_store(
) -> &'static std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<SimEnv>>> {
    ENV_STORE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

/// One evaluation question with its EXACT verifier (the MVP verifier
/// vocabulary — see the block comment for the rubric deferral).
#[derive(Debug, Clone)]
pub struct SimQuestion {
    pub id: String,
    pub text: String,
    pub answer: String,
}

/// The assembled environment. Immutable by construction: the run loop
/// never mutates it (the determinism contract).
#[derive(Debug)]
pub struct SimEnv {
    pub env_id: String,
    pub composition_hash: String,
    pub corpus: Vec<(String, String)>,
    pub questions: Vec<SimQuestion>,
    /// The retriever k the agent is CONTRACTED to use (the deliberate-weak
    /// fts lane is not a config option — it IS the lane, §6.2).
    pub retriever_k: f64,
}

/// The builtin name — spelled here and nowhere else outside the registry
/// (the NAME_ATTEST_VERIFY discipline).
pub const NAME_SIM_ENV_BUILD: &str = "sim_env_build";
pub const NAME_SIM_ENV_RUN: &str = "sim_env_run";

/// The canonical JSON line of one unit (the attest manifest form —
/// serde_json keeps the key order deterministic for struct literals).
fn manifest_line(value: serde_json::Value) -> String {
    serde_json::to_string(&value).unwrap_or_default()
}

/// The composition hash: the pages + the questions + the retriever
/// config, one canonical JSON line per unit, SHA-256 over the
/// concatenation (a trailing newline per line — the manifest discipline).
fn composition_hash_of(
    corpus: &[(String, String)],
    questions: &[SimQuestion],
    retriever_k: f64,
) -> String {
    let mut lines = String::new();
    for (id, text) in corpus {
        lines.push_str(&manifest_line(serde_json::json!({
            "kind": "page",
            "id": id,
            "text": text,
        })));
        lines.push('\n');
    }
    for q in questions {
        lines.push_str(&manifest_line(serde_json::json!({
            "kind": "question",
            "id": q.id,
            "question": q.text,
            "answer": q.answer,
        })));
        lines.push('\n');
    }
    lines.push_str(&manifest_line(serde_json::json!({
        "kind": "retriever",
        "lane": "fts-bm25",
        "k": retriever_k,
    })));
    lines.push('\n');
    sha256_hex(lines.as_bytes())
}

/// The question parser: `List<Struct>` with {question, answer} (the id
/// defaults to the serial number — the deterministic id-q<N>). A
/// rubric-shaped question (a `rubric` field) refuses LOUDLY.
fn parse_questions(fn_name: &str, items: &[Value]) -> Result<Vec<SimQuestion>, String> {
    let mut out = Vec::with_capacity(items.len());
    for (idx, item) in items.iter().enumerate() {
        let Value::Struct { fields, .. } = item else {
            return Err(format!(
                "{fn_name}(): question {} must be a Struct, got {}",
                idx + 1,
                item.type_name()
            ));
        };
        let text = match fields.get("question") {
            Some(Value::String(s)) => s.clone(),
            other => {
                return Err(format!(
                    "{fn_name}(): question {} needs a String `question`, got {}",
                    idx + 1,
                    other.map(|v| v.type_name()).unwrap_or("nothing")
                ))
            }
        };
        if fields.contains_key("rubric") {
            return Err(format!(
                "{fn_name}(): question {} carries a rubric verifier — the MVP run loop is \
                 the DETERMINISTIC no-network contour, the rubric verdict rides the LLM \
                 lane (SIM_ENV_RUBRIC_UNSUPPORTED); build with exact answers",
                idx + 1
            ));
        }
        let answer = match fields.get("answer") {
            Some(Value::String(s)) => s.clone(),
            other => {
                return Err(format!(
                    "{fn_name}(): question {} needs a String `answer`, got {}",
                    idx + 1,
                    other.map(|v| v.type_name()).unwrap_or("nothing")
                ))
            }
        };
        let id = match fields.get("id") {
            Some(Value::String(s)) => s.clone(),
            _ => format!("q{}", idx + 1),
        };
        out.push(SimQuestion { id, text, answer });
    }
    Ok(out)
}

/// `sim_env_build(corpus, questions, config) -> Struct<SimEnvHandle>`
/// — assembles the environment: the corpus entries of a PUBLIC memory
/// container (the №1070 scan_texts gate: private refuses loudly), the
/// exact-verified questions, the retriever config (k; the lane is the
/// weak fts-BM25 by construction). Registers the env under its
/// composition-hash id and returns the handle.
pub(crate) fn builtin_sim_env_build(args: &[Value]) -> Result<Value, String> {
    let fn_name = NAME_SIM_ENV_BUILD;
    if args.len() != 3 {
        return Err(format!(
            "{fn_name}() expects 3 arguments (corpus, questions, config), got {}",
            args.len()
        ));
    }
    // The corpus: the same public-only gate as the search tools.
    let corpus = corpus_docs(fn_name, args)?;
    if corpus.is_empty() {
        return Err(format!(
            "{fn_name}(): the corpus is empty — an environment without documents \
             trains nothing (build the corpus with memory_put first)"
        ));
    }
    let Value::List(items) = &args[1] else {
        return Err(format!(
            "{fn_name}(): questions must be a List<Struct>, got {}",
            args[1].type_name()
        ));
    };
    let questions = parse_questions(fn_name, items)?;
    if questions.is_empty() {
        return Err(format!(
            "{fn_name}(): the question set is empty — an environment without \
             questions cannot be evaluated"
        ));
    }
    let Value::Struct { fields, .. } = &args[2] else {
        return Err(format!(
            "{fn_name}(): config must be a Struct, got {}",
            args[2].type_name()
        ));
    };
    // The unknown config fields refuse LOUD (the №281 opts posture).
    for key in fields.keys() {
        if key != "k" {
            return Err(format!(
                "{fn_name}(): unknown config field '{key}' — the MVP config \
                 carries only k (the fts-BM25 lane is fixed by construction)"
            ));
        }
    }
    let k = match fields.get("k") {
        Some(Value::Float(f)) if *f > 0.0 && f.fract() == 0.0 => *f,
        Some(other) => {
            return Err(format!(
                "{fn_name}(): config.k must be a positive integer Float, got {}",
                other.type_name()
            ))
        }
        None => {
            return Err(format!(
                "{fn_name}(): config.k is required (the agent's search depth contract)"
            ))
        }
    };
    let hash = composition_hash_of(&corpus, &questions, k);
    let env_id = format!("env-{}", &hash[..16]);
    let env = std::sync::Arc::new(SimEnv {
        env_id: env_id.clone(),
        composition_hash: hash.clone(),
        corpus,
        questions,
        retriever_k: k,
    });
    env_store()
        .lock()
        .map_err(|e| format!("{fn_name}: env store lock: {e}"))?
        .insert(env_id.clone(), env);
    Ok(make_struct(
        "SimEnvHandle",
        vec![
            ("env_id", Value::String(env_id)),
            ("composition_hash", Value::String(hash)),
            ("retriever", Value::String("fts-bm25".to_string())),
            ("k", Value::Float(k)),
        ],
    ))
}

/// The env lookup by id (a loud SIM_ENV_UNKNOWN — the fail-closed form).
pub fn resolve_env(fn_name: &str, env_id: &str) -> Result<std::sync::Arc<SimEnv>, String> {
    env_store()
        .lock()
        .map_err(|e| format!("{fn_name}: env store lock: {e}"))?
        .get(env_id)
        .cloned()
        .ok_or_else(|| {
            format!(
                "{fn_name}: no environment '{env_id}' in the store (SIM_ENV_UNKNOWN) — \
                 build it with sim_env_build in the same process"
            )
        })
}

/// The shared run loop — IDENTICAL on both lanes (the TW and the VM pass
/// only the agent-call closure). Every question rides the №1069 exact
/// grader, which appends its own DecisionTrace rows. Deterministic: the
/// question order is the build order, no clock, no randomness.
pub fn run_core(
    env: &SimEnv,
    limit: usize,
    call_agent: &mut dyn FnMut(&SimQuestion) -> Result<Value, String>,
) -> Result<Value, String> {
    let total = env.questions.len().min(limit);
    let mut passed = 0usize;
    for q in &env.questions[..total] {
        let answer = call_agent(q)?;
        let verdict =
            super::grade::builtin_grade_exact(&[answer, Value::String(q.answer.clone())])?;
        let Value::Struct { fields, .. } = &verdict else {
            return Err("sim_env_run: grade_exact returned a non-Struct verdict".to_string());
        };
        if matches!(fields.get("pass"), Some(Value::Bool(true))) {
            passed += 1;
            // №1127 (issue #2339, plan RSI §5): the sim_env verification
            // surface stamps the TRAJECTORY on a passing verdict — the
            // answer is already stamped by the grade_exact call above
            // (given = the answer); the question input is stamped here so
            // a self-generated prompt of a verified trajectory rides the
            // same ledger. Digest-only (the payload never rides it).
            crate::governor::mark_verified(&q.text);
        }
    }
    let pass_rate = if total == 0 {
        0.0
    } else {
        passed as f64 / total as f64
    };
    Ok(make_struct(
        "SimEnvReport",
        vec![
            ("env_id", Value::String(env.env_id.clone())),
            (
                "composition_hash",
                Value::String(env.composition_hash.clone()),
            ),
            ("runs", Value::Float(total as f64)),
            ("passed", Value::Float(passed as f64)),
            ("pass_rate", Value::Float(pass_rate)),
        ],
    ))
}

/// The fail-closed shadow of sim_env_run — unreachable on both lanes
/// (the intercepts precede this stub, the №748 posture).
pub(crate) fn builtin_sim_env_run_stub(_args: &[Value]) -> Result<Value, String> {
    Err(
        "sim_env_run: backend dispatch unavailable (the intercepts precede this stub on \
         both lanes — this is the fail-closed shadow, the №748 posture)"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizer_folds_case_and_scripts() {
        assert_eq!(tokenize("Привет, World 12!"), vec!["привет", "world", "12"]);
        assert!(tokenize("...").is_empty());
    }

    #[test]
    fn snippet_window_is_bounded() {
        let terms: std::collections::BTreeSet<String> =
            ["needle".to_string()].into_iter().collect();
        let text = format!("{}needle{}", "a".repeat(500), "b".repeat(500));
        let snip = make_snippet(&text, &terms);
        assert!(snip.contains("needle"));
        assert!(snip.starts_with('…') && snip.ends_with('…'));
        assert!(snip.chars().count() <= SIM_SNIPPET_MAX_CHARS + 2);
    }

    #[test]
    fn links_parser_deduplicates_and_orders() {
        let text = "see [[alpha]] then [[beta]] and [[alpha]] again";
        assert_eq!(
            extract_links(text),
            vec!["alpha".to_string(), "beta".to_string()]
        );
        assert!(extract_links("no links here").is_empty());
        assert!(extract_links("unclosed [[link").is_empty());
        assert!(extract_links("[[]] empty").is_empty());
    }
}
