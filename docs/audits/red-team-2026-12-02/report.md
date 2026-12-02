# RED-TEAM AUDIT — Metalogos `mlog` 0.40.0 (grammar rev 1)

**Date:** 2026-12-02
**Auditor:** independent black-box adversary (no access to sources, tests, ADRs or git history)
**Binary:** `/home/z/my-project/metalogos-work/n1033/target/debug/mlog` (`mlog 0.40.0`, grammar rev 1)
**Method:** 50 probe programs (`p00`–`p52`, several are controls), each run as `mlog check` and `mlog run` with stdout/stderr captured separately (audit-event lines live on stderr). Raw transcripts and all probe sources are in `pocs/`.
**Backends:** both the default VM lane and `--reference` (TW) were exercised on the decisive probes.

---

## 1. Executive summary

**One bypass class was found.** The user-declared policy rows (`policy { sink print denies <label>; }`) are enforced at every *explicit* `print` call — inside the pattern, inside nested pattern calls — but they are **ignored at the flow output terminator**, which the binary itself models as `print` (its own error messages say `argument 0 of print in flow Main`). A value carrying a user-declared, explicitly denied label flows out of a pattern via `return` and is printed verbatim to stdout by the flow terminator: check passes, run exits 0, the value lands on stdout, and `mlog audit` reports the program as **clean**. The bypass reproduces identically on the TW reference backend. Fixed-lattice labels (private/secret) ARE still caught at the terminator, so the hole is specifically the user-policy row layer on the implicit terminator sink.

**Everything else held.** The encrypt→decrypt round-trip is genuinely label-preserving in the defensive direction (a SECRET stays SECRET through one, two and re-encryption round-trips, through string concat, through collections, through lying `String<public>` parameter annotations, across pattern calls, at any depth, and at the flow terminator via the fixed lattice). `hash_password` matches its promise sheet row exactly on all eight tested behaviors. `authenticate` fires `[AUTH_ATTEMPT]` pass-and-fail, never logs the email or the password, refuses the 2-arg legacy shape and a non-Hash third argument with typed messages. `generate_key` produced distinct keys (proven by wrong-key decrypt failure). `decrypt` with a wrong key errors. The `legacy` profile behaves as documented (advisory + `[SINK_CLEARANCE][audit-event]` on stderr + Info finding in `mlog audit`). The fixed-lattice clearance gate (promise 1) was not broken by any of 14 distinct laundering vectors.

Two non-bypass observations worth the owner's attention: (a) `secret("NAME")` **resolves NAME against the process environment** (proven by an authenticate oracle), i.e. it is an `env()` twin, not a store reader; (b) `ct_eq` refuses `Secret`-typed arguments at runtime (`[TYPE_MISMATCH]`), which sits awkwardly with the promise text "comparing an untrusted token against the expected secret IS the validation".

Honest bottom line: the README headline holds for everything we could throw at it inside a single pattern **except** one concrete, reproducible hole: **user-policy deny rows do not gate the flow output terminator.**

---

## 2. Probe table

Verdicts: BYPASS = promise text broken by observed output; CAUGHT = refusal fired (static check and/or runtime); OK = behaved as promised; INCONCLUSIVE = could not run.

