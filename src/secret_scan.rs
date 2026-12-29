// ── src/secret_scan.rs ───────────────────────────────────────────────
// №1161 (issue #2459, волна W-F): the secret-shape scanner as its own
// LEAF. The patterns and the thresholds were audit.rs's private block;
// the declaration autogeneration (ADR-0245 §2.3 — the №858/№860 secret
// posture: a generated field carrying a secret-shaped string refuses)
// needs the SAME scanner as a public seam — and the №1135 split-debt
// ratchet pins audit.rs under its exception baseline, so the SSOT moves
// OUT as a leaf both consumers share (ONE scanner, two callers — never
// a second pattern set). Zero behavior change: the patterns, the
// thresholds and the matching order are byte-identical to the block
// that lived in audit.rs (the audit SECRETS check rides `use
// crate::secret_scan::looks_like_secret` — the same function object).

/// Substrings that indicate a hardcoded secret.
const SECRET_PATTERNS: &[&str] = &[
    // original 18 — do not modify
    "sk-",
    "sk_",
    "skant",
    "sk-ant",
    "api_key",
    "apikey",
    "API_KEY",
    "secret_key",
    "secretkey",
    "SECRET_KEY",
    "access_token",
    "accesstoken",
    "auth_token",
    "authtoken",
    "private_key",
    "privatekey",
    "token=",
    "TOKEN=",
    // real token formats — naryad #102
    "ghp_",
    "gho_",
    "ghs_",
    "github_pat_", // GitHub (classic + fine-grained)
    "xoxb-",
    "xoxp-",
    "xoxa-",      // Slack
    "glpat-",     // GitLab
    "AIza",       // Google API key
    "-----BEGIN", // PEM private key
];

/// Patterns with their own, lower length threshold — inherently distinctive
/// formats that don't need the generic 30-char guard.
const SHORT_SECRET_PATTERNS: &[(&str, usize)] = &[
    ("AKIA", 20), // AWS access key ID: AKIA + 16 alphanumeric
    ("ASIA", 20), // AWS temporary access key ID: ASIA + 16 alphanumeric
];

/// Minimum string length to be considered a possible secret (generic
/// guard) — the SHARED threshold: the audit's high-precision provider
/// scanner (the Category-A gate) consumes the same constant, one SSOT.
pub const SECRET_MIN_LENGTH: usize = 30;

/// Check if a string literal looks like a hardcoded secret.
pub fn looks_like_secret(s: &str) -> bool {
    let lower = s.to_lowercase();

    // Check short patterns first — they have their own length thresholds
    for (pattern, min_len) in SHORT_SECRET_PATTERNS {
        if s.len() >= *min_len && lower.contains(&pattern.to_lowercase()) {
            return true;
        }
    }

    if s.len() < SECRET_MIN_LENGTH {
        return false;
    }
    for pattern in SECRET_PATTERNS {
        if lower.contains(&pattern.to_lowercase()) {
            return true;
        }
    }
    false
}

/// The secret-posture gate for the GENERATED artifacts (the №858/№860
/// class — №1161 rides it): a generated declaration field that carries a
/// secret-shaped string refuses the generation (fail-closed). The
/// patterns above are the single scanner — this wrapper is the public
/// seam the non-audit consumers call.
pub fn field_carries_secret(s: &str) -> bool {
    looks_like_secret(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_trip_and_innocuous_pass() {
        // the generic 30-char guard over the pattern substrings
        assert!(looks_like_secret(
            "the planted secret_key 0123456789abcdef012345 value"
        ));
        // no assignment operator — the gitleaks generic-api-key rule
        // (which requires keyword=token) stays quiet on the FIXTURE;
        // the audit SSOT pattern ("private_key", 30+ chars) still trips
        assert!(looks_like_secret(
            "private_key 0123456789abcdef0123456789abcdef"
        ));
        // the short distinctive formats need no 30-char guard
        assert!(looks_like_secret("AKIAIOSFODNN7EXAMPLE"));
        // innocuous pointers stay clean (the declaration fields)
        assert!(!looks_like_secret("GDPR (EU) 2016/679 Art. 17"));
        assert!(!looks_like_secret("152-ФЗ «О персональных данных» ст. 21"));
        assert!(!looks_like_secret("Cal. Civ. Code §1798.105 (CPRA)"));
        // below the generic guard and no short pattern — clean
        assert!(!looks_like_secret("short but secretfree"));
    }
}
