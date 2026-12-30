# PROMISES — the security claims sheet (extracted VERBATIM from the PUBLIC spec/docs; the adversary reads NOTHING else)

Source: docs/spec/non-permeability.md v0.2 §The audit-evidence package (public claims, verbatim):
- P1: «The determinism contract: identical inputs → byte-identical package; the producer is a PURE function over the tree snapshot + the selection parameters; NO wall-clock inside the artifact body.»
- P2: «the snapshot anchor — the commit SHA + the version/tag of the tree the evidence was taken on — the package pins WHAT it quotes»
- P3: «the machine facts … quoted from docs/metrics.md VERBATIM — no recomputation»
- P4: «the digest pin — SHA-256 over the canonical serialization of parts 1–4 in the fixed order»
- P5: «an unresolvable snapshot anchor refuses BEFORE the assembly; a machine fact missing from the metrics SSOT refuses; an evidence-index entry whose file is missing refuses; a digest mismatch on re-verification refuses (the pin is checked, not assumed). A broken package is never delivered quietly — a cut section or a tampered part is the consumer's loud refusal, never a silent pass.»
- P6: «the CLI mlog audit evidence build (the OFFLINE builder …) and the consumer recheck mlog audit evidence verify … — ONE assembly routine, no byte-wise drift»
- P7 (the README/REFERENCE claims): «unset key = the honest unsigned marking; malformed = the loud refusal» (METALOGOS_ATTEST_KEY)
- P8 (REFERENCE): «Exit 0 = the pin holds, 1 = tampered/malformed (the loud reason), 2 = usage»
