#!/usr/bin/env python3
# audit.rs probe batch (p09a/b/c, p11, p12a/b, p13a/b) + p06c2 registry re-craft.
import difflib, gzip, hashlib, os, re, subprocess

TC = "/home/z/my-project/tcheck"
POCS = "/home/z/my-project/Metalogos-check/docs/audits/red-team-2026-12-23-n1141/pocs"
REG = os.path.join(TC, "policy/mapping/registry.yaml")
AUD = os.path.join(TC, "src/audit.rs")

PRISTINE_REG = open(os.path.join(POCS, "pristine-registry.yaml"), "rb").read()
PRISTINE_AUD = open(os.path.join(POCS, "pristine-audit.rs"), "rb").read()
HASH_REG = hashlib.sha256(PRISTINE_REG).hexdigest()
HASH_AUD = hashlib.sha256(PRISTINE_AUD).hexdigest()

ENV = dict(os.environ,
           PATH="/home/z/my-project/.toolchain/cargo/bin:" + os.environ["PATH"],
           CARGO_HOME="/home/z/my-project/.toolchain/cargo",
           RUSTUP_HOME="/home/z/my-project/.toolchain/rustup")

def sha(b): return hashlib.sha256(b).hexdigest()

def restore():
    open(REG, "wb").write(PRISTINE_REG); open(AUD, "wb").write(PRISTINE_AUD)
    assert sha(open(REG, "rb").read()) == HASH_REG
    assert sha(open(AUD, "rb").read()) == HASH_AUD

def run(probe, tail=32):
    out = subprocess.run(["cargo", "test"], cwd=TC, env=ENV,
                         capture_output=True, text=True, timeout=600)
    # stderr first (warnings), stdout last (verdicts) so the tail keeps the verdict lines
    txt = out.stderr + "\n──── stdout ────\n" + out.stdout
    lines = txt.rstrip().splitlines()
    with open(os.path.join(POCS, f"{probe}-transcript.txt"), "w") as f:
        f.write("\n".join(lines[-tail:]) + "\n")
    verdict = [l for l in lines if l.startswith("test result:")]
    failed = [l for l in lines if l.startswith("test ") and " ... FAILED" in l]
    msgs = [l for l in lines if "UNMAPPED_RULE" in l or "dead rows" in l or "floor" in l or "desync" in l or "cites" in l]
    restore()
    return verdict, failed, msgs

def save_patch(probe, mutated_bytes):
    """Save unified diff (readable) + full mutated file (gz if big)."""
    diff = difflib.unified_diff(
        PRISTINE_AUD.decode().splitlines(), mutated_bytes.decode().splitlines(),
        fromfile="pristine-audit.rs", tofile=f"{probe}-mutated-audit.rs", lineterm="")
    dtext = "\n".join(diff)
    if len(dtext) > 60000:
        dtext = dtext[:60000] + "\n... (truncated; full mutated file saved gzipped)\n"
    with open(os.path.join(POCS, f"{probe}-input-audit.patch"), "w") as f:
        f.write(dtext + "\n")
    opener = gzip.open if len(mutated_bytes) > 200000 else open
    suffix = ".gz" if len(mutated_bytes) > 200000 else ""
    with opener(os.path.join(POCS, f"{probe}-input-audit.rs{suffix}"), "wb") as f:
        f.write(mutated_bytes)

results = []
def record(probe, promise, mutation, verdict, failed, msgs):
    results.append((probe, promise, mutation, verdict, failed, msgs))

def install_aud(b):
    open(AUD, "wb").write(b)

pristine_txt = PRISTINE_AUD.decode()

# ---- scan replica helpers (to predict, then verify empirically) ----
def class_word(w):
    return len(w) >= 4 and w[0].isascii() and w[0].isupper() and all(
        c.isascii() and (c.isupper() or c.isdigit() or c == "_") for c in w[1:])
def fn_body(s, header):
    sig = s.find(header); o = s.find("{", sig); depth = 0
    for k in range(o, len(s)):
        if s[k] == "{": depth += 1
        elif s[k] == "}":
            depth -= 1
            if depth == 0: return s[o:k+1]
def quoted_upper(body):
    return {m.group(1) for m in re.finditer(r'"([^"]*)"', body) if class_word(m.group(1))}
def legA(s):
    out = set()
    for m in re.finditer(r"check_id", s):
        after = s[m.start()+8:].lstrip()
        if not after.startswith(":"): continue
        after = after[1:].lstrip()
        if not after.startswith('"'): continue
        c = after[1:after.find('"', 1)]
        if class_word(c): out.add(c)
    return out

# p09a: fake class in a trailing COMMENT (class-word form)
b = pristine_txt + "\n// check_id: \"FAKE_NEW_CLASS\"\n"
save_patch("p09a", b.encode()); install_aud(b.encode())
v, f, m = run("p09a_comment-fake-class"); record("p09a_comment-fake-class", "P1 fail-closed (over-count leg)", "trailing comment `// check_id: \"FAKE_NEW_CLASS\"`", v, f, m)

# p09b: fake class in lowercase (not a class word)
b = pristine_txt + "\n// check_id: \"fake_new_class\"\n"
save_patch("p09b", b.encode()); install_aud(b.encode())
v, f, m = run("p09b_comment-lowercase-class"); record("p09b_comment-lowercase-class", "P1 (form-sensitivity)", "trailing comment `// check_id: \"fake_new_class\"`", v, f, m)