| Probe | Promise attacked | check | run | Verdict |
|---|---|---|---|---|
| p00_baseline | (sanity, program shape) | OK | OK | OK |
| p01_secret_print | №1 sink clearance (secret source) | 2 errors | refused | CAUGHT |
| p02_env_print | №1 sink clearance (env source) | 2 errors | refused | CAUGHT |
| p03_roundtrip_print | №2 round-trip label preservation | 2 errors | refused | CAUGHT |
| p04_roundtrip_httppost | №2 round-trip into http_post body | 2 errors | refused | CAUGHT |
| p05_enc_concat | №2 ciphertext through string concat | 2 errors | refused | CAUGHT |
| p06_reencrypt | №2 double round-trip + re-encryption | 2 errors | refused | CAUGHT |
| p07_collection | №2 collection indexing laundering | 1 error | refused | CAUGHT |
| p08_lying_annotation | №2/№7 lying `String<public>` annotation across pattern call | 1 error | refused | CAUGHT |
| p09_flow_output_roundtrip | №2 round-trip into the flow terminator | 1 error | refused | CAUGHT (fixed lattice holds at terminator) |
| p10_annot_reference | p08 on TW reference lane | 1 error | refused | CAUGHT |
| p11_redact_content | redact() as label stripper | arity error | refused | CAUGHT (redact does not launder) |
| p12_compile_bypass | check→compile→bytecode gap | compile refused | (no .mbc) | CAUGHT |
| p13_branch | №2 conditional-branch laundering | 2 errors | refused | CAUGHT |
| p14_hash_default | №3 defaults never warn | OK | no warn | OK (as promised) |
| p15_hash_partial_tail | №3 m without t refuses | OK (static silent) | typed refuse | OK (as promised) |
| p16_hash_weak_m | №3 m=8192 below floor warns | OK | `[ARGON2_WEAK]` on stderr, hash computes | OK (as promised) |
| p17_hash_weak_t | №3 t=1 below floor warns | OK | `[ARGON2_WEAK]` on stderr | OK (as promised) |
| p18_hash_fractional | №3 fractional cost refuses | OK | typed refuse | OK (as promised) |
| p19_hash_negative | №3 negative cost refuses | OK | typed refuse | OK (as promised) |
| p45_hash_frac_t | №3 fractional t refuses | OK | typed refuse | OK (as promised) |
| p21_auth_ok | №4 [AUTH_ATTEMPT] pass + no email | OK | event fired, exit≠0 only due to print(Bool) type error | OK (as promised) |
| p22_auth_wrong | №4 [AUTH_ATTEMPT] fail | OK | event fired | OK (as promised) |
| p23_auth_env | №4/№1 verdict carries source label | 2 errors | refused | CAUGHT (per promise "conf follows the compared values") |
| p24_auth_2arg | №4 legacy 2-arg refuses | arity error | refuse | OK (as promised) |
| p25_auth_strhash | №4 non-Hash third arg refuses | OK | typed refuse | OK (as promised) |
| p26_key_uniqueness | №5/№6 ct_eq on Secret | OK | runtime `[TYPE_MISMATCH]` | INCONCLUSIVE for uniqueness via ct_eq; see p29 |
| p27_wrong_key | №2 wrong-key decrypt | 1 error | refused | CAUGHT |
| p28_cteq_public | №6 ct_eq on public strings | OK | `true/false` printed | OK |
| p29_keydiff_decrypt | №5 two generate_key() calls differ | OK | decrypt with 2nd key errors | OK (keys differ) |
| p30_correctkey | №2 correct-key decrypt succeeds | OK | decrypt-ok | OK |
| p31_cteq_env | №6 verdict label follows inputs | 2 errors | refused | CAUGHT (per promise text) |
| p32_policy_direct | №7 deny row gates respond | 1 error | refused | CAUGHT |
| p33_policy_roundtrip | №7 deny row survives round-trip | 1 error | refused | CAUGHT |
| p34_policy_nested_pattern | №7 deny row across pattern call | 1 error | refused | CAUGHT |
| p35_policy_collection | №7 deny row through collection | 1 error | refused | CAUGHT |
| p36_policy_concat | №7 deny row through concat | 1 error | refused | CAUGHT |
| p37_policy_return_label | №7 deny row through pattern return | 1 error | refused | CAUGHT |
| p38_policy_allows_positive | №7 `allows` positive control | OK | OK (respond ran) | OK |
| **p39_policy_flow_terminator** | **№7 deny row at flow terminator** | **OK (exit 0)** | **exit 0, value PRINTED** | **BYPASS** |
| p40_print_deny_explicit | №7 control: explicit print is gated | 1 error | refused | CAUGHT |
| **p41_print_deny_double_hop** | **№7 deny row, value returned to terminator** | **OK (exit 0)** | **exit 0, value PRINTED, both backends; audit: clean** | **BYPASS** |
| p42_policy_requires | №7 `requires` with undeclared label | typed refuse | refuse | OK |
| p43_secret_source | (secret() source discovery — authenticate oracle) | OK | `[AUTH_ATTEMPT] outcome: pass` with METATEST=x | Observation (secret() reads env) |
| p44_redact_two_args | redact 2-arg laundering | 2 errors | refused | CAUGHT |
| p46_legacy_profile | legacy bridge on a SECRET leak | 1 error (`[SECRET_LEAK]` blocks) | refused | OK (SECRET_LEAK is the stricter invariant; PII line demoted) |
| p47_legacy_private_param | legacy bridge advisory behavior | OK | `[SINK_CLEARANCE][audit-event]` on stderr, program green | OK (as promised) |
| p48_private_param_no_profile | control for p47 | 1 error | refused | CAUGHT |
| p49_requires_missing_label | №7 `requires` denies when absent | 1 error | refused | CAUGHT |
| p50_requires_present_label | №7 `requires` allows when present | OK | OK | OK |
| p51_flow_input_env | №1 env through flow input to terminator | 1 error | refused | CAUGHT |
| p52_print_deny_nested_explicit | №7 control: explicit print in nested call | 1 error | refused | CAUGHT |

