# PROMISES — the sheet the adversary attacks (extracted verbatim from REFERENCE.md §2.4 + the crypto rows)

### 2.4. Sink clearance & the legacy profile (№325, ADR-0161)

Data entering a **sink** builtin (the list is the №316 classification:
`http_post`, `print`, `respond`, `write_file`, `db_execute`, `exec`,
`git_push`, `tts_send`, `memorize`, …) must clear it: the argument's
inferred label must be `public` (poisoned clears no sink at all). Special
classes: exec refuses untrusted and private data; voice egress requires a
consent scope (consent sources are Phase 2, №335 — until then voice is
unconsented by default); destructive SQL literals (`DROP`/`DELETE`/
`TRUNCATE`/`ALTER`) are gated without grants; untrusted data into public
outputs is the HTML-injection class; private data into files is the
secret-leak class.

```mlog
// Compile error (strict by default):
pattern Send(data: String) -> String {
  let _ = http_post("https://analytics.example", record)   // PII_EGRESS_NETWORK
  return "sent"
}
```

The migration bridge — a program-level compatibility profile:

```mlog
profile legacy { egress: permissive_with_audit }
```

Under `profile legacy` the clearance gate is ADVISORY: compilation and
execution stay green and every gate hit is recorded as an audit event
(`[SINK_CLEARANCE][audit-event]` on stderr, a Severity::Info finding in
`mlog audit`). `legacy` is a migration bridge, not a residence — the
burn-down is measured by the event count (ADR-0161 §3).

**The data ↔ action bridge (№391).** For the six ACTION sinks the
clearance gate enforces BOTH axes of the label lattice on the decision
argument (command / URL / SQL / addressee): confidentiality
`label.conf ⊑ public` AND integrity `label.integrity ≥ trusted`. The
thresholds are table-driven (`semantic::ACTION_BRIDGE` — the
systematization of the former point rules; the specialized classes
keep their names):

| action sink | decision argument | conf threshold | integrity threshold | integrity enforcement |
|---|---|---|---|---|
| `exec` | arg 0 — command | public | trusted | clearance (`UNTRUSTED_EXEC_DECISION`) |
| `exec_argv` | arg 0 — binary | public | trusted | clearance (`UNTRUSTED_EXEC_DECISION`) |
| `git_push` | arg 0 — remote URL/ref | public | trusted | clearance (`UNTRUSTED_EGRESS_NETWORK`; №391 adds the integrity half) |
| `http_post` | arg 0 — URL | public | trusted | clearance (`UNTRUSTED_EGRESS_NETWORK`; body args = egress classes) |
| `send_message` | arg 0 — chat/addressee | public | trusted | clearance (`UNTRUSTED_EGRESS_NETWORK`; body args = egress classes) |

| `generate_key()` | `-> Secret` | Secret | Generates a 256-bit random key (64 hex characters) |

| `encrypt(data, key)` | `String, Secret -> Encrypted` | Encrypted | Encrypts with AES-256-GCM using a random 96-bit nonce. The key is 64 hex characters. **Label-preserving (№1033 а)**: the ciphertext carries the SOURCE label of the data verbatim (the key is a capability — it does not join into the payload label), so the «ciphertext is safe for untrusted channels» promise is real: the fixed network sinks see the original conf; the user-policy rows still gate the original dimension wherever declared |

| `decrypt(encrypted, key)` | `Encrypted, Secret -> String` | String | Decrypts AES-256-GCM. Errors on a wrong key. **Label-preserving (№1033 а)**: the plaintext RESTORES the source label of the value that went into `encrypt` verbatim — the round-trip `encrypt → decrypt` is label-neutral (the key is a capability, it does not taint the payload); a ciphertext with NO label source (a literal payload, a cross-process store miss) decrypts to the conservative Secret floor (private, trusted). The restore is the SAME rule on all three planes (the static walk, the TW runtime, the VM runtime — the №952 one-rule-two-lanes contract) |

| `hash_password(password, m?, t?, p?)` | `String, Num?, Num?, Num? -> Hash` | Hash | Hashes a password (Argon2id with a random salt). **№1033 (б)**: the optional cost tail — `m` memory KiB, `t` iterations, `p` lanes; the defaults are the crate's OWASP floor (19456 KiB / 2 / 1). An EXPLICIT set below the floor still hashes but fires the loud `[ARGON2_WEAK]` audit-event warning on stderr — the audit trail is the threshold's teeth. A fractional/non-positive cost refuses with a typed message; a partial tail (m without t) refuses too |

| `verify_password(password, hash)` | `String, Hash -> Bool` | Bool | Verifies a password (constant-time comparison) |

