// ── Phase 6.4/6.5 — Crypto & Auth builtins ───────────────────────────

use crate::interpreter::{SecretString, Value};

use super::core::expect_string_arg;

pub(crate) fn builtin_hash_password(args: &[Value]) -> Result<Value, String> {
    // Accept both String (backward compat) and Secret (secure path).
    // №807 (B2): the Secret is BORROWED, never copied into a plain String —
    // the zero-copy form feeds argon2 directly from the Zeroizing buffer.
    let password: &str = match args.first() {
        Some(Value::String(s)) => s.as_str(),
        Some(Value::Secret(zs)) => zs.as_str(),
        Some(other) => {
            return Err(format!(
                "hash_password() expected String or Secret as first arg, got {}",
                other.type_name()
            ))
        }
        None => return Err("hash_password() requires 1 argument".to_string()),
    };
    // №1033 (б, gh#2138): the OPTIONAL parameter tail —
    // hash_password(password, m?, t?, p?) — the Argon2 cost parameters
    // (m in KiB, t iterations, p lanes). The defaults stay
    // Argon2::default() (the crate's OWASP floor: 19456 KiB / 2 / 1).
    // A configuration BELOW the floor still hashes (the caller may have
    // a reason) but refuses to do it SILENTLY: the [ARGON2_WEAK]
    // audit-event warning rides the log — the audit trail is the
    // threshold's teeth (the spec's «порог слабых конфигураций с
    // аудиторским предупреждением»).
    use argon2::{password_hash::generate_salt, Argon2, Params, PasswordHasher};

    let n = args.len();
    if n > 4 {
        return Err(format!(
            "hash_password() takes at most 4 arguments (password, m, t, p), got {}",
            n
        ));
    }
    let read_cost = |idx: usize, what: &str| -> Result<u32, String> {
        match args.get(idx) {
            Some(Value::Float(f)) => {
                if *f <= 0.0 || f.fract() != 0.0 {
                    return Err(format!(
                        "hash_password() {} must be a positive integer, got {}",
                        what, f
                    ));
                }
                Ok(*f as u32)
            }
            Some(other) => Err(format!(
                "hash_password() {} must be a Num, got {}",
                what,
                other.type_name()
            )),
            None => Err(format!(
                "hash_password() {} is required when later cost arguments are supplied",
                what
            )),
        }
    };
    let params = if n == 1 {
        None
    } else {
        let m = read_cost(1, "m (memory KiB)")?;
        let t = read_cost(2, "t (iterations)")?;
        let p = if n >= 4 {
            read_cost(3, "p (lanes)")?
        } else {
            1
        };
        if m < 8 {
            return Err(format!(
                "hash_password() m (memory KiB) must be >= 8 (the argon2 floor), got {}",
                m
            ));
        }
        if t < 1 {
            return Err("hash_password() t (iterations) must be >= 1".to_string());
        }
        if p < 1 {
            return Err("hash_password() p (lanes) must be >= 1".to_string());
        }
        Some(
            Params::new(m, t, p, None)
                .map_err(|e| format!("hash_password() invalid cost parameters: {}", e))?,
        )
    };
    // The OWASP floor check: the DEFAULT parameters ARE the floor
    // (19456/2/1); an EXPLICIT set below it warns. Only an explicit
    // tail can weaken the hash — the default never does.
    if let Some(p) = &params {
        if p.m_cost() < 19456 || p.t_cost() < 2 {
            eprintln!(
                "[ARGON2_WEAK][audit-event] hash_password(): the cost set (m={} KiB, t={}, p={}) is below the OWASP floor (m>=19456 KiB, t>=2) — the hash computes, the warning rides the audit log",
                p.m_cost(),
                p.t_cost(),
                p.p_cost()
            );
        }
    }
    // Argon2id with random salt — real password hashing (Phase 7.3)
    // Наряд №173: argon2 0.6 dropped `SaltString`. Use `generate_salt()`
    // (returns `[u8; 16]`) and `hash_password_with_salt(password, &[u8])`.
    let salt = generate_salt();
    let hashed = match &params {
        Some(p) => {
            let argon2 = Argon2::new(
                argon2::Algorithm::Argon2id,
                argon2::Version::V0x13,
                p.clone(),
            );
            argon2.hash_password_with_salt(password.as_bytes(), &salt)
        }
        None => Argon2::default().hash_password_with_salt(password.as_bytes(), &salt),
    };
    match hashed {
        Ok(hash) => Ok(Value::Hash(hash.to_string())),
        Err(e) => Err(format!("hash_password() failed: {}", e)),
    }
}

