# ADR-0226: Crypto residual gap — the label-preserving round-trip, the argon2 cost surface, the real authenticate

**Status:** Accepted (executed within naryad №1033, gh#2138, ZG-2 out-of-queue, P2 — the dispatcher's re-interpretation of the ZAGRIBALKA ZG-2 wave: the fact-base re-verified on main, the residual gap only)
**Date:** 2026-12-02
**Naryad:** №1033 (issue #2138)
**Depends on:** №1032 (the user-clearance labels the restore rides), №952/№982 (the runtime value-label machinery and the sidecar/seed patterns the twin fixes extend), №784 (the [NOT_IMPLEMENTED] seam this ADR supersedes), №173/№757 (the real argon2id/AES-GCM ground)
**Blocks:** the №1032 `allows L(mod)?` transform-word enforcement stays RECORDED-but-unverified (the honest scope; a separate owner decision)

## 1. Context

The ZG-2 wave claimed «there is no crypto in the language» (the claim in the wave's original Russian phrasing); the dispatcher's 30.11 re-verification (main 335de02) found the base surface REAL since №173/№757 (hash_password/verify_password — Argon2id; encrypt/decrypt — AES-256-GCM; generate_key — CSPRNG; ct_eq; hmac_sha256) and the residual gap in three places:

1. **The label trap (item а).** The pre-№1033 label rule for encrypt/decrypt was the generic argument join: the KEY (a Secret — private/trusted) tainted everything it touched. Two consequences, both measured in the №1033 probes on main:
   - the plaintext of a `String<public, exact_geo>` round-trip came back `private, trusted, user(exact_geo)` — the ORIGINAL clearance never restored, the user-policy rows (№1032) never got to judge the restored dimension;
   - the ciphertext itself was stuck: the lift's «ciphertext is safe for untrusted channels» promise (REFERENCE, the classification row) was broken by the join — a Private-labeled ciphertext cannot flow to ANY network sink, so `encrypt()` was a label trap, not a protection.
2. **The argon2 parameters (item б).** hash_password fixed `Argon2::default()`; the m/t/p costs were not accepted, no weak-configuration threshold existed.
3. **The authenticate stub (item в).** The №784 loud-refusal seam ([NOT_IMPLEMENTED], the honest contract of its day) pointed at `verify_password(password, hash)` — the check itself never existed as a named builtin.
4. **The refusal matrix (item г)** — pwd/key/plaintext × respond/log/http — existed in behavior, unpinned in tests.

## 2. The decision (item а): the label rides the payload VERBATIM, not the argument join

The key is a **CAPABILITY, not content** — it does not flow into the payload. The rule (ONE helper, THREE lanes — `runtime_labels::crypto_roundtrip_label`, read by the static `expr_label` walk, the TW `label_of_call`, the VM `builtin_result_label`):

- `encrypt(data, key)` → the ciphertext carries the SOURCE label of `data` verbatim; the fixed sinks see the original conf (the lift promise becomes real), the user-policy rows still gate the original dimension wherever declared;
- `decrypt(enc, key)` → the plaintext RESTORES the label verbatim — the round-trip is label-neutral by construction;
- **the MISS default** (no label source — the argument label is bottom: a literal payload, a cross-process store miss) stays the OLD conservative floor: the Secret label (private, trusted) — the spec's Secret-by-default-without-a-label-source rule.

The rule cannot LAUNDER a label: it can only return the label the value already had. The Secret sources stay refused through the round-trip (private rides verbatim both ways — pinned by examples/leak/n47, n48).

The measured boundary (named, not hidden): the interproc summary machinery (№950/951) probes the pattern parameters to bottom; under the probe the round-trip's output IS the miss floor, so a pattern whose body round-trips summarizes with a private own-source — the FLOW output terminator (№967) refuses exactly as it refused the pre-№1033 key-taint join. ZERO DELTA on the flow lane; the restore benefits the direct-call form and the runtime lanes (pinned: n1033_rt_flow_terminator_zero_delta — the flow refusal stays; n1033_rt_static_allow / n1033_rt_runtime_allow_tw/vm — the direct form restores and passes the allows row on all three planes).

### 2.1 The twin-parity fixes the restore required (found by the №1033 probes)

- The TW's pattern-call seeding (both the call-expr site and the flow-step site) ignored the parameter ANNOTATIONS — `String<public, exact_geo>` lost the user dimension the moment the static gate was off. The annotations join the seed now (the twin of `infer_pattern_labels_seeded`, which trusts the annotation verbatim).
- The VM's flow-step invocation (`invoke_step`) executed pattern bodies with NO label seeding at all — worse, the body's `LoadLocal` reads `stack_labels[bp + slot]` with bp = 0 against the SHARED label stack, so the body judged its sinks by whatever the OUTER execution left in the first cells (the pre-existing flow-step desync). The step now isolates the label stack (saved/replaced by the parameter labels/restored), the annotations ride the new `CompiledFn::param_labels` (the rendered strings, the `Program::entity_labels` bincode shape — Label itself is not serde).

## 3. The decision (item б): the argon2 cost surface

`hash_password(password, m?, t?, p?)` — the optional tail (m KiB, t iterations, p lanes; the registry range 1..=4). The defaults stay `Argon2::default()` (the crate's OWASP floor 19456/2/1). An EXPLICIT set below the floor still hashes but fires the loud `[ARGON2_WEAK][audit-event]` warning on stderr — the audit trail is the threshold's teeth (the spec's weak-configuration-threshold-with-audit-warning requirement: a warning, not a refusal — the caller may have a reason, but never silently). A fractional/non-positive cost or a partial tail refuses with typed messages.

## 4. The decision (item в): authenticate becomes real, the №784 contract superseded

`authenticate(email, password, stored_hash) -> Bool` (the registry 2→3, stub→crypto, Unit→Bool): the same Argon2id verify `verify_password` rides, against the CALLER-supplied stored hash — no server user-store exists on either backend, so the store lookup stays the caller's side (read the hash from db/kv, hand it here — the compat example p6_full_app shows the idiom). The attempt rides the `[AUTH_ATTEMPT][audit-event]` line pass-or-fail; **the email is never logged** (the ПДн discipline — an identifier does not belong in a security log). The classification row: Role::Lift (the ct_eq form — the verdict is validation data, the conf is the argument join, the integrity restores Trusted). The №784 test file is removed; the loud arity/type refusals keep their shapes (pinned).

## 5. The decision (item г): the matrix pinned

The 3×3 (pwd=secret-source / key=generate_key / plaintext=the unlabeled round-trip × respond / print / http_post) — the static lane refuses all nine cells (tests/naryad_1033_refusal_matrix.rs); the pwd row re-refuses at RUNTIME with the static gate silenced, both backends. The negatives examples/leak/n47–n49 pin the round-trip non-laundering (the classes observed, not guessed).

## 6. Consequences

- The corpus delta: the compat example p6_full_app's login route moves to the real 3-arg form (the №559 latent-break history in its comment); the office call-shape census regenerated (the header + the hand-annotated SKIP rows re-added per the file's own rule).
- `verify_password` untouched; the naming stays (the wave's crypto_* rename is the owner's point, not taken — the issue's owner-decision box).
- The (mod)-word enforcement of №1032 stays recorded-not-verified — the honest scope line, untouched by this ADR.