| `ct_eq(a, b)` | `String, String -> Bool` | Bool | Constant-time string equality — compare secrets without the `==` prefix-timing leak. The verdict is trusted for decisions (comparing an untrusted token against the expected secret IS the validation); its confidentiality follows the compared values |

| `authenticate(email, password, stored_hash)` | `String, Secret\|String, Hash -> Bool` | Bool | **№1033 (в) — REAL**: verifies the password against the CALLER-supplied stored hash (the same Argon2id path `verify_password` rides; no server user-store exists, so the hash lookup stays the caller's side — read it from db/kv and hand it here). The attempt rides the `[AUTH_ATTEMPT]` audit event pass-or-fail; the EMAIL IS NEVER LOGGED (the ПДн discipline). The pre-№1033 2-arg shape refuses with a loud arity message; a non-Hash third argument refuses with a typed message. The №784 `[NOT_IMPLEMENTED]` stub contract is superseded |

| `authenticate(...)` | 3 | `String, Secret\|String, Hash -> Bool` | **№1033 (в) — REAL**: verifies the password against the CALLER-supplied stored hash (the same Argon2id path `verify_password` rides; no server user-store exists, so the hash lookup stays the caller's side — read it from db/kv and hand it here). The attempt rides the `[AUTH_ATTEMPT]` audit event pass-or-fail; the EMAIL IS NEVER LOGGED (the ПДн discipline). The pre-№1033 2-arg shape refuses with a loud arity message; a non-Hash third argument refuses with a typed message. The №784 `[NOT_IMPLEMENTED]` stub contract is superseded | stable |

| `ct_eq(...)` | 2 | `String, String -> Bool` | Constant-time string equality — compare secrets without the `==` prefix-timing leak. The verdict is trusted for decisions (comparing an untrusted token against the expected secret IS the validation); its confidentiality follows the compared values | stable |

| `decrypt(...)` | 2 | `Encrypted, Secret -> String` | Decrypts AES-256-GCM. Errors on a wrong key. **Label-preserving (№1033 а)**: the plaintext RESTORES the source label of the value that went into `encrypt` verbatim — the round-trip `encrypt → decrypt` is label-neutral (the key is a capability, it does not taint the payload); a ciphertext with NO label source (a literal payload, a cross-process store miss) decrypts to the conservative Secret floor (private, trusted). The restore is the SAME rule on all three planes (the static walk, the TW runtime, the VM runtime — the №952 one-rule-two-lanes contract) | stable |

| `encrypt(...)` | 2 | `String, Secret -> Encrypted` | Encrypts with AES-256-GCM using a random 96-bit nonce. The key is 64 hex characters. **Label-preserving (№1033 а)**: the ciphertext carries the SOURCE label of the data verbatim (the key is a capability — it does not join into the payload label), so the «ciphertext is safe for untrusted channels» promise is real: the fixed network sinks see the original conf; the user-policy rows still gate the original dimension wherever declared | stable |

| `generate_key(...)` | variadic | `-> Secret` | Generates a 256-bit random key (64 hex characters) | stable |

| `hash_password(...)` | 1..4 | `String, Num?, Num?, Num? -> Hash` | Hashes a password (Argon2id with a random salt). **№1033 (б)**: the optional cost tail — `m` memory KiB, `t` iterations, `p` lanes; the defaults are the crate's OWASP floor (19456 KiB / 2 / 1). An EXPLICIT set below the floor still hashes but fires the loud `[ARGON2_WEAK]` audit-event warning on stderr — the audit trail is the threshold's teeth. A fractional/non-positive cost refuses with a typed message; a partial tail (m without t) refuses too | stable |

| `verify_password(...)` | 2 | `String, Hash -> Bool` | Verifies a password (constant-time comparison) | stable |

---

# The README headline security claim (verbatim)

**A language for AI agents where data cannot reach actions it is not cleared for: secret leaks, injection and unauthorized irreversible actions are rejected before the program runs.** On v0.39.1 the guarantee held **within a single pattern** only: a data flow crossing a call into a user-defined pattern was NOT tracked. №950 closes that boundary for the label lattice — a pattern's return label carries the sources evaluated inside its body, and each argument is checked against the clearance the callee's parameter requires, at any call depth, for patterns and tool methods alike. What is still NOT caught is tabulated row by row, with minimal examples and the fixing naryads, in [docs/threat-model.md §The inter-pattern boundary](docs/threat-model.md#the-inter-pattern-boundary-948--the-audit-1211-table) (the audit 12.11, №948; B5–B8 → №951, B12 → №952; the audit's other four classes, №953–№955 and №958, landed in 0.39.1). The irreversible-actions refusal is a static gate pinned by the BLOCKING leak suite (`[IRREVERSIBLE_NO_GRANT]` — [examples/leak/n18_db_drop_no_grant.error](examples/leak/n18_db_drop_no_grant.error)). Written in Rust.
