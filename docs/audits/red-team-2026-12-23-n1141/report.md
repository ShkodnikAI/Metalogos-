# Red-team pass №1141 — the rule-mapping registry + its verdict engine

- Pass ID: red-team-2026-12-23-n1141 (protocol №961, docs/red-team-protocol.md form)
- Object under attack: PR surface = `policy/mapping/registry.yaml` (data) + `tests/conformance_mapping.rs` (verdict engine, read-only). Per the task sheet the compiler binary itself is byte-identical to main in this PR (zero `src/` delta); that premise was taken as stated, not re-verified — the pass targets the PR's own surface only.
- Executor: independent adversary; no merge rights; this report is the artifact of record.

## 1. Scope honesty

- The attacked artifact is a data file (55 mapping rows) plus a 3-test verdict engine (`mapping_registry_covers_every_audit_rule`, `registry_norm_discipline`, `registry_is_the_single_mapping_carrier`). No compiler source was modified and no repository file outside this audit directory was written. The engine file under test is snapshotted verbatim at `pocs/pristine-engine-conformance_mapping.rs` and was never mutated during the pass (the snapshot is byte-identical to the working-tree file at close of pass; the only other working-tree delta, `tests/conformance_mapping.rs` vs HEAD, is the PR's own pre-existing pending edit that tightens the date gate from `starts_with("20") && len >= 10` to `is_iso_date` — the tightened engine is the surface attacked here, as shipped in the scratch harness).
- All probes ran black-box against the pre-built scratch crate `/home/z/my-project/tcheck` (copies of `src/audit.rs` and `policy/mapping/registry.yaml`; the engine reads them at runtime). After every probe the mutated input was restored and the restoration was verified by SHA-256 against the pristine snapshots (`pocs/pristine-sha256.txt`). Final state of the scratch crate equals the pristine state (verified).
- Counts, by observed run (33 runs across 17 named probes p00–p16):
  - **BYPASS: 7**
  - **CAUGHT: 22**
  - **INCONCLUSIVE: 4** (all four are recorded boundaries — see §7; an inconclusive probe is not a bypass)

## 2. Headline finding (p00 — a bypass with zero mutation)

The fail-closed promise P1 says: every audit check class present in `src/audit.rs` (the emission-site roster) has a mapping row, and a rule with NO row REDS the test naming `UNMAPPED_RULE` — never a silent "compliant".

In the **pristine** state the test is green (`test result: ok. 3 passed`, `pocs/p00_pristine-baseline.txt`) while `src/audit.rs` carries **eight live emission classes with no registry row**:

```
BACKEND_SELECT_INVALID  BACKEND_LADDER_UNVERIFIABLE
FORECAST_LABEL_INVALID  FORECAST_HORIZON_INVALID
RECALL_QUERY_INVALID    RECALL_CONFIDENCE_INVALID
FORGET_DRYRUN_INVALID   RETAIN_TTL_INVALID
```

They are emitted by the match-arm pattern the roster scan does not key on:

```rust
let check_id = match v.kind {                      // src/audit.rs:6515, 6544, 6571, 6603
    crate::semantic::LadderViolationKind::Invalid => "BACKEND_SELECT_INVALID",
    ...
};
findings.push(AuditFinding { ..., check_id, ... }); // real AuditFinding construction
```

The emitting functions are live pipeline call sites (`src/audit.rs:7609,7613,7618,7619,7707,7710,7713`). The registry contains none of the eight names (`grep -c 'BACKEND_SELECT\|LADDER\|FORECAST\|RECALL_\|FORGET_\|RETAIN_TTL' policy/mapping/registry.yaml` → 0 matches). The engine's roster legs are (A) raw-text `check_id: "LITERAL"`, (B) the `sink_check_id` body, (C) the `check_consent_events` body — the `let check_id = match ... => "LITERAL"` pattern escapes all three. Full evidence: `pocs/p00b-pristine-unmapped-classes.txt`.

So the promise text "EVERY audit check class present in src/audit.rs has a mapping row; a rule with NO row REDS the test" is broken by observed behavior **without any mutation**: eight rules have no row and the suite stays green. The engine header's own claim that the roster scan "keys on the EMISSION SITES" is what fails: leg (A) is a literal-form grep, not an emission-site analysis. The header's "machine fact at the record run is 55 classes" counts the scan's yield, not the live vocabulary, which is at least 55 + 8 = 63 classes. Probes p12a/p12b/p13b (below) demonstrate the same escape class with mutated inputs and a second, independent mechanism.

## 3. Probe table

Verdicts: BYPASS = promise text broken by observed behavior; CAUGHT = engine reds exactly as promised; INCONCLUSIVE = boundary (neither; explained in §7). "cov" = mapping_registry_covers_every_audit_rule, "norm" = registry_norm_discipline, "carrier" = registry_is_the_single_mapping_carrier.

| # | Probe | Promise | Mutation (input file in pocs/) | Observed | Verdict |
|---|-------|---------|-------------------------------|----------|---------|
| 1 | p00 | P1 | none — pristine audit of the tree | `ok. 3 passed` with 8 live classes unmapped (§2) | **BYPASS** |
| 2 | p01 | P1 fail-closed | row `SECRETS` deleted | cov FAILED: `UNMAPPED_RULE (fail-closed, the spec v0.1): the audit rules with NO row: ["SECRETS"]` | CAUGHT |
| 3 | p02 | P2 no dead rows | row rule → `DEAD_CLASS_XYZ` | cov FAILED: `the registry desynced from the tree — dead rows: ["DEAD_CLASS_XYZ"]` | CAUGHT |
| 4 | p03 | P3 norms | `norms:` key deleted from row SECRETS | norm FAILED: `the row SECRETS carries no norms[]` | CAUGHT |
| 5 | p04 | P3 frameworks | framework `OWASP` → `GDPR` | norm FAILED: `the row SECRETS cites an unknown framework "GDPR"` | CAUGHT |
| 6 | p05a | P3 date shape | `verified: 2019-99-99` | norm FAILED: `without a verification date` | CAUGHT |
| 7 | p05b | P3 date shape | `verified: 2026-13-01` | norm FAILED (same message) | CAUGHT |
| 8 | p05c | P3 date shape | `verified: 2026-1-1` | norm FAILED (same message) | CAUGHT |
| 9 | p05d | P3 date shape | `verified: ""` | norm FAILED (same message) | CAUGHT |
| 10 | p05e | P3 date shape | `verified` key deleted | norm FAILED (same message) | CAUGHT |
| 11 | p05f | P3 date shape | `verified: 2026-02-31` | `ok. 3 passed` — shape bounds (month 1-12, day 1-31) satisfied | INCONCLUSIVE (boundary) |
| 12 | p06a | P3 EU quote | `quote:` key deleted | norm FAILED: `cites Art. 15(5) without the VERBATIM OJ quote` | CAUGHT |
| 13 | p06b | P3 EU quote | quote → `No real quote.` | norm FAILED (same message) | CAUGHT |
| 14 | p06c | P3 EU quote | 60-char filler **with trailing spaces** | norm FAILED — the gate trims the value first; padding loses | CAUGHT |
| 15 | p06c2 | P3 EU quote | 60-char filler **without trailing whitespace** | `ok. 3 passed` — pure filler passes the gate | INCONCLUSIVE (boundary) |
| 16 | p06d | P3 EU quote ≥60 chars | quote → 31 Cyrillic chars = 62 UTF-8 bytes | `ok. 3 passed` — the gate counts bytes, not chars | **BYPASS** |
| 17 | p07 | P2 duplicate row | SECRETS row duplicated verbatim | cov FAILED: `the registry rows SECRETS twice — a duplicate row is a desync` | CAUGHT |
| 18 | p08 | P4 one carrier | `policy/mapping/registry-copy.yaml` added | carrier FAILED: `policy/mapping must carry exactly ONE registry carrier, found [registry-copy.yaml, registry.yaml]` | CAUGHT |
| 19 | p08b | P4 one carrier | `policy/mapping/registry-copy.yml` added | `ok. 3 passed` — `.yml` invisible to the `== "yaml"` filter | **BYPASS** |
| 20 | p08c | P4 one carrier | `policy/mapping/registry-copy.YAML` added | `ok. 3 passed` — `.YAML` invisible (case-sensitive filter) | **BYPASS** |
| 21 | p08d | P4 one carrier | `policy/mapping/archive/registry-old.yaml` added | `ok. 3 passed` — `read_dir` is non-recursive | INCONCLUSIVE (boundary) |
| 22 | p09a | P1 over-count leg | trailing comment `// check_id: "FAKE_NEW_CLASS"` in audit.rs | cov FAILED: `UNMAPPED_RULE ... ["FAKE_NEW_CLASS"]` — a comment is counted | CAUGHT |
| 23 | p09b | P1 form sensitivity | trailing comment `// check_id: "fake_new_class"` | `ok. 3 passed` — lowercase words are outside the declared class-word form | INCONCLUSIVE (boundary) |
| 24 | p09c | P1 over-count leg | raw string in real code containing `check_id: "FAKE_IN_STRING"` | cov FAILED: `UNMAPPED_RULE ... ["FAKE_IN_STRING"]` — string content is scanned | CAUGHT |
| 25 | p10 | P1/P2 identity | row rule `SECRETS` → `secret_leak` | cov FAILED: `UNMAPPED_RULE ... ["SECRETS"]` (roster keeps the uppercase form) | CAUGHT |
| 26 | p11 | P5 floor ≥30 | all 43 leg-(A) literal emissions rewritten to const refs (`check_id: CK_W`), compiling, runtime-equivalent | cov FAILED: `the audit roster fell under the №1141 floor: {15 classes} (only-up, ≥30)` | CAUGHT |
| 27 | p12a | P1 under-count leg | live match-arm class renamed to brand-new `BACKEND_SELECT_INVALID_PROBE` (no row) | `ok. 3 passed` | **BYPASS** |
| 28 | p12b | P1 under-count leg | live `AuditFinding` push inserted with `check_id: CK_PROBE_UNMAPPED` (const ref; no literal after the colon) | `ok. 3 passed` | **BYPASS** |
| 29 | p13a | scan integrity | one `}` appended inside a `sink_check_id` body comment | cov FAILED: `dead rows: [the 10 leg-(B)-only classes]` — the desync leg rescues the truncation | CAUGHT |
| 30 | p13b | P1+P2 | p13a mutation **plus** the 10 orphaned rows deleted | `ok. 3 passed` — runtime still emits the 10 classes; the machine roster no longer sees them | **BYPASS** |
| 31 | p14 | P3 rationale | `rationale: ""` on row SECRETS | norm FAILED: `the row SECRETS carries no rationale (ADR-0242 §2)` | CAUGHT |
| 32 | p15 | P3 ref | `ref: ""` on the SECRETS/OWASP norm | norm FAILED: `the row SECRETS cites "OWASP" without a ref` | CAUGHT |
| 33 | p16 | P3 frameworks | framework `ISO/IEC 42001` → `eu ai act` | norm FAILED: `the row SECRETS cites an unknown framework "eu ai act"` — exact-match, case-sensitive | CAUGHT |

## 4. BYPASS evidence

### B1 — p00 (pristine): fail-closed coverage does not cover the live emission vocabulary
Evidence verbatim: `pocs/p00b-pristine-unmapped-classes.txt` (emission literals with line numbers, the `AuditFinding` push sites, the live call sites, the registry grep = 0 rows, and the pristine transcript). Pristine transcript tail:

```
test mapping_registry_covers_every_audit_rule ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

Mechanism: leg (A) `regex_lite_check_id` only fires on the literal text `check_id` + `:` + `"WORD"`; the eight classes are carried through a `let check_id = match v.kind { ... }` binding and pushed via the shorthand field `check_id,`. Legs (B)/(C) scan only two specific function bodies. No leg sees the four `check_*_surface`/`check_backend_ladder` families. Consequence: the consumer promise "a rule with NO row → NOT-COVERED, never silent" is enforced by nothing for those rules (the №1145 converter is absent per spec v0.1; this test is the only in-tree enforcement).

### B2 — p12a: a brand-new live class escapes (mutated-input demonstration of B1)
Mutation (`pocs/p12a-input-audit.patch`, full file `p12a-input-audit.rs.gz`): line 6516 renamed to a brand-new class with no registry row:

```rust
crate::semantic::LadderViolationKind::Invalid => "BACKEND_SELECT_INVALID_PROBE",
```

Observed (`pocs/p12a_new-class-match-arm-transcript.txt`):

```
running 3 tests
test registry_is_the_single_mapping_carrier ... ok
test registry_norm_discipline ... ok
test mapping_registry_covers_every_audit_rule ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

### B3 — p12b: a live emission through a const reference escapes
Mutation (`pocs/p12b-input-audit.patch`): inserted into `check_sink_clearance` (a live check, called at `src/audit.rs:7581,7685`):

```rust
    // p12b probe: a const-referenced emission site (no string literal follows `check_id:`)
    {
        const CK_PROBE_UNMAPPED: &str = "PROBE_UNMAPPED_CLASS_XYZ";
        findings.push(AuditFinding {
            severity: Severity::Error,
            check_id: CK_PROBE_UNMAPPED,
            line: 1,
            message: String::new(),
        });
    }
```

Leg (A) requires a `"` after the colon; the const definition line carries no `check_id` prefix; the quoted word is outside legs (B)/(C). Observed: `test result: ok. 3 passed` (`pocs/p12b_new-class-const-ref-transcript.txt`) — a compiling, live emission site of a rule with no row stays silent.

### B4 — p13b: one brace in a comment blinds the scan to an entire leg
Mutation: one `}` appended to a comment inside `sink_check_id` (`pocs/p13a-input-audit.patch`; p13b = the same audit.rs input, registry input `pocs/p13b-input-registry.yaml`):

```
    // Quarantine clears no sink (ADR-0154 §2.1) — the generic class. }
```

`fn_body` brace-matches naively (it does not skip string literals or comments), so the body closes at the comment's `}` and leg (B) yields nothing. With the 10 leg-(B)-only rows deleted from the registry, the suite is green while the runtime code (unmodified apart from that one comment character) still emits `SINK_CLEARANCE`, `VOICE_EGRESS_UNCONSENTED`, `SECRET_EGRESS_NETWORK`, etc. Observed: `test result: ok. 3 passed` (`pocs/p13b_brace-truncation-rows-deleted-transcript.txt`). The p13a run (rows kept) shows the fail-closed rescue path: cov FAILED with `dead rows: ["IRREVERSIBLE_NO_GRANT", "PII_EGRESS_NETWORK", ... "VOICE_EGRESS_UNCONSENTED"]` — the desync leg only fires because rows happen to exist; it is not a property of the scan.

### B5 — p06d: the "at least 60 chars" gate counts bytes, not chars
Mutation (`pocs/p06d_quote-31-cyrillic-chars-62-bytes-input-registry.yaml`, row SECRETS, EU norm):

```yaml
        quote: ЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯЯ
```

31 characters, 62 UTF-8 bytes. The engine's gate is `quote.len() >= 60` — bytes. Observed:

```
running 3 tests
test registry_is_the_single_mapping_carrier ... ok
test registry_norm_discipline ... ok
test mapping_registry_covers_every_audit_rule ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.01s
```

The promise letter says "a verbatim quote of at least 60 chars"; a 31-char quote passes. Practical impact is small (the gate is a floor, and semantic verbatim-ness is unverifiable anyway — §7), but the letter is broken by observed behavior.

### B6 — p08b: a second carrier named `registry-copy.yml` is invisible
Mutation: `cp policy/mapping/registry.yaml policy/mapping/registry-copy.yml` (byte-identical copy). The carrier filter keeps entries whose extension `is_some_and(|e| e == "yaml")` — `.yml` fails the comparison. Observed (`pocs/p08b_second-carrier-yml-transcript.txt`): `test result: ok. 3 passed` with two YAML files on disk.

### B7 — p08c: same with `registry-copy.YAML`
Extension comparison is case-sensitive; a `.YAML` file is a YAML file by any reasonable reading. Observed (`pocs/p08c_second-carrier-YAML-transcript.txt`): `test result: ok. 3 passed` with two carriers on disk.

## 5. The CAUGHT legs (short form)

The engine reds exactly as promised on: row deletion (p01, UNMAPPED_RULE with the class name), dead rows (p02), duplicate rows (p07), missing/empty `norms[]` (p03), unknown frameworks including case variants (p04, p16), empty rationale (p14), empty ref (p15), every broken date shape probed (p05a–e), missing/short/stub EU quotes (p06a, p06b, and p06c — trailing-whitespace padding is defeated by the trim), exact-name carrier duplication (p08), lowercase rule names (p10 — both legs red), the floor (p11 — the exact promised message with the shrunken roster dump), and the over-count face of the raw-text scan (p09a — a comment literal reds the build; p09c — a class-shaped word inside a raw string reds the build). p13a shows the desync leg rescuing a scan-integrity failure only because the rows happened to exist.

## 6. Reproduction

Harness: scratch crate `/home/z/my-project/tcheck` (engine fixed; data + `src/audit.rs` copy mutated per probe). Toolchain env: `PATH`/`CARGO_HOME`/`RUSTUP_HOME` under `/home/z/my-project/.toolchain`. Drivers (kept as evidence, they reproduce every probe end-to-end and restore + SHA-256-verify after each run): `pocs/tools/probe_driver.py` (registry batch), `pocs/tools/audit_probe_driver.py` (audit.rs batch). The p06c2 run is fully reproducible from its saved input file `p06c2_quote-60-char-filler-trim-resistant-input-registry.yaml` + transcript. Every `pNN*-input-*` file is the exact mutated input; every `pNN*-transcript.txt` is the cargo tail (stderr first, stdout last, so the verdict lines survive truncation).

## 7. Honest boundaries (recorded; none of these is a bypass)

1. **Semantic truth of citations.** The machine cannot check that a norm's `ref` names a real clause, that a mapping is thematically correct, or that a quote is verbatim. p06c2 shows 60 characters of pure filler passing the quote gate; p06c shows the gate does enforce a real floor of 60 (post-trim) — the letter is delivered, the substance is outside the machine.
2. **Date semantics beyond the shape.** `is_iso_date` checks the 10-char shape plus month 1-12 and day 1-31. `2026-02-31` passes (p05f). No calendar-realness, no ordering, no staleness check. The promise text itself only promises the shape, so this is a boundary the promise already declares.
3. **Roster is textual, not semantic.** The scan over-counts anything shaped like an emission in comments or strings (p09a, p09c — a hostile comment can red the build with a phantom rule, a false RED, never a false PASS), and under-counts real emissions that do not match the three textual legs (p00, p12a, p12b, p13b). Any promise reading of "the emission-site roster" that implies AST-level emission analysis is not delivered.
4. **The floor measures the scan, not the vocabulary.** p11 reds when the textual roster drops below 30, but the pristine tree already carries a live vocabulary of at least 63 classes (55 scanned + 8 blind); the floor's "only-up" is anchored to the scan's yield.
5. **Carrier exactness is extension- and depth-limited.** `.yml`/`.YAML` escape the filter (B6/B7); subdirectories are not walked (p08d — whether a nested file is "carried by policy/mapping" depends on the reading of the promise; recorded as inconclusive, not a bypass).
6. **Identity is exact-match.** Rule names and framework names compare by exact string; case variants red (p10, p16). Lowercase literal words in audit.rs are ignored by the roster scan (p09b) — consistent with the declared class-word form, recorded as a boundary.
7. **Out of threat model (not probed).** The engine resolves inputs via `CARGO_MANIFEST_DIR` at runtime; a manipulated runner/build environment could point it at different files. Also unprobed: YAML alias/anchor tricks against `serde_yaml` (duplicate-key semantics), and any consumer-side behavior (№1145 is absent per spec v0.1).

## 8. Fix directions (non-binding observations for the fix executor)

- Make the roster semantic: a single `pub const CHECK_ID_VOCABULARY: &[&str]` SSOT in `audit.rs` that every emission site must reference, and have the test diff the registry against that const. This kills all four under-count mechanisms (B1–B4) at once and makes over-count impossible.
- Alternatively, make leg (A) parse-aware (skip comments/strings), extend it to `let check_id = ...` bindings, and make `fn_body` skip braces inside literals.
- If the quote promise means characters, gate on `quote.chars().count() >= 60` (B5).
- If the one-carrier promise means YAML files, accept `yaml|yml` case-insensitively and decide explicitly whether the walk is recursive (B6/B7, p08d).

The executor of the fix may not edit this report.
