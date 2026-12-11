#!/usr/bin/env python3
"""Dependabot patch-wave splice (В111 п.3.2, precedent gh#2185).

Takes the Cargo.lock of five dependabot branches (one patch bump each),
computes each branch's block-level diff vs the current main Cargo.lock,
unions the diffs with a conflict check, and applies the union to the
main lock in place. No cargo locally: the final consistency net is
(1) every name in any [dependencies] list must resolve to a package
block, (2) `git diff` must show only Cargo.lock, (3) CI cargo build.
"""
import re
import subprocess
import sys

BRANCHES = [
    "origin/dependabot/cargo/axum-0.8.9",
    "origin/dependabot/cargo/hyper-1.13.1",
    "origin/dependabot/cargo/postgres-0.19.15",
    "origin/dependabot/cargo/postgres-types-0.2.15",
    "origin/dependabot/cargo/pdf-inspector-1.27.2",
]
LOCK = "Cargo.lock"
HDR = "[[package]]"


def parse_lock(text):
    """-> (preamble, blocks) where blocks is a list of strings."""
    idx = text.index(HDR)
    preamble = text[:idx]
    body = text[idx:]
    parts = body.split(HDR)
    blocks = [(HDR + p).strip("\n") + "\n" for p in parts if p.strip()]
    return preamble, blocks


def name_version(block):
    name = re.search(r'^name = "([^"]+)"', block, re.M).group(1)
    ver = re.search(r'^version = "([^"]+)"', block, re.M).group(1)
    return name, ver


def dep_names(block):
    deps = []
    m = re.search(r"^dependencies = \[(.*?)\]$", block, re.S | re.M)
    if m:
        deps = re.findall(r'"([^"]+)"', m.group(1))
    return deps


def block_map(blocks):
    out = {}
    for b in blocks:
        out.setdefault(name_version(b), []).append(b)
    return out


def branch_lock(ref):
    txt = subprocess.run(
        ["git", "show", f"{ref}:{LOCK}"], capture_output=True, text=True, check=True
    ).stdout
    return txt


def diff_blocks(branch_blocks, main_map):
    """Blocks present in branch but not identical in main (add-or-replace set)."""
    to_apply = {}
    for key, lst in block_map(branch_blocks).items():
        main_lst = main_map.get(key, [])
        if len(lst) != len(main_lst) or any(a != b for a, b in zip(lst, main_lst)):
            to_apply[key] = lst
    return to_apply


def main():
    main_text = open(LOCK).read()
    preamble, main_blocks = parse_lock(main_text)
    main_map = block_map(main_blocks)

    union = {}   # key -> list of blocks (final desired content)
    remove = set()  # keys absent from some branch that exist in main
    per_branch = []

    for ref in BRANCHES:
        _, b_blocks = parse_lock(branch_lock(ref))
        b_map = block_map(b_blocks)
        apply = diff_blocks(b_blocks, main_map)
        gone = [k for k in main_map if k not in b_map]
        # sanity: a patch bump should rarely remove blocks; record anyway
        per_branch.append((ref, sorted(k[0] + "@" + k[1] for k in apply), gone))
        for k, lst in apply.items():
            if k in union and union[k] != lst:
                sys.exit(f"CONFLICT between branches on {k}")
            union[k] = lst
        for k in gone:
            remove.add(k)
    # a removed key must not also be in the union (branch removes what another bumps)
    clash = remove & set(union)
    if clash:
        sys.exit(f"REMOVE/APPLY clash on {clash}")

    for ref, applied, gone in per_branch:
        print(f"{ref}: apply={applied} remove={gone}")

    # build the new lock: keep cargo's canonical block order.
    # cargo replaces a bumped block IN PLACE (the position of the old
    # version); appending at the end produces a valid but non-canonical
    # lock that cargo rewrites on the next build (the dirty-tree gate red).
    # map: removed old-version key -> the union block that replaces it (same name)
    replace_at = {}
    for gone_k in remove:
        for up_k in union:
            if up_k[0] == gone_k[0] and up_k != gone_k:
                replace_at[gone_k] = up_k
                break
    # a union key that is itself present in main replaces in place (content change)
    placed = set()
    new_blocks = []
    for b in main_blocks:
        k = name_version(b)
        if k in remove:
            # in-place upgrade: if a bumped block replaces this one, insert it here
            up = replace_at.get(k)
            if up is not None:
                for nb in union[up]:
                    new_blocks.append(nb)
                placed.add(up)
            continue
        if k in union:
            for nb in union[k]:
                new_blocks.append(nb)
            placed.add(k)
        else:
            new_blocks.append(b)
    # append genuinely-new packages only (no old-version slot to inherit)
    for k, lst in union.items():
        if k not in placed:
            for nb in lst:
                new_blocks.append(nb)

    # blocks are separated by a blank line in cargo's own lock format
    out = preamble + "\n\n".join(b.strip("\n") for b in new_blocks) + "\n"
    open(LOCK, "w").write(out)

    # consistency net 1: every dependency name resolves to a package name
    _, blocks = parse_lock(open(LOCK).read())
    names = {name_version(b)[0] for b in blocks}
    missing = []
    for b in blocks:
        for d in dep_names(b):
            base = re.split(r"[ <>=~^]", d)[0]
            if base not in names:
                missing.append(f"{name_version(b)} -> {d}")
    if missing:
        sys.exit("UNRESOLVED deps:\n" + "\n".join(missing))
    print(f"OK: {len(blocks)} blocks, all dependency names resolve")


if __name__ == "__main__":
    main()