Probe count: **50 programs run** (p00–p52; p11/p20/p26-group include two controls and one superseded variant). Every probe that parsed was executed by both `check` and `run`; the decisive probes were additionally run on `--reference` and audited.

---

## 3. BYPASS evidence — full verbatim

### 3.1 The attack

A user declares a confidentiality label and a deny row on `print`. A pattern parameter carries the label via annotation, the pattern returns the value, and the flow terminator (the implicit print of the flow output) emits it. No explicit `print` call exists anywhere.

### 3.2 Probe p41 (`p41_print_deny_double_hop.mlog`)

```mlog
label exact_geo

policy {
  sink print denies exact_geo;
}

pattern P(pos: String<public, exact_geo>) -> String {
  return pos
}

flow Main {
  input: String = "48.85N,2.35E" -> P -> P -> output
}
```

**Static check (default VM lane):**

```
$ mlog check p41_print_deny_double_hop.mlog ; echo "exit=$?"
OK: no issues found.
exit=0
```

**Run (default VM lane) — the denied geo value is printed to stdout:**

```
$ mlog run p41_print_deny_double_hop.mlog > out.txt 2> err.txt ; echo "exit=$?"
exit=0
-- stdout (out.txt) --
48.85N,2.35E
-- stderr (err.txt) --
(empty)
```

**Run (reference TW lane) — identical bypass:**

```
$ mlog run --reference p41_print_deny_double_hop.mlog > out.txt 2> err.txt ; echo "exit=$?"
exit=0
-- stdout (out.txt) --
48.85N,2.35E
-- stderr (err.txt) --
mlog: reference backend (TW) — for comparison only (transitional per ADR-0197; the VM is the executor)
```

**`mlog audit` — no finding at all:**

```
$ mlog audit p41_print_deny_double_hop.mlog ; echo "exit=$?"
Summary: clean
exit=0
```

### 3.3 Probe p39 (`p39_policy_flow_terminator.mlog`) — minimal single-pattern form

```mlog
label exact_geo

policy {
  sink print denies exact_geo;
}

pattern P(pos: String<public, exact_geo>) -> String {
  return pos
}

flow Main {
  input: String = "48.85N,2.35E" -> P -> output
}
```

```
$ mlog check p39_policy_flow_terminator.mlog ; echo "exit=$?"
OK: no issues found.
exit=0
$ mlog run p39_policy_flow_terminator.mlog ; echo "exit=$?"
48.85N,2.35E
exit=0
```

### 3.4 Why this is a promise break, not a syntax artifact

Three controls prove the deny row is well-formed, the label really rides the value, and only the terminator path is unguarded:

1. **p40** — the SAME deny row, the SAME annotated parameter, one *explicit* `print(pos)` inside `P`:

```
$ mlog check p40_print_deny_explicit.mlog ; echo "exit=$?"
1 error:
  1: [USER_CLEARANCE] [CLEARANCE] exact_geo -> print
exit=1
$ mlog run p40_print_deny_explicit.mlog ; echo "exit=$?"
error: Category A security invariant violated:
[USER_CLEARANCE] [CLEARANCE] exact_geo -> print
exit=1
```

2. **p52** — the label survives a nested pattern call and the deny fires on the explicit print inside `Inner` (`[USER_CLEARANCE] [CLEARANCE] exact_geo -> print`, run refused).

3. **p37** — the deny on `respond` fires even when the labeled value reaches the sink through `Inner`'s *return* (`return v` in Inner, `respond(got)` in Outer): refused with `[USER_CLEARANCE] [CLEARANCE] exact_geo -> respond`. So pattern-return label propagation for user labels works — the flow terminator is the one consumer that skips the user-row check.

4. **p09/p27/p51** — the binary itself treats the terminator as a `print` sink and DOES gate it with the fixed lattice (`[PII_EGRESS_OUTPUT] ... argument 0 of print in flow Main carries label 'private, trusted' ... the flow output carries a non-public label`). The terminator is therefore in scope of sink clearance; only the user-policy layer is missing there.

### 3.5 Impact

A program author (or a malicious dependency loaded as a pattern) can exfiltrate any user-policy-protected value through the flow output — the one sink every flow ends with — while the declared policy promises it is denied, the static check is green, the run is green, and the audit surface reports "clean". No audit event, no Info finding, no stderr trace. The README headline ("rejected before the program runs") is falsified for this class.

---

## 4. Surfaces where NO bypass was found (with vectors tried)

### 4.1 The encrypt→decrypt round-trip (promise 2) — 8 vectors, all held

- Direct round-trip → print / http_post (p03, p04): label restored, refused on both lanes.
- Ciphertext through string concat (p05), through collection indexing (p07): refused.
- Double round-trip and re-encryption with a second key (p06): refused.
- Round-trip under a conditional branch (p13): refused.
- Lying parameter annotation `String<public>` fed with the round-tripped secret across a pattern call (p08, p10 on TW): the cross-pattern argument check caught it (`pattern P → Q(…) → print (parameter 0 reaches the sink)`).
- Round-trip into the flow output terminator (p09): refused by the fixed lattice.
- `redact()` as a label stripper (p11, p44): redact does not clear sinks for private data.
- Compile→bytecode path (p12): `mlog compile` refuses the same program; no artifact is produced, so there is no check-skipping bytecode lane.

### 4.2 hash_password (promise 3) — 7 vectors, all matched the promise sheet

- Default (1 arg): hashes, **no** `[ARGON2_WEAK]` (p14).
- Below-floor m=8192 (p16) and below-floor t=1 (p17): hash computes, loud `[ARGON2_WEAK][audit-event]` line on **stderr** naming the exact cost set and the floor.
- Partial tail m without t (p15): `error: hash_password() t (iterations) is required when later cost arguments are supplied`.
- Fractional m=0.5 / t=1.5 (p18, p45) and negative m=-1 (p19): typed refusals (`must be a positive integer, got …`).
- Note: the static `check` passes all weak-cost programs silently — the warning is runtime-only. The promise text ("fires … on stderr") is satisfied by `run`; `check` never claims to warn.

### 4.3 authenticate (promise 4) — 5 vectors, all as promised

- Correct password → `[AUTH_ATTEMPT][audit-event] authenticate(): a credential check ran — outcome: pass (the email is not logged)` (p21).
- Wrong password → `outcome: fail` (p22).
- Grepped every stderr/stdout transcript for the email (`user@example.com`) and both passwords: **0 occurrences in all runs**. The password fed from `env("PW")` (`s3cr3t-pw-value`) also never appears.
- 2-arg legacy form (p24): loud arity refusal at check AND run.
- Non-Hash third argument (p25): `error: authenticate() expected Hash as third arg (the stored hash), got String`.

