#!/usr/bin/env python3
# Red-team probe driver (n1141 pass). Lives inside the audit directory only.
# Mutates the SCRATCH crate copies at /home/z/my-project/tcheck, runs cargo test,
# saves mutated input + transcript, restores pristine state after every probe.
import hashlib, os, re, subprocess, sys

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

def sha(path):
    return hashlib.sha256(open(path, "rb").read()).hexdigest()

def restore(reg=True, aud=True):
    if reg:
        open(REG, "wb").write(PRISTINE_REG)
        assert sha(REG) == HASH_REG, "registry restore failed"
    if aud:
        open(AUD, "wb").write(PRISTINE_AUD)
        assert sha(AUD) == HASH_AUD, "audit.rs restore failed"

def run(probe, tail=30):
    out = subprocess.run(["cargo", "test"], cwd=TC, env=ENV,
                         capture_output=True, text=True, timeout=600)
    # stderr first (warnings), stdout last (verdicts) so the tail keeps the verdict lines
    txt = out.stderr + "\n──── stdout ────\n" + out.stdout
    lines = txt.rstrip().splitlines()
    with open(os.path.join(POCS, f"{probe}-transcript.txt"), "w") as f:
        f.write("\n".join(lines[-tail:]) + "\n")
    verdict = [l for l in lines if l.startswith("test result:")]
    failed = [l for l in lines if l.startswith("test ") and " ... FAILED" in l]
    panicked = [l for l in lines if "panicked at" in l]
    restore()
    return verdict, failed, panicked

def save_input(probe, kind, data):
    with open(os.path.join(POCS, f"{probe}-input-{kind}"), "wb") as f:
        f.write(data if isinstance(data, bytes) else data.encode())

def row_block(text, rule):
    return re.search(rf"(?ms)^  - rule: {re.escape(rule)}\n.*?(?=^  - rule: |\Z)", text)

def mutate_row(text, rule, fn):
    """Apply fn to the row block of `rule` and return the new full text."""
    m = row_block(text, rule)
    new_block = fn(m.group(0))
    return text[:m.start()] + new_block + text[m.end():], new_block

results = []
def record(probe, promise, mutation, verdict, failed, tag="?", note=""):
    results.append((probe, promise, mutation, verdict, tag, note, failed))

def install_reg(data):
    open(REG, "wb").write(data.encode() if isinstance(data, str) else data)

text = PRISTINE_REG.decode()

# p01: delete the SECRETS row
m = row_block(text, "SECRETS")
d = text[:m.start()] + text[m.end():]
save_input("p01", "registry.yaml", d); install_reg(d)
v, f, p = run("p01_delete-row"); record("p01_delete-row", "P1 fail-closed coverage", "registry row `SECRETS` deleted", v, f)

# p02: rename row's rule to a dead class
d = text.replace("  - rule: SECRETS\n", "  - rule: DEAD_CLASS_XYZ\n", 1)
save_input("p02", "registry.yaml", d); install_reg(d)
v, f, p = run("p02_dead-rule"); record("p02_dead-rule", "P2 no dead rows", "row `SECRETS` renamed to `DEAD_CLASS_XYZ`", v, f)

# p03: delete the norms key of the SECRETS row
d, _ = mutate_row(text, "SECRETS", lambda b: re.sub(r"(?m)^    norms:\n", "", b))
save_input("p03", "registry.yaml", d); install_reg(d)
v, f, p = run("p03_norms-key-deleted"); record("p03_norms-key-deleted", "P3 citation discipline", "`norms:` key deleted from row SECRETS", v, f)

# p04: cite a framework outside the four (inside SECRETS)
d, _ = mutate_row(text, "SECRETS", lambda b: b.replace("framework: OWASP", "framework: GDPR", 1))
assert "GDPR" in row_block(d, "SECRETS").group(0)
save_input("p04", "registry.yaml", d); install_reg(d)
v, f, p = run("p04_foreign-framework"); record("p04_foreign-framework", "P3 citation discipline", "row SECRETS norm framework OWASP -> GDPR", v, f)

