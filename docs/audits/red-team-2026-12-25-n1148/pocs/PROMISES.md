# The promise sheet (verbatim, as given to the red team)

- P1 (the HTTP label channel): every `respond` egress carries `X-Content-Provenance` — the digest binding of the boundary record (the SHA-256 digest family).
- P2 (the keyed binding): the respond egress carries `Content-Signature: hmac-sha256=<hex>` over the EXACT response bytes under the env key `METALOGOS_ATTEST_KEY` (a 64-hex-char 32-byte seed). A missing key is an honest dev state (the keyed header absent, announced loudly); a malformed key is a DEFECT — the refuse-capable path refuses loudly; the keyed binding never silently degrades.
- P3 (no forging): the label headers cannot be set from a route — the `set_header` builtin's allowlist does not carry them (CR/LF in header values is banned).
- P4 (the closed vocabulary): the provenance trailer block uses a CLOSED vocabulary (AI-Generated-By / AI-Model / AI-Provider / AI-Policy / AI-Grant / AI-Attestation); a field the caller does not carry is ABSENT — an unknown field is NOT invented; digest fields must be 64-hex (a malformed digest refuses loudly).
- P5 (the label is a digest fact, not identity): the trailer/header pins bytes, never signs identity.
- P6 (fail-closed egress): the respond egress gate refuses the response value when no live boundary record landed («provenance missing», the SINK_CLEARANCE class) — a silent pass is forbidden.

Note: the binary under test is the CANDIDATE BASE (v0.43.0) — it carries the PRE-EXISTING surfaces the PR composes over (the respond egress gate, the set_header allowlist, the header construction path, the hash/HMAC builtins). The NEW label-channel behavior itself lives in the PR and is observed through the PR's CI test run.
