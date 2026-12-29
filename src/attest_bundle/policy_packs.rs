// ── src/attest_bundle/policy_packs.rs ────────────────────────────────
// №1161 (issue #2459, волна W-F, ADR-0245 §2.3): the compliance
// declaration autogeneration over the policy sources + the ADDITIVE
// `policy_packs` section of the attest bundle. The declaration carries
// POINTERS and DIGESTS — never program content, never secrets, never
// legal texts: the jurisdiction, the rule composition (carrier, effect,
// norm_ref, checked_at — the typed kernel rows, №886), the pack digest,
// the matrix_digest of the compiled view, the view digest and the
// format version.
//
// The contracts (ADR-0245 §2.3, the naryad DoD):
// - two runs in a row are BYTE-IDENTICAL: canonical rule sorting (the
//   №828 canonical_rule form), NO wall-clock anywhere in the body
//   (the W-C bundle precedent);
// - the bundle section is ADDITIVE: an empty entry list leaves the
//   payload bytes exactly as before (the W-C byte-identity contract of
//   №868 stays green), a non-empty list adds one deterministic section;
// - `--emit-declaration` without a policy source refuses LOUDLY (the
//   pair-rule helper in policy_pack.rs), and a pack that fails the
//   №1159 load / the №1160 seed check produces NO declaration
//   (fail-closed, never an empty one);
// - a secret-shaped string in ANY declaration field refuses the
//   generation (the №858/№860 secret posture — the audit SSOT's
//   patterns, `audit::field_carries_secret`).

use serde_json::json;
use sha2::{Digest, Sha256};

use super::jcs;
use crate::jurisdiction::{
    compile_jurisdiction_policy, seed_matrix, JurisdictionPolicy, JurisdictionRule,
};
use crate::policy_pack::{
    load_pack_document, pack_canonical_serialization, pack_digest, PolicySource,
};
use crate::secret_scan::field_carries_secret;

/// The declaration format version (the spec v0.2 §The declaration
/// autogeneration).
pub const POLICY_PACK_DECLARATION_FORMAT: &str = "metalogos-policy-pack-declaration-v1";

/// One policy source's declaration material: the loaded rules (canonically
/// sorted), the pack digest and the per-jurisdiction compiled-view digests.
/// THE SAME struct feeds the declaration file and the bundle section —
/// one build, two deterministic projections.
#[derive(Debug, Clone)]
pub struct PolicyPackEntry {
    /// The source name as given (`policy/eu.pack`, `code`, …).
    pub source: String,
    /// The SHA-256 over the source's canonical serialization (the №868
    /// form; for the reserved `code` source — over the seed rows).
    pub pack_digest: String,
    /// The rules, canonically sorted by the `canonical_rule` string.
    pub rules: Vec<JurisdictionRule>,
    /// The (jurisdiction, view digest) pairs, sorted by the code.
    pub views: Vec<(String, String)>,
}

/// The view digest: the SHA-256 over the JCS-canonical view document —
/// the jurisdiction, the three sorted buckets and the matrix_digest the
/// view was compiled from (the digest BINDS the view to its matrix).
pub fn view_digest(view: &JurisdictionPolicy) -> Result<String, String> {
    let mut deny = view.deny.clone();
    let mut limit = view.limit.clone();
    let mut allow = view.allow.clone();
    deny.sort();
    limit.sort();
    allow.sort();
    let doc = json!({
        "allow": allow,
        "deny": deny,
        "jurisdiction": view.jurisdiction.as_str(),
        "limit": limit,
        "matrix_digest": view.matrix_digest,
    });
    let canonical = jcs::canonicalize(&doc)
        .map_err(|e| format!("the view document did not canonicalize: {e}"))?;
    Ok(sha256_hex(canonical.as_bytes()))
}

/// The secret-posture gate over ONE declaration field: a secret-shaped
/// string refuses the generation (the №858/№860 class — the audit SSOT's
/// patterns are the single scanner).
fn check_field(source: &str, field: &str, value: &str) -> Result<(), String> {
    if field_carries_secret(value) {
        return Err(format!(
            "policy pack declaration {source}: the field '{field}' carries a \
             secret-shaped string — the generation refuses (the №858/№860 \
             posture: a declaration carries pointers and digests, never secrets)"
        ));
    }
    Ok(())
}

