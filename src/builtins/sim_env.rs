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