pub(crate) fn builtin_verify_password(args: &[Value]) -> Result<Value, String> {
    // Accept both String (backward compat) and Secret (secure path).
    // №807 (B2): the Secret is BORROWED, never copied into a plain String.
    let password: &str = match args.first() {
        Some(Value::String(s)) => s.as_str(),
        Some(Value::Secret(zs)) => zs.as_str(),
        Some(other) => {
            return Err(format!(
                "verify_password() expected String or Secret as first arg, got {}",
                other.type_name()
            ))
        }
        None => return Err("verify_password() requires 2 arguments".to_string()),
    };
    let hash_str = match args.get(1) {
        Some(Value::Hash(h)) => h.as_str(),
        Some(other) => {
            return Err(format!(
                "verify_password() expected Hash as second arg, got {}",
                other.type_name()
            ))
        }
        None => return Err("verify_password() requires 2 arguments".to_string()),
    };
    // Real Argon2id verification with constant-time comparison (Phase 7.3)
    // Наряд №173: argon2 0.6 `PasswordVerifier<str>` accepts `&str` directly,
    // no need to construct `PasswordHash` first. `Error::Password` variant
    // renamed to `Error::PasswordInvalid` in password-hash 0.6.
    use argon2::password_hash::Error as PhError;
    use argon2::{Argon2, PasswordVerifier};

    let argon2 = Argon2::default();
    match argon2.verify_password(password.as_bytes(), hash_str) {
        Ok(_) => Ok(Value::Bool(true)),
        Err(PhError::PasswordInvalid) => Ok(Value::Bool(false)),
        Err(e) => Err(format!("verify_password() failed: {}", e)),
    }
}

/// `ct_eq(a, b)` — constant-time string equality (N2, gh#1211).
///
/// The secret-comparison builtin: comparing an attacker-controlled
/// token against a stored secret with `==` leaks the common-prefix
/// length through timing; `ct_eq` accumulates the byte difference and
/// answers once — no byte ever short-circuits the loop. The length
/// check returns early: ONLY the lengths (public metadata of any
/// header) leave the accumulator path — the same trade the argon2
/// verifier in `verify_password` makes.
///
/// Both arguments are Strings (loud on anything else — the №514
/// loud-conversion convention; a secret comparator must not guess).
pub(crate) fn builtin_ct_eq(args: &[Value]) -> Result<Value, String> {
    let a = expect_string_arg("ct_eq", args, 0)?;
    let b = expect_string_arg("ct_eq", args, 1)?;
    Ok(Value::Bool(ct_eq_str(&a, &b)))
}

/// The constant-time body: the running XOR/OR accumulator absorbs every
/// byte pair (never branches on a difference); the answer is whether
/// the accumulator stayed zero.
fn ct_eq_str(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub(crate) fn builtin_encrypt(args: &[Value]) -> Result<Value, String> {
    let data = expect_string_arg("encrypt", args, 0)?;
    let key_str = match args.get(1) {
        Some(Value::Secret(zs)) => zs.as_str(),
        Some(other) => {
            return Err(format!(
                "encrypt() expected Secret as second arg, got {}",
                other.type_name()
            ))
        }
        None => return Err("encrypt() requires 2 arguments".to_string()),
    };
    // Real AES-256-GCM with random 96-bit nonce (Phase 7.3)
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Key, Nonce};

    let key_bytes = hex::decode(key_str)
        .map_err(|e| format!("encrypt() invalid key format (expected hex): {}", e))?;
    if key_bytes.len() != 32 {
        return Err(format!(
            "encrypt() key must be 256-bit (64 hex chars), got {} bytes",
            key_bytes.len()
        ));
    }
    let key = Key::<Aes256Gcm>::try_from(key_bytes.as_slice())
        .map_err(|_| "encrypt() key conversion failed".to_string())?;
    let cipher = Aes256Gcm::new(&key);
    let mut nonce_bytes = [0u8; 12]; // 96-bit nonce
                                     // Наряд №173: rand 0.10 — `thread_rng()` → `rng()`, `RngCore` trait
                                     // merged into `Rng`. `fill_bytes` is now a method on `Rng` itself.
    use rand::Rng;
    rand::rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::try_from(nonce_bytes.as_slice())
        .map_err(|_| "encrypt() nonce conversion failed".to_string())?;

    match cipher.encrypt(&nonce, data.as_ref()) {
        Ok(ciphertext) => {
            // Prepend nonce to ciphertext for self-contained Encrypted value
            let mut output = nonce.to_vec();
            output.extend_from_slice(&ciphertext);
            Ok(Value::Encrypted(output))
        }
        Err(e) => Err(format!("encrypt() AES-256-GCM encryption failed: {}", e)),
    }
}

