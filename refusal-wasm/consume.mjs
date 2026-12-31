#!/usr/bin/env node
// №856 (issue #1681, wave 74 — W-C): the CONSUMER of the Portable
// Refusal Algebra's WASM facade — the shared host-side module the
// smoke test (smoke.mjs) and the reusable `policy-check` Action
// (action.yml) both drive. One consumer implementation, two consumers
// — the same JSON/C-ABI contract (refusal-wasm/src/lib.rs).
//
// №1177 (issue #2498, волна W-I): the v1 pre-evaluation validation —
// `validatePolicyV1` (the ONE validation point, no duplicates; the
// docs/spec/refusal-policy.md v0.1 fail-closed table): a malformed
// document refuses LOUDLY BEFORE the evaluation, naming the violated
// norm's SPEC SECTION (the closed document/request objects, the closed
// op/expect vocabularies, the frozen 14-word reasons — №385/№392, no
// new codes, ADR-0204 §6). The native CLI twin
// (`mlog sema policy`, №1175) carries the same table — the battery
// conformance/refusal-policy v2 pins the cross-consumer agreement.
//
// CLI mode (the Action's eval step):
//   node refusal-wasm/consume.mjs <wasm> <policy.json> [--summary] [--outputs]
//
// The policy file: {"requests":[{"name"?, "op":"join"|"meet"|"verdict",
//   "reasons":["WORD",...], "expect"?: "deny"|"allow"|"error",
//   "expect_code"?: "WORD"}]} — format v1 of
// docs/spec/refusal-policy.md (validated BEFORE the evaluation).
// — a request with an `expect` field is CHECKED (a mismatch exits 1);
// a request without one is reported only. The aggregate verdict: deny
// if ANY request denies; the aggregate code = the join (the MOST
// severe cause, ADR-0204 §2) across the denying requests, computed BY
// THE ALGEBRA ITSELF (one aggregate join request through the facade —
// the runner never ranks words locally).
import fs from 'node:fs';
import { pathToFileURL } from 'node:url';

const enc = new TextEncoder();
const dec = new TextDecoder();

// The FROZEN 14-word vocabulary (№392) — mirrored VERBATIM from
// src/refusal_algebra.rs::DENY_REASONS (the same array order = the
// severity rank). A JS host cannot read the Rust constant directly;
// the mirror is pinned against the Rust SSOT by
// tests/spec_refusal_policy_check.rs (the js_vocabulary_matches_the_rust_ssot
// probe — a drift refuses). No new codes, ever (ADR-0204 §6).
export const DENY_REASONS = [
  'VOICE_EGRESS_UNCONSENTED',
  'IRREVERSIBLE_NO_GRANT',
  'UNTRUSTED_EXEC_DECISION',
  'SECRET_TO_EXEC',
  'SECRET_EGRESS_VCS',
  'SECRET_EGRESS_NETWORK',
  'PII_EGRESS_NETWORK',
  'PII_EGRESS_OUTPUT',
  'UNTRUSTED_EGRESS_NETWORK',
  'UNTRUSTED_FILE_PATH',
  'SINK_CLEARANCE',
  'HTML_INJECTION',
  'TAINT_PERSISTENCE',
  'SECRET_LEAK',
];

const OPS = ['join', 'meet', 'verdict'];
const EXPECTS = ['deny', 'allow', 'error'];
const REQUEST_KEYS = ['name', 'op', 'reasons', 'expect', 'expect_code'];

/** №1177: the v1 pre-evaluation validation (the fail-closed table of
 * docs/spec/refusal-policy.md v0.1 — the ONE validation point). Throws
 * an Error whose message names the violated norm's SPEC SECTION. */
export function validatePolicyV1(policy) {
  if (policy === null || typeof policy !== 'object' || Array.isArray(policy)) {
    throw new Error(
      '§The policy document (format v1): the policy document must be a JSON object',
    );
  }
  const topKeys = Object.keys(policy);
  if (topKeys.length !== 1 || topKeys[0] !== 'requests') {
    throw new Error(
      '§The policy document (format v1): the document carries no `requests` array or a top-level field beyond it',
    );
  }
  if (!Array.isArray(policy.requests)) {
    throw new Error(
      '§The policy document (format v1): `requests` is missing or is not an array',
    );
  }
  if (policy.requests.length === 0) {
    throw new Error(
      '§The policy document (format v1): the policy carries no requests (the №856 consumer refuses the empty document)',
    );
  }
  for (const req of policy.requests) {
    if (req === null || typeof req !== 'object' || Array.isArray(req)) {
      throw new Error('§The policy document (format v1): a request is not a JSON object');
    }
    for (const key of Object.keys(req)) {
      if (!REQUEST_KEYS.includes(key)) {
        throw new Error(
          `§The policy document (format v1): a request carries a key beyond the closed five (${key})`,
        );
      }
    }
    if (typeof req.op !== 'string') {
      throw new Error('§The policy document (format v1): a request is missing the `op` string');
    }
    if (!OPS.includes(req.op)) {
      throw new Error(
        `§The policy document (format v1): the op \`${req.op}\` is outside the closed join|meet|verdict set`,
      );
    }
    if (req.name !== undefined && typeof req.name !== 'string') {
      throw new Error('§The policy document (format v1): the `name` must be a string');
    }
    if (!Array.isArray(req.reasons)) {
      throw new Error(
        '§The policy document (format v1): a request is missing the `reasons` array',
      );
    }
    for (const word of req.reasons) {
      if (typeof word !== 'string') {
        throw new Error(
          '§The policy document (format v1) — the frozen vocabulary: a reasons entry is not a string',
        );
      }
      if (!DENY_REASONS.includes(word)) {
        throw new Error(
          `§The policy document (format v1) — the frozen vocabulary: \`${word}\` is outside the frozen 14-word vocabulary (№392 — no new codes, ADR-0204 §6)`,
        );
      }
    }
    if (req.expect !== undefined) {
      if (typeof req.expect !== 'string') {
        throw new Error('§The policy document (format v1): the `expect` must be a string');
      }
      if (!EXPECTS.includes(req.expect)) {
        throw new Error(
          `§The policy document (format v1): the expect \`${req.expect}\` is outside the closed deny|allow|error set`,
        );
      }
    }
    if (req.expect_code !== undefined) {
      if (typeof req.expect_code !== 'string') {
        throw new Error('§The policy document (format v1): the `expect_code` must be a string');
      }
      if (!DENY_REASONS.includes(req.expect_code)) {
        throw new Error(
          `§The policy document (format v1) — the frozen vocabulary: the expect_code \`${req.expect_code}\` is outside the frozen 14-word vocabulary`,
        );
      }
    }
  }
}

