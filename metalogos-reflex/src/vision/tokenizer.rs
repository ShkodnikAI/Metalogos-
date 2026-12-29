//! Tokenizer wrapper for Vision R3 (naryad №212).
//!
//! Thin wrapper around the HF `tokenizers` crate (canonical BPE implementation),
//! on the 1.0 pipeline API (tk-encode). Hand-rolling is forbidden: byte-level BPE
//! with a GPT-2-style pre-tokenizer regex silently changes tokenization on
//! non-ASCII input when the regex or merge ranks are wrong (№212, ADR-0124).
//!
//! ## NO network access
//!
//! Loads `tokenizer.json` from the local filesystem. No network.
//! Auto-download is R5 (ADR-0125).

use std::path::Path;

/// Thin wrapper around `tokenizers::Tokenizer` (not Debug — the tk-encode core is not).
pub struct Tokenizer {
    inner: tokenizers::Tokenizer,
}

impl Tokenizer {
    /// Load a tokenizer from `{tokenizer_dir}/tokenizer.json` (the canonical
    /// HF fast-tokenizer format, ~11 MB for Qwen2).
    pub fn from_dir(tokenizer_dir: &Path) -> Result<Self, String> {
        let tokenizer_path = tokenizer_dir.join("tokenizer.json");
        if !tokenizer_path.exists() {
            return Err(format!(
                "Tokenizer::from_dir: tokenizer.json not found at {} \
                 (verify MLOG_VISION_WEIGHTS_DIR layout per \
                 docs/research/naryad-212-weights-manifest.md)",
                tokenizer_path.display()
            ));
        }
        let inner = tokenizers::from_file(&tokenizer_path).map_err(|e| {
            format!(
                "Tokenizer::from_dir: failed to load {}: {}",
                tokenizer_path.display(),
                e
            )
        })?;
        Ok(Self { inner })
    }

    /// Encode a text prompt to token IDs. NO chat template (Z-Image-Turbo T2I,
    /// per diffusers `ZImagePipeline.encode_prompt`): the raw text is encoded
    /// as-is, no BOS/EOS injection.
    pub fn encode(&self, text: &str) -> Result<Vec<u32>, String> {
        // no_specials() ≡ the pre-1.0 encode(text, false)
        let batch = self
            .inner
            .encode(text, &tokenizers::EncodeOptions::no_specials())
            .wait()
            .map_err(|e| format!("Tokenizer::encode: failed to encode: {}", e))?;
        Ok(batch
            .into_iter()
            .next()
            .ok_or_else(|| "Tokenizer::encode: empty batch".to_string())?
            .ids()
            .to_vec())
    }

    /// Number of tokens in the encoding (convenience).
    pub fn count(&self, text: &str) -> Result<usize, String> {
        Ok(self.encode(text)?.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without a real tokenizer.json, we can only test the missing-file path.
    /// This is the CI-safe test — no real weights required.
    #[test]
    fn from_dir_missing_file_errors() {
        let tmp = tempfile::tempdir().expect("tmpdir");
        let result = Tokenizer::from_dir(tmp.path());
        assert!(result.is_err());
        // not Debug (the tk-encode core is not) — no unwrap_err; match the Err
        let err = match result {
            Err(err) => err,
            Ok(_) => panic!("from_dir should refuse a missing tokenizer.json"),
        };
        assert!(
            err.contains("tokenizer.json not found"),
            "err should mention missing file: {}",
            err
        );
    }
}
