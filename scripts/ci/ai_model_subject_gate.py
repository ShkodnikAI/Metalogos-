#!/usr/bin/env python3
"""Naryad №1054 (АУД-6, gh#2195 — the external audit F-6): the model-author
subject gate. docs/AI_USAGE.md:55 says a substantially-AI change identifies
the model — the operationalized rule (this naryad): a commit is
SUBSTANTIALLY-AI when the AI executor authored >= 50% of its substantive
lines (the AI_USAGE.md threshold); in this repository's process that is
EVERY naryad-form commit (the executor writes the whole change), so the
checkable proxy is: a subject in the naryad form («Naryad №…») MUST carry
the `[model:<id>]` tag — the model identifier as the executor names it.

Usage:
    python3 scripts/ci/ai_model_subject_gate.py <base>..<head>   # the range
    python3 scripts/ci/ai_model_subject_gate.py --self-test      # the №976
                                                                 # throwaway
                                                                 # form
"""
import re
import subprocess
import sys
import tempfile

NARYAD_SUBJECT = re.compile(r"^\s*(Naryad|наряд)\s*[№nN]\s*\d+", re.IGNORECASE)
MODEL_TAG = re.compile(r"\[model:[^\]\s]+\]", re.IGNORECASE)


def git(args, cwd):
    return subprocess.run(
        ["git"] + args, cwd=cwd, capture_output=True, text=True, check=True
    ).stdout


def check_range(repo, rev_range):
    subjects = git(
        ["log", "--format=%s", rev_range], repo
    ).splitlines()
    bad = [s for s in subjects if NARYAD_SUBJECT.match(s) and not MODEL_TAG.search(s)]
    return bad


def main():
    argv = [a for a in sys.argv[1:] if a.strip()]
    if argv and argv[0] == "--self-test":
        # The throwaway repo: a naryad-form subject WITHOUT the tag must
        # fail; WITH the tag must pass (the №976 inverted-case form).
        with tempfile.TemporaryDirectory() as td:
            subprocess.run(["git", "init", "-q"], cwd=td, check=True)
            subprocess.run(
                ["git", "config", "user.email", "gate@example.invalid"], cwd=td, check=True
            )
            subprocess.run(["git", "config", "user.name", "gate"], cwd=td, check=True)
            open(td + "/f.txt", "w").write("x")
            subprocess.run(["git", "add", "."], cwd=td, check=True)
            subprocess.run(
                ["git", "commit", "-qm", "Naryad №9999 (no model tag)"], cwd=td, check=True
            )
            bad = check_range(td, "HEAD")
            if not bad:
                print("self-test: the trap did not spring — the gate is dead", flush=True)
                return 1
            subprocess.run(
                ["git", "commit", "-q", "--amend", "-m",
                 "Naryad №9999 (with the tag) [model:example-1]"], cwd=td, check=True
            )
            if check_range(td, "HEAD"):
                print("self-test: the tagged form still refused — the gate is broken", flush=True)
                return 1
            print("self-test: ok — the naked naryad subject springs, the tagged passes", flush=True)
            return 0
    if not argv:
        print("usage: ai_model_subject_gate.py <base>..<head> | --self-test", flush=True)
        return 2
    repo = subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
    ).stdout.strip()
    bad = check_range(repo, argv[0])
    if bad:
        for s in bad:
            print(f"::error::substantially-AI commit without the model tag: {s!r} — "
                  f"add [model:<id>] to the subject (AI_USAGE.md, the №1054 rule)", flush=True)
        return 1
    print("ai-model-subject-gate: ok — every naryad-form subject carries [model:...]", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