/** Load a facade module and return an async request evaluator. */
export async function loadFacade(wasmPath) {
  const bytes = fs.readFileSync(wasmPath);
  const { instance } = await WebAssembly.instantiate(bytes, {});
  const e = instance.exports;
  return async function evalRequest(req) {
    const raw = enc.encode(JSON.stringify(req));
    if (raw.length > e.rw_pool_len()) throw new Error('request exceeds the input pool');
    const addr = e.rw_alloc(raw.length);
    if (addr === 0xffffffff) throw new Error('rw_alloc refused the request');
    new Uint8Array(e.memory.buffer).set(raw, addr);
    const packed = e.rw_eval(addr, raw.length);
    const ptr = Number(packed >> 32n);
    const len = Number(packed & 0xffffffffn);
    const out = dec.decode(new Uint8Array(e.memory.buffer, ptr, len));
    e.rw_reset();
    return JSON.parse(out);
  };
}

/** Run the policy: validate the v1 form BEFORE the evaluation (the
 * №1177 fail-closed table — a malformed input refuses LOUDLY, naming
 * the violated norm's spec section), evaluate every request, check the
 * expects, compute the aggregate verdict/code. Returns
 * { rows, verdict, code, fails }. */
export async function runPolicy(evalRequest, policy) {
  validatePolicyV1(policy);
  const requests = policy.requests;
  const rows = [];
  const denyCodes = [];
  for (const req of requests) {
    const r = await evalRequest({ op: req.op, reasons: req.reasons || [] });
    let ok = true;
    if (req.expect && r.verdict !== req.expect) ok = false;
    if (req.expect_code && r.code !== req.expect_code) ok = false;
    if (r.verdict === 'deny') denyCodes.push(r.code);
    rows.push({ name: req.name || `${req.op}(${(req.reasons || []).join(',')})`, req, r, ok });
  }
  let verdict = 'allow';
  let code = null;
  if (denyCodes.length > 0) {
    // The aggregate code is the ALGEBRA's join over the deny causes —
    // never a local ranking in the runner.
    const agg = await evalRequest({ op: 'join', reasons: denyCodes });
    if (agg.verdict !== 'deny') throw new Error('the aggregate join refused to deny');
    verdict = 'deny';
    code = agg.code;
  }
  const fails = rows.filter((row) => !row.ok);
  return { rows, verdict, code, fails };
}

function summaryText(rows, verdict, code) {
  const lines = [
    '### policy-check — the Portable Refusal Algebra (ADR-0204)',
    '',
    `**Aggregate verdict: \`${verdict}\`` + (code ? ` (code \`${code}\`)` : '') + '**',
    '',
    '| request | verdict | code | expect | result |',
    '|---|---|---|---|---|',
  ];
  for (const { name, req, r, ok } of rows) {
    const expect = [req.expect, req.expect_code].filter(Boolean).join(' / ') || '—';
    lines.push(
      `| ${name} | ${r.verdict} | ${r.code || '—'} | ${expect} | ${ok ? '✅' : '❌'} |`,
    );
  }
  lines.push('');
  return lines.join('\n');
}

async function main() {
  const args = process.argv.slice(2);
  const [wasmPath, policyPath] = args.filter((a) => !a.startsWith('--'));
  if (!wasmPath || !policyPath) {
    console.error('usage: node consume.mjs <wasm> <policy.json> [--summary] [--outputs]');
    process.exit(2);
  }
  let policy;
  try {
    policy = JSON.parse(fs.readFileSync(policyPath, 'utf8'));
  } catch (e) {
    console.error(
      `§The policy document (format v1): the policy document is not parseable JSON (${e.message})`,
    );
    process.exit(1);
  }
  const evalRequest = await loadFacade(wasmPath);
  const { rows, verdict, code, fails } = await runPolicy(evalRequest, policy);
  for (const { name, r, ok } of rows) {
    const mark = ok ? 'ok' : 'MISMATCH';
    console.log(`policy ${mark}: ${name} -> ${r.verdict}${r.code ? ` (${r.code})` : ''}`);
  }
  console.log(`policy aggregate: ${verdict}${code ? ` (${code})` : ''}`);
  if (args.includes('--summary') && process.env.GITHUB_STEP_SUMMARY) {
    fs.appendFileSync(process.env.GITHUB_STEP_SUMMARY, summaryText(rows, verdict, code));
  }
  if (args.includes('--outputs') && process.env.GITHUB_OUTPUT) {
    fs.appendFileSync(process.env.GITHUB_OUTPUT, `verdict=${verdict}\ncode=${code || ''}\n`);
  }
  process.exit(fails.length ? 1 : 0);
}

const isMain = process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href;
if (isMain) await main();
