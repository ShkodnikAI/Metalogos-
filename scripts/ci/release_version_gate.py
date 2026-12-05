#!/usr/bin/env python3
"""Naryad №1049 (АУД-1, gh#2190 — the external audit F-1): the release
version gate.

The binary from main named itself two releases older (v0.40.1/v0.40.2 are
NOT ancestors of main; main's Cargo.toml said 0.40.0 while the tags stood
at v0.40.2 — 106 commits past the release). The cause: the bump commit
lives on the release branch (the patch-cut form №976) and the release
branch NEVER merges back to main (the В111 policy, gh#2184 п. 3.2) — the
transfer form №1029 carries the CHANGELOG prose, not the bump. The
badge-sync pair (README ↔ Cargo.toml) agreed with each other and both
lagged behind the tags.

The gate: main's `[workspace.package] version` must be >= the last `v*`
tag (semver compare). A FAIL exits 2 with the remediation — the
release-checklist step: the DIRECT bump commit in main right after the
tag/publication (the release branch never merges back, so the bump does
not ride it).

Usage:
    python3 scripts/ci/release_version_gate.py             # the real repo
    python3 scripts/ci/release_version_gate.py --selftest  # the throwaway
                                                           # repo inverted
                                                           # case: the gate
                                                           # MUST fail there
"""
import os
import re
import subprocess
import sys
import tempfile

SEMVER_RE = re.compile(r"^v?(\d+)\.(\d+)\.(\d+)(?:-rc\.(\d+))?$")


def semver(s: str) -> tuple:
    """Parsed semver: (maj, mi, pa, rc) — rc is None on a final release."""
    m = SEMVER_RE.match(s.strip())
    if not m:
        raise SystemExit(f"release-version-gate: not a semver: {s!r}")
    maj, mi, pa, rc = m.groups()
    return (int(maj), int(mi), int(pa), int(rc) if rc is not None else None)


def fmt(v: tuple) -> str:
    maj, mi, pa, rc = v
    return f"{maj}.{mi}.{pa}" + (f"-rc.{rc}" if rc is not None else "")


def sort_key(v: tuple) -> tuple:
    """Sort key: the release outranks its own rc candidates
    (v0.41.0 > v0.41.0-rc.2); rc numbers ascend."""
    maj, mi, pa, rc = v
    return (maj, mi, pa, 0 if rc is None else 1, rc or 0)


def git(args: list, cwd: str) -> str:
    return subprocess.run(
        ["git"] + args, cwd=cwd, capture_output=True, text=True, check=True
    ).stdout.strip()


def cargo_version(root: str) -> tuple:
    """The [workspace.package] version from Cargo.toml."""
    text = open(os.path.join(root, "Cargo.toml")).read()
    m = re.search(r"\[workspace\.package\](.*?)\[", text, re.S)
    block = m.group(1) if m else text
    vm = re.search(r'^\s*version\s*=\s*"([^"]+)"', block, re.M)
    if not vm:
        raise SystemExit("release-version-gate: no [workspace.package] version found")
    return semver(vm.group(1))


def last_tag(root: str):
    tags = [t for t in git(["tag", "--list", "v*"], root).splitlines() if t.strip()]
    if not tags:
        return None
    return max(tags, key=lambda t: sort_key(semver(t)))


def check(root: str):
    """(ok, message) — main's version must be >= the last v* tag."""
    main_v = cargo_version(root)
    tag = last_tag(root)
    if tag is None:
        return True, f"no v* tags — main version {fmt(main_v)} stands alone"
    tag_v = semver(tag)
    if sort_key(main_v) >= sort_key(tag_v):
        return True, f"ok: main {fmt(main_v)} >= last tag {tag}"
    return False, (
        f"FAIL: main version {fmt(main_v)} < last release tag {tag} "
        f"(the audit F-1 shape: the bump commit lives on the release branch, which never "
        f"merges back to main — В111 gh#2184 п. 3.2). Remediation: the DIRECT bump commit "
        f"in main right after the tag/publication (docs/release-checklist.md, the №1049 step) "
        f"— Cargo.toml [workspace.package] version + `python3 scripts/ci/badge_sync.py` + Cargo.lock."
    )


def selftest() -> int:
    """The №976 throwaway-repo form: the INVERTED case (main 0.40.0 under a
    v0.40.2 tag) must FAIL — the gate can go red, else the gate is dead."""
    with tempfile.TemporaryDirectory() as td:
        git(["init", "-q"], td)
        git(["config", "user.email", "gate@example.invalid"], td)
        git(["config", "user.name", "gate"], td)
        with open(os.path.join(td, "Cargo.toml"), "w") as f:
            f.write("[workspace.package]\nversion = \"0.40.0\"\n")
        git(["add", "Cargo.toml"], td)
        git(["commit", "-qm", "init"], td)
        git(["tag", "v0.40.2"], td)
        ok, msg = check(td)
        if ok:
            print("selftest: the inverted case PASSED — the gate is dead", flush=True)
            print(msg, flush=True)
            return 1
        print("selftest: the inverted case FAILED as expected (the gate can go red)", flush=True)
        print(msg, flush=True)
        return 0


def main() -> int:
    if "--selftest" in sys.argv[1:]:
        return selftest()
    root = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
    ).stdout.strip()
    ok, msg = check(root)
    print(f"release-version-gate: {msg}", flush=True)
    return 0 if ok else 2


if __name__ == "__main__":
    sys.exit(main())