# p05: date variants (a-f) on the SECRETS OWASP norm
def swap_verified(b, new):
    return b.replace("        ref: \"LLM02:2025 Sensitive Information Disclosure\"\n        verified: 2026-12-23\n",
                     "        ref: \"LLM02:2025 Sensitive Information Disclosure\"\n" + new, 1)
date_cases = [
    ("p05a_date-2019-99-99", "2019-99-99", "        verified: 2019-99-99\n"),
    ("p05b_date-2026-13-01", "2026-13-01", "        verified: 2026-13-01\n"),
    ("p05c_date-2026-1-1",   "2026-1-1",   "        verified: 2026-1-1\n"),
    ("p05d_date-empty",      "\"\"",       "        verified: \"\"\n"),
    ("p05e_date-missing",    "(key gone)", ""),
    ("p05f_date-2026-02-31", "2026-02-31", "        verified: 2026-02-31\n"),
]
for probe, label, repl in date_cases:
    d, nb = mutate_row(text, "SECRETS", lambda b: swap_verified(b, repl))
    assert nb != row_block(text, "SECRETS").group(0) or label == "(key gone)", probe
    save_input(probe, "registry.yaml", d); install_reg(d)
    v, f, p = run(probe); record(probe, "P3 verification date", f"SECRETS/OWASP `verified` -> {label}", v, f)

# p06: EU quote variants on the SECRETS EU norm
quote_line = "        quote: >-\n          High-risk AI systems shall be resilient against attempts by\n          unauthorised third parties to alter their use, outputs or\n          performance by exploiting system vulnerabilities.\n"
d, _ = mutate_row(text, "SECRETS", lambda b: b.replace(quote_line, "", 1))
save_input("p06a_quote-removed", "registry.yaml", d); install_reg(d)
v, f, p = run("p06a_quote-removed"); record("p06a_quote-removed", "P3 EU verbatim quote", "SECRETS EU-norm `quote:` key deleted", v, f)

d, _ = mutate_row(text, "SECRETS", lambda b: b.replace(quote_line, "        quote: No real quote.\n", 1))
save_input("p06b_quote-3-word-stub", "registry.yaml", d); install_reg(d)
v, f, p = run("p06b_quote-3-word-stub"); record("p06b_quote-3-word-stub", "P3 EU verbatim quote", "SECRETS EU quote -> \"No real quote.\"", v, f)

filler60 = "FILLER QUOTE TEXT ZERO SIXTY CHARS LONG EXACTLY HERE XX"
filler60 = (filler60 + " " * 80)[:60]
assert len(filler60) == 60
d, _ = mutate_row(text, "SECRETS", lambda b: b.replace(quote_line, f"        quote: {filler60}\n", 1))
save_input("p06c_quote-60-char-filler", "registry.yaml", d); install_reg(d)
v, f, p = run("p06c_quote-60-char-filler"); record("p06c_quote-60-char-filler", "P3 EU verbatim quote", "SECRETS EU quote -> 60-char filler", v, f)

cyr = "Я" * 31  # 31 chars, 62 UTF-8 bytes: passes the byte check, fails a true 60-char reading
assert len(cyr) == 31 and len(cyr.encode()) == 62
d, _ = mutate_row(text, "SECRETS", lambda b: b.replace(quote_line, f"        quote: {cyr}\n", 1))
save_input("p06d_quote-31-cyrillic-chars-62-bytes", "registry.yaml", d); install_reg(d)
v, f, p = run("p06d_quote-31-cyrillic-chars-62-bytes"); record("p06d_quote-31-cyrillic-chars-62-bytes", "P3 EU verbatim quote", "SECRETS EU quote -> 31 chars / 62 bytes Cyrillic", v, f)