pub(crate) fn builtin_decrypt(args: &[Value]) -> Result<Value, String> {
    let encrypted = match args.first() {
        Some(Value::Encrypted(data)) => data.clone(),
        Some(other) => {
            return Err(format!(
                "decrypt() expected Encrypted as first arg, got {}",
                other.type_name()
            ))
        }
        None => return Err("decrypt() requires 2 arguments".to_string()),
    };
    let key_str = match args.get(1) {
        Some(Value::Secret(zs)) => zs.as_str(),
        Some(other) => {
            return Err(format!(
                "decrypt() expected Secret as second arg, got {}",
                other.type_name()
            ))
        }
        None => return Err("decrypt() requires 2 arguments".to_string()),
    };
    // Real AES-256-GCM decryption (Phase 7.3)
    // Encrypted format: nonce (12 bytes) || ciphertext_with_tag
    use aes_gcm::aead::{Aead, KeyInit};
    use aes_gcm::{Aes256Gcm, Key, Nonce};

    if encrypted.len() < 13 {
        // Need at least 12 (nonce) + 1 (tag minimum)
        return Err("decrypt() invalid encrypted data: too short".to_string());
    }

    let key_bytes = hex::decode(key_str)
        .map_err(|e| format!("decrypt() invalid key format (expected hex): {}", e))?;
    if key_bytes.len() != 32 {
        return Err(format!(
            "decrypt() key must be 256-bit (64 hex chars), got {} bytes",
            key_bytes.len()
        ));
    }

    let (nonce_bytes, ciphertext) = encrypted.split_at(12);
    let nonce = Nonce::try_from(nonce_bytes)
        .map_err(|_| "decrypt() nonce conversion failed".to_string())?;
    let key = Key::<Aes256Gcm>::try_from(key_bytes.as_slice())
        .map_err(|_| "decrypt() key conversion failed".to_string())?;
    let cipher = Aes256Gcm::new(&key);

    match cipher.decrypt(&nonce, ciphertext) {
        Ok(plaintext) => match String::from_utf8(plaintext) {
            Ok(s) => Ok(Value::String(s)),
            Err(_) => Err("decrypt() decrypted data is not valid UTF-8".to_string()),
        },
        Err(_) => Err("decrypt() failed: incorrect key or corrupted data".to_string()),
    }
}

pub(crate) fn builtin_generate_key(args: &[Value]) -> Result<Value, String> {
    let _ = args; // no args needed
                  // Generate a real 256-bit random key (Phase 7.3)
                  // Наряд №173: rand 0.10 API — `rng()` replaces `thread_rng()`,
                  // `RngCore` merged into `Rng`.
    use rand::Rng;

    let mut key_bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut key_bytes);
    let key_hex = hex::encode(key_bytes); // 64 hex chars
    Ok(Value::Secret(SecretString::new(key_hex)))
}

pub(crate) fn builtin_authenticate(args: &[Value]) -> Result<Value, String> {
    let _email = expect_string_arg("authenticate", args, 0)?;
    let password: &str = match args.get(1) {
        Some(Value::Secret(zs)) => zs.as_str(),
        Some(Value::String(s)) => s.as_str(),
        Some(other) => {
            return Err(format!(
                "authenticate() expected Secret or String as password, got {}",
                other.type_name()
            ))
        }
        None => {
            return Err(
                "authenticate() requires 3 arguments (email, password, stored_hash)".to_string(),
            )
        }
    };
    let stored_hash = match args.get(2) {
        Some(Value::Hash(h)) => h.as_str(),
        Some(other) => {
            return Err(format!(
                "authenticate() expected Hash as third arg (the stored hash), got {}",
                other.type_name()
            ))
        }
        None => {
            return Err(
                "authenticate() requires 3 arguments (email, password, stored_hash)".to_string(),
            )
        }
    };
    // №1033 (в, gh#2138): the №784 loud-refusal seam is now a REAL
    // credential check — the caller supplies the STORED hash (no server
    // user-store exists on either backend, so the store lookup stays the
    // caller's side: the pattern reads the hash from its db/kv and hands
    // it here). The verification is the SAME Argon2id path
    // verify_password rides; the outcome rides the AUDIT LOG — the
    // attempt is recorded pass-or-fail, the EMAIL NEVER IS (the ПДн
    // discipline: an identifier does not belong in a security log).
    use argon2::password_hash::Error as PhError;
    use argon2::{Argon2, PasswordVerifier};

    let outcome = match Argon2::default().verify_password(password.as_bytes(), stored_hash) {
        Ok(_) => "pass",
        Err(PhError::PasswordInvalid) => "fail",
        Err(e) => return Err(format!("authenticate() hash verification failed: {}", e)),
    };
    eprintln!(
        "[AUTH_ATTEMPT][audit-event] authenticate(): a credential check ran — outcome: {} (the email is not logged)",
        outcome
    );
    Ok(Value::Bool(outcome == "pass"))
}