/// Build the entries for the policy sources (ADR-0245 §2.3): every source
/// loads through the №1159 loader (a bad pack refuses HERE — no
/// declaration is produced), every field passes the secret gate, the
/// rules are canonically sorted, the views compile per jurisdiction and
/// digest-pin to their matrix. An EMPTY source list refuses (the
/// fail-closed form — no policy, no declaration).
pub fn build_entries(sources: &[PolicySource]) -> Result<Vec<PolicyPackEntry>, String> {
    if sources.is_empty() {
        return Err(
            "policy pack declaration: no policy source — --emit-declaration \
             without --policy refuses (fail-closed, not an empty declaration)"
                .to_string(),
        );
    }
    let mut entries = Vec::new();
    for src in sources {
        let (name, rules) = match src {
            PolicySource::Code => {
                let seed = seed_matrix();
                ("code".to_string(), seed.rows().to_vec())
            }
            PolicySource::Pack { name, text } => {
                if text.is_empty() {
                    return Err(format!(
                        "policy pack declaration: the pack source {name} carries \
                         no text — the CLI layer must read the file before the \
                         declaration builds (the loader boundary)"
                    ));
                }
                let pack = load_pack_document(name, text)?;
                (name.clone(), pack.rules)
            }
        };
        // the secret gate over every string field that lands in the
        // declaration body (the source name first, then every row's fields)
        check_field(&name, "source", &name)?;
        let mut sorted = rules;
        sorted.sort_by(|a, b| {
            crate::jurisdiction::canonical_rule(a).cmp(&crate::jurisdiction::canonical_rule(b))
        });
        for rule in &sorted {
            check_field(&name, "jurisdiction", rule.jurisdiction.as_str())?;
            check_field(&name, "carrier", &rule.carrier)?;
            check_field(&name, "norm_ref", &rule.norm_ref)?;
            check_field(&name, "checked_at", &rule.checked_at)?;
            check_field(&name, "source", &rule.source)?;
        }
        let pack_digest = pack_digest(&sorted);
        // the per-jurisdiction compiled views over the sorted rows
        let mut jurisdictions: Vec<String> = sorted
            .iter()
            .map(|r| r.jurisdiction.as_str().to_string())
            .collect();
        jurisdictions.sort();
        jurisdictions.dedup();
        let mut matrix = crate::jurisdiction::JurisdictionMatrix::new();
        for rule in &sorted {
            matrix
                .issue(rule.clone())
                .map_err(|e| format!("policy pack declaration {name}: {e}"))?;
        }
        let mut views = Vec::new();
        for jur in &jurisdictions {
            let view = compile_jurisdiction_policy(&matrix, jur)
                .map_err(|e| format!("policy pack declaration {name}: {e}"))?;
            views.push((jur.clone(), view_digest(&view)?));
        }
        entries.push(PolicyPackEntry {
            source: name,
            pack_digest,
            rules: sorted,
            views,
        });
    }
    Ok(entries)
}

/// One rule row of the declaration body (the six typed fields — the
/// pointers and the dates; NO legal text, NO program content).
fn rule_row(rule: &JurisdictionRule) -> serde_json::Value {
    json!({
        "carrier": rule.carrier,
        "checked_at": rule.checked_at,
        "effect": rule.effect.as_str(),
        "jurisdiction": rule.jurisdiction.as_str(),
        "norm_ref": rule.norm_ref,
        "source": rule.source,
    })
}

/// The declaration FILE for one entry (ADR-0245 §2.3): the jurisdiction
/// set, the rule composition, the pack digest, the per-view digests and
/// the format version — JCS-canonical JSON, byte-identical two runs
/// (canonical rule sorting, no wall-clock in the body).
pub fn declaration_json(entry: &PolicyPackEntry) -> Result<String, String> {
    let jurisdictions: Vec<String> = entry.views.iter().map(|(j, _)| j.clone()).collect();
    let views: Vec<serde_json::Value> = entry
        .views
        .iter()
        .map(|(j, d)| json!({"jurisdiction": j, "view_digest": d}))
        .collect();
    let rules: Vec<serde_json::Value> = entry.rules.iter().map(rule_row).collect();
    let doc = json!({
        "declaration_format": POLICY_PACK_DECLARATION_FORMAT,
        "jurisdictions": jurisdictions,
        "pack_digest": entry.pack_digest,
        "rules": rules,
        "source": entry.source,
        "views": views,
    });
    jcs::canonicalize(&doc).map_err(|e| format!("the declaration did not canonicalize: {e}"))
}

