#!/usr/bin/env node
// ── №1176 (issue #2497, волна W-I): the battery driver over the REAL ──
// wasm facade artifact + the REAL consumer module
// (refusal-wasm/consume.mjs — loadFacade/runPolicy, the ONE consumer
// implementation the Action №856 drives). The driver emits the CANONICAL
// report (docs/spec/refusal-policy.md v0.1 §The canonical serialization —
// the JCS form: sorted keys, compact; identical bytes to the native CLI
// `mlog sema policy --json` of №1175) — the cross-consumer byte-identity
// oracle of this battery.
//
// Usage:
//   node wasm_driver.mjs <refusal_wasm.wasm> <policy.json> [--no-expect]
//
// --no-expect is the DOCUMENTED MUTATION PROBE (the №1170 posture): it
// forces every row's ok to true — a consumer that silently ignores the
// expect contract produces a DIFFERENT report, and the battery's
// expected-match refuses it (the SILENT PASS is the runner's red).
//
// Exit codes: 0 = the run is green (every row ok); 1 = the loud refusal
// (a malformed document, a kernel error verdict, a kernel refuse, or the
// expect contract failed — the report rides stdout where the format
// produces one).
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';
import { loadFacade, runPolicy } from '../../refusal-wasm/consume.mjs';

const args = process.argv.slice(2);
const noExpect = args.includes('--no-expect');
const positional = args.filter((a) => !a.startsWith('--'));
const [wasmPath, policyPath] = positional;
if (!wasmPath || !policyPath) {
  console.error('usage: node wasm_driver.mjs <refusal_wasm.wasm> <policy.json> [--no-expect]');
  process.exit(2);
}

const policyBytes = fs.readFileSync(policyPath, 'utf8');
let policy;
try {
  policy = JSON.parse(policyBytes);
} catch (e) {
  console.error(`§The policy document (format v1): the policy document is not parseable JSON (${e.message})`);
  process.exit(1);
}

const evalRequest = await loadFacade(wasmPath);

let result;
try {
  result = await runPolicy(evalRequest, policy);
} catch (e) {
  console.error(`${e.message}`);
  process.exit(1);
}

// The kernel error verdict is the fail-closed loud refusal — a row that
// came back as `error` refuses the whole run (the №855 facade contract;
// unreachable for a VALIDATED v1 document — the battery pins it).
const errRow = result.rows.find((row) => row.r.verdict === 'error');
if (errRow) {
  console.error(`kernel error verdict: ${errRow.r.detail || 'unspecified'}`);
  process.exit(1);
}

// The canonical report — the JCS form (sorted keys via the insertion
// order, compact separators; no trailing newline). The row and top-level
// key orders below are ALPHABETICAL and match the serde_json BTreeMap
// output of the №1175 CLI byte-for-byte.
const rows = result.rows.map(({ name, req, r, ok }) => ({
  code: r.code ?? null,
  expect: req.expect ?? null,
  expect_code: req.expect_code ?? null,
  name,
  ok: noExpect ? true : ok === true,
  op: req.op,
  reasons: (req.reasons ?? []).slice(),
  verdict: r.verdict,
}));
const report = JSON.stringify({
  aggregate: { code: result.code ?? null, verdict: result.verdict },
  format: 'refusal-policy-v1',
  rows,
});

const anyFailed = rows.some((row) => row.ok !== true);
console.log(report);
if (anyFailed) {
  console.error('the expect contract failed on at least one row (ADR-0248 §2.3 — the loud refusal of the step)');
  process.exit(1);
}
process.exit(0);