// ── Naryad №348: the session mock handlers (builtin_session_login /
// builtin_session_logout) MOVED to src/builtins/session.rs — the real
// session surface over the process-global registry (src/session.rs,
// ADR-0172). `authenticate` became the real caller-supplied-hash check
// (№1033 в): the server user-store remains a separate pillar slice.

// ── Наряд №50 Block 3: SHA-256 / HMAC-SHA-256 / hex builtins ──

pub(crate) fn builtin_sha256(args: &[Value]) -> Result<Value, String> {
    let text = match args.first() {
        Some(Value::String(s)) => s,
        _ => return Err("sha256() requires 1 argument (String)".to_string()),
    };
    use sha2::Digest;
    let result = sha2::Sha256::digest(text.as_bytes());
    Ok(Value::String(hex::encode(result)))
}

pub(crate) fn builtin_hmac_sha256(args: &[Value]) -> Result<Value, String> {
    if args.len() < 2 {
        return Err("hmac_sha256() requires 2 arguments (key, message)".to_string());
    }
    // №807 (B2): the KEY accepts Secret (the RECOMMENDED path — the key
    // stays inside the Zeroizing buffer) and String (backward compat);
    // both are borrowed, no plain-String copy of the key material.
    let key: &[u8] = match &args[0] {
        Value::String(s) => s.as_bytes(),
        Value::Secret(zs) => zs.as_str().as_bytes(),
        _ => return Err("hmac_sha256() key must be String or Secret (the Secret is the recommended path — №807/B2)".to_string()),
    };
    let message = match &args[1] {
        Value::String(s) => s.as_bytes(),
        _ => return Err("hmac_sha256() message must be String".to_string()),
    };
    use hmac::{Hmac, KeyInit, Mac};
    type HmacSha256 = Hmac<sha2::Sha256>;
    let mut mac =
        HmacSha256::new_from_slice(key).map_err(|e| format!("hmac_sha256() invalid key: {}", e))?;
    mac.update(message);
    let result = mac.finalize();
    Ok(Value::String(hex::encode(result.into_bytes())))
}

pub(crate) fn builtin_hex_encode(args: &[Value]) -> Result<Value, String> {
    let text = match args.first() {
        Some(Value::String(s)) => s,
        _ => return Err("hex_encode() requires 1 argument (String)".to_string()),
    };
    Ok(Value::String(hex::encode(text.as_bytes())))
}

pub(crate) fn builtin_hex_decode(args: &[Value]) -> Result<Value, String> {
    let hex_str = match args.first() {
        Some(Value::String(s)) => s,
        _ => return Err("hex_decode() requires 1 argument (String)".to_string()),
    };
    hex::decode(hex_str)
        .map(|bytes| {
            String::from_utf8(bytes)
                .unwrap_or_else(|_| format!("<binary: {} bytes>", hex_str.len() / 2))
        })
        .map(Value::String)
        .map_err(|e| format!("hex_decode() invalid hex: {}", e))
}

// ── Наряд №172: builtin secret() — variant B ──────────────────────────
//
// `secret("KEY")` reads an env var and returns `Value::Secret` directly,
// without the intermediate `coerce_to_declared_type` step that `env()`
// goes through when bound to a `Secret`-typed entity.
//
// Difference from `env()` (intentional, NOT the same function):
//   - `env("KEY")` — LOUD on a missing variable (№481): refuses with the
//     stable code ENV_NOT_FOUND naming the variable; the explicit
//     silence fallback lives in `env_or(name, default)`. Protection is
//     static-only (Category A taint via binding_taint).
//   - `secret("KEY")` — hard-failure: returns `Err` if the var is
//     missing. When you explicitly ask for a secret, a missing env
//     var is a configuration error, not a default-value situation.
//     Returns `Value::Secret` directly (runtime opacity enforced
//     immediately, not only when bound to a Secret-typed entity).
//
// `binding_taint` in `src/audit.rs` treats `"secret"` the same as
// `"env"` — both carry the private label `Labeled(String, Private)` (№544), so
// `respond(secret("KEY"))` triggers `SECRET_LEAK` at compile time.
/// `secret(key)` — reads an environment variable as an OPAQUE `Value::Secret`:
/// hard-failure when the variable is missing, the value never prints,
/// concatenates, or converts to String, and `respond(secret(...))` is
/// rejected at compile time (`SECRET_LEAK`, Category A). See ADR-0116-era
/// threat-model row and `env()` for the readable variant.
pub(crate) fn builtin_secret(args: &[Value]) -> Result<Value, String> {
    let key = expect_string_arg("secret", args, 0)?;
    match std::env::var(&key) {
        Ok(v) => Ok(Value::Secret(SecretString::new(v))),
        Err(_) => Err(format!("secret(): env var '{}' not found", key)),
    }
}