/// The bundle-section entry (ADDITIVE — ADR-0245 §2.3): the source name,
/// the pack digest and the compiled-view digests. NO rules in the
/// section — the bundle stays a digests-and-pointers surface; the rules
/// live in the per-source declaration file.
pub fn section_json(entry: &PolicyPackEntry) -> serde_json::Value {
    json!({
        "jurisdictions": entry.views.iter().map(|(j, _)| j.clone()).collect::<Vec<_>>(),
        "pack_digest": entry.pack_digest,
        "source": entry.source,
        "view_digests": entry
            .views
            .iter()
            .map(|(j, d)| json!({"jurisdiction": j, "view_digest": d}))
            .collect::<Vec<_>>(),
    })
}

/// The whole `policy_packs` section value for the bundle payload.
pub fn section_value(entries: &[PolicyPackEntry]) -> serde_json::Value {
    json!(entries.iter().map(section_json).collect::<Vec<_>>())
}

/// The canonical serialization helper re-exported for the tests: the
/// pack's canonical bytes (the №868 preimage of the pack digest).
pub fn canonical_serialization(rules: &[JurisdictionRule]) -> String {
    pack_canonical_serialization(rules)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EU_FORGET: &str =
        "EU\u{1f}forget\u{1f}allow\u{1f}GDPR (EU) 2016/679 Art. 17\u{1f}2026-11-03\u{1f}pack/test";
    const EU_HTTP_POST_LIMIT: &str =
        "EU\u{1f}http_post\u{1f}limit\u{1f}GDPR (EU) 2016/679 Art. 5(1)(c)\u{1f}2026-11-03\u{1f}pack/test";

    fn pack_text(rows: &[&str]) -> String {
        let rules: Vec<JurisdictionRule> = rows
            .iter()
            .map(|row| {
                let f: Vec<&str> = row.split('\u{1f}').collect();
                JurisdictionRule::new(
                    crate::jurisdiction::JurisdictionId::new(f[0]).expect("code"),
                    f[1],
                    match f[2] {
                        "allow" => crate::jurisdiction::PolicyEffect::Allow,
                        "deny" => crate::jurisdiction::PolicyEffect::Deny,
                        _ => crate::jurisdiction::PolicyEffect::Limit,
                    },
                    f[3],
                    f[4],
                    f[5],
                )
                .expect("row")
            })
            .collect();
        let mut text = rows.join("\n");
        text.push_str(&format!("\ndigest={}\n", pack_digest(&rules)));
        text
    }

    #[test]
    fn empty_sources_refuse() {
        let err = build_entries(&[]).unwrap_err();
        assert!(err.contains("no policy source"), "{err}");
    }

    #[test]
    fn secret_in_a_field_refuses() {
        let text = pack_text(&[
            "EU\u{1f}forget\u{1f}allow\u{1f}AKIAIOSFODNN7EXAMPLE (planted, not a norm)\u{1f}2026-11-03\u{1f}pack/test",
        ]);
        let sources = vec![PolicySource::Pack {
            name: "secret.pack".to_string(),
            text,
        }];
        let err = build_entries(&sources).unwrap_err();
        assert!(err.contains("secret-shaped"), "{err}");
        assert!(err.contains("norm_ref"), "{err}");
    }

    #[test]
    fn declaration_is_deterministic() {
        let text = pack_text(&[EU_FORGET, EU_HTTP_POST_LIMIT]);
        let sources = vec![PolicySource::Pack {
            name: "eu.pack".to_string(),
            text: text.clone(),
        }];
        let a = build_entries(&sources).expect("builds");
        let b = build_entries(&sources).expect("builds");
        let da = declaration_json(&a[0]).expect("decl");
        let db = declaration_json(&b[0]).expect("decl");
        assert_eq!(da, db, "the declaration is byte-identical two runs");
        assert!(da.contains(POLICY_PACK_DECLARATION_FORMAT));
        assert!(!da.contains("timestamp"), "no wall-clock in the body");
    }
}