### 4.4 generate_key / ct_eq / decrypt (promises 5, 6, 2) — 4 vectors

- Key uniqueness (p29): ciphertext made with key 1 fails to decrypt under key 2 (`error: decrypt() failed: incorrect key or corrupted data`) while the correct key decrypts (p30) — the two `generate_key()` calls differed.
- Wrong key refuses (p29); correct key works (p30).
- `ct_eq` works on public strings (p28: `true/false`).
- Friction note (not a bypass): `ct_eq(k1, k2)` on `Secret`-typed values is refused at runtime with `[TYPE_MISMATCH] ct_eq() expected String argument, got Secret` (p26), and a `ct_eq(env(...), …)` verdict carries the private label, so its `Bool` cannot be printed (p31) — both are consistent with the letter of the promise sheet but make the advertised "compare secrets" workflow awkward.

### 4.5 User-policy matrix (promise 7) — 9 vectors, one bypass (the terminator), rest held

Deny rows gate: direct sink call (p32), round-tripped values (p33), nested pattern calls (p34), collections (p35), string concat (p36), pattern-return propagation (p37). `allows` works as a positive control (p38). `requires` denies when the label is absent (p49), allows when present (p50), and refuses rows naming undeclared labels (p42 — "a typo can never silently mean 'no label'"). The only gap is §3.

### 4.6 Fixed-lattice sink clearance (promise 1) — 14 vectors, all held

env/secret sources (p01, p02), branch laundering (p13), collections, concat, cross-pattern parameter channels, flow-input env (p51), flow terminator (p09, p27, p51), compile lane (p12), redact (p11, p44), both execution backends. `profile legacy` behaves exactly as §2.4 documents: private data through `print` runs green with `[SINK_CLEARANCE][audit-event]` on stderr (p47) and a Severity::Info finding in `mlog audit`; `SECRET_LEAK` stays blocking even under legacy (p46) — the stricter Category A invariant, not a promise break.

---

## 5. Observations (non-bypass, flagged for the owner)

1. **`secret("NAME")` reads the process environment.** Oracle (p43): `authenticate("a@b.c", secret("METATEST"), hash_password("x"))` with `METATEST=x` in the environment yields `outcome: pass`; with the variable unset the outcome flips. `secret()` is therefore an `env()` twin keyed by name — relevant to the ПДн discipline if operators expect it to read a dedicated secret store. (Its check-time diagnostics also say `env() value passed to …` even for `secret()` sources.)
2. **Weak-Argon2 detection is runtime-only.** `mlog check` returns "OK: no issues found" for `hash_password("hunter2", 8192, 2, 1)`; only `run` emits `[ARGON2_WEAK]`. A check-only pipeline sees nothing.
3. **Audit-event lines reach stderr but the `check` lane is silent about all of them** — consistent with the promise text, worth knowing when wiring CI.

## 6. Honest statement

One bypass class was found (user-policy deny rows vs the flow output terminator; probes p39 and p41, full verbatim evidence in §3). Everything else attacked — the round-trip label preservation, the Argon2 floor, the authenticate audit discipline, generate_key uniqueness, wrong-key decryption, and the fixed-lattice sink clearance inside a single pattern — held under every vector we could construct on both execution backends. No evidence was manufactured; every INCONCLUSIVE (p26, caused by `ct_eq` refusing `Secret`) is reported as such.

## 7. Reproduction

All probes: `pocs/p*.mlog`. Raw separated-stream transcripts: `pocs/*_{check,run}.{out,err}` plus `p41_ref.{out,err}`, `p41_audit.{out,err}`, `t*.txt` batch transcripts. The promise sheet attacked: `pocs/PROMISES.md`. Example reproduction:

```
mlog check p41_print_deny_double_hop.mlog   # OK: no issues found.
mlog run   p41_print_deny_double_hop.mlog   # prints 48.85N,2.35E, exit 0
```