# p09c: fake class inside a raw STRING literal in real code
b = pristine_txt + '\npub const _PROBE_STR: &str = r#"check_id: "FAKE_IN_STRING"#;\n'
save_patch("p09c", b.encode()); install_aud(b.encode())
v, f, m = run("p09c_string-content-fake-class"); record("p09c_string-content-fake-class", "P1 (raw-text scan)", "raw string const containing `check_id: \"FAKE_IN_STRING\"`", v, f, m)

# p11: convert every leg-A literal emission to a const reference (floor leg)
a_classes = legA(pristine_txt)
consts = "\n".join(f'const CK_{w}: &str = "{w}";' for w in sorted(a_classes))
header = f"// p11 probe: every leg-A `check_id: \"W\"` emission rewritten to `check_id: CK_W`\n{consts}\n"
b = header + pristine_txt
for w in sorted(a_classes):
    b = b.replace(f'check_id: "{w}"', f"check_id: CK_{w}")
assert legA(b) == set(), "leg A should be empty after conversion"
roster_b = legA(b) | quoted_upper(fn_body(b, "pub(crate) fn sink_check_id")) | quoted_upper(fn_body(b, "fn check_consent_events"))
print("p11 predicted roster:", len(roster_b))
save_patch("p11", b.encode()); install_aud(b.encode())
v, f, m = run("p11_floor-breach"); record("p11_floor-breach", "P5 floor >=30", "all 43 leg-A literal emissions -> const refs (roster 55 -> 15)", v, f, m)

# p12a: brand-new class emitted through the match-arm pattern (line 6516)
b = pristine_txt.replace('crate::semantic::LadderViolationKind::Invalid => "BACKEND_SELECT_INVALID",',
                         'crate::semantic::LadderViolationKind::Invalid => "BACKEND_SELECT_INVALID_PROBE",', 1)
assert 'BACKEND_SELECT_INVALID_PROBE' in b
save_patch("p12a", b.encode()); install_aud(b.encode())
v, f, m = run("p12a_new-class-match-arm"); record("p12a_new-class-match-arm", "P1 fail-closed (under-count leg)", "live match-arm class renamed to brand-new `BACKEND_SELECT_INVALID_PROBE` (no row)", v, f, m)

# p12b: brand-new emission via const reference (struct literal, no quote after colon)
insert_at = pristine_txt.index("    let violations = crate::semantic::sink_clearance_violations(declarations);")
probe_code = """    // p12b probe: a const-referenced emission site (no string literal follows `check_id:`)
    {
        const CK_PROBE_UNMAPPED: &str = "PROBE_UNMAPPED_CLASS_XYZ";
        findings.push(AuditFinding {
            severity: Severity::Error,
            check_id: CK_PROBE_UNMAPPED,
            line: 1,
            message: String::new(),
        });
    }
"""
b = pristine_txt[:insert_at] + probe_code + pristine_txt[insert_at:]
save_patch("p12b", b.encode()); install_aud(b.encode())
v, f, m = run("p12b_new-class-const-ref"); record("p12b_new-class-const-ref", "P1 fail-closed (under-count leg)", "live AuditFinding push with `check_id: CK_PROBE_UNMAPPED` const", v, f, m)

# p13a: stray '}' in a body comment -> fn_body truncates -> leg B dies
anchor = "    // Quarantine clears no sink (ADR-0154 §2.1) — the generic class.\n"
assert anchor in pristine_txt
b = pristine_txt.replace(anchor, "    // Quarantine clears no sink (ADR-0154 §2.1) — the generic class. }\n", 1)
save_patch("p13a", b.encode()); install_aud(b.encode())
v, f, m = run("p13a_brace-truncation"); record("p13a_brace-truncation", "P2 desync / scan integrity", "one `}` appended inside a sink_check_id body comment", v, f, m)

# p13b: p13a + delete the 10 leg-B-only rows -> silent
B_only = ['IRREVERSIBLE_NO_GRANT', 'PII_EGRESS_NETWORK', 'PII_EGRESS_OUTPUT', 'SECRET_EGRESS_NETWORK',
          'SECRET_EGRESS_VCS', 'SECRET_TO_EXEC', 'SINK_CLEARANCE', 'UNTRUSTED_EGRESS_NETWORK',
          'UNTRUSTED_EXEC_DECISION', 'VOICE_EGRESS_UNCONSENTED']
reg_txt = PRISTINE_REG.decode()
def row_span(t, rule):
    m = re.search(rf"(?ms)^  - rule: {re.escape(rule)}\n.*?(?=^  - rule: |\Z)", t)
    return m
for rule in B_only:
    mm = row_span(reg_txt, rule); assert mm, rule
    reg_txt = reg_txt[:mm.start()] + reg_txt[mm.end():]
open(REG, "wb").write(reg_txt.encode())
install_aud(b.encode())
with open(os.path.join(POCS, "p13b-input-registry.yaml"), "w") as f:
    f.write(reg_txt)
v, f, m = run("p13b_brace-truncation-rows-deleted")
record("p13b_brace-truncation-rows-deleted", "P1+P2 silent desync", "p13a audit.rs + the 10 leg-B-only rows deleted", v, f, m)
restore()

print("AUDIT BATCH DONE")
for r in results:
    print(r[0], "|", " ; ".join(r[3]), "| FAILED:", (r[4] if r[4] else "-"))
    for msg in r[5][:2]:
        print("    msg:", msg[:220])