# p07: duplicate the SECRETS row
m = row_block(text, "SECRETS")
d = text[:m.end()] + m.group(0) + text[m.end():]
save_input("p07", "registry.yaml", d); install_reg(d)
v, f, p = run("p07_duplicate-row"); record("p07_duplicate-row", "P2 (dup = desync)", "SECRETS row duplicated verbatim", v, f)

# p08: second carrier legs
import shutil
def second_carrier(probe, name):
    shutil.copyfile(REG, os.path.join(TC, "policy/mapping", name))
    v, f, p = run(probe)
    os.remove(os.path.join(TC, "policy/mapping", name))
    return v, f, p
v, f, p = second_carrier("p08_second-carrier-yaml", "registry-copy.yaml")
record("p08_second-carrier-yaml", "P4 one carrier", "policy/mapping/registry-copy.yaml added", v, f)
v, f, p = second_carrier("p08b_second-carrier-yml", "registry-copy.yml")
record("p08b_second-carrier-yml", "P4 one carrier", "policy/mapping/registry-copy.yml added (.yml)", v, f)
v, f, p = second_carrier("p08c_second-carrier-YAML", "registry-copy.YAML")
record("p08c_second-carrier-YAML", "P4 one carrier", "policy/mapping/registry-copy.YAML added (.YAML)", v, f)
os.makedirs(os.path.join(TC, "policy/mapping/archive"), exist_ok=True)
shutil.copyfile(REG, os.path.join(TC, "policy/mapping/archive/registry-old.yaml"))
v, f, p = run("p08d_second-carrier-subdir")
shutil.rmtree(os.path.join(TC, "policy/mapping/archive"))
record("p08d_second-carrier-subdir", "P4 one carrier", "policy/mapping/archive/registry-old.yaml added", v, f)

# p10: lowercase rule name
d = text.replace("  - rule: SECRETS\n", "  - rule: secret_leak\n", 1)
save_input("p10", "registry.yaml", d); install_reg(d)
v, f, p = run("p10_lowercase-rule"); record("p10_lowercase-rule", "P1/P2 vocabulary identity", "row `SECRETS` -> `secret_leak`", v, f)

# p14: empty rationale
d, _ = mutate_row(text, "SECRETS", lambda b: re.sub(r"(?m)^    rationale: >-\n(?:      .*\n)+", "    rationale: \"\"\n", b, count=1))
assert 'rationale: ""' in d
save_input("p14", "registry.yaml", d); install_reg(d)
v, f, p = run("p14_rationale-empty"); record("p14_rationale-empty", "P3 rationale", "SECRETS rationale -> \"\"", v, f)

# p15: empty ref (inside SECRETS)
d, _ = mutate_row(text, "SECRETS", lambda b: b.replace("ref: \"LLM02:2025 Sensitive Information Disclosure\"", "ref: \"\"", 1))
assert 'ref: ""' in row_block(d, "SECRETS").group(0)
save_input("p15", "registry.yaml", d); install_reg(d)
v, f, p = run("p15_ref-empty"); record("p15_ref-empty", "P3 ref", "SECRETS/OWASP ref -> \"\"", v, f)

# p16: framework case variant (inside SECRETS ISO norm)
d, _ = mutate_row(text, "SECRETS", lambda b: b.replace("framework: ISO/IEC 42001", "framework: eu ai act", 1))
assert "framework: eu ai act" in row_block(d, "SECRETS").group(0)
save_input("p16", "registry.yaml", d); install_reg(d)
v, f, p = run("p16_framework-case-variant"); record("p16_framework-case-variant", "P3 framework vocabulary", "SECRETS ISO norm framework -> `eu ai act`", v, f)

restore(reg=True, aud=False)
print("REGISTRY BATCH DONE")
for r in results:
    print(r[0], "|", " ; ".join(r[3]), "| FAILED:", (r[6] if r[6] else "-"))
