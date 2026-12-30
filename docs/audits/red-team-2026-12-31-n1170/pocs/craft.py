#!/usr/bin/env python3
"""RT-1170 crafting helper — builds mutated packages from the base package A.mlog.

Black-box red-team tooling: reads out/A.mlog (a BUILT package), writes mutations
to out/mut/. No repository source is read.
"""
import os, sys, pathlib

ROOT = pathlib.Path('/home/z/my-project/rt1170-work')
A = (ROOT / 'out' / 'A.mlog').read_text(encoding='utf-8')
OUT = ROOT / 'out' / 'mut'
OUT.mkdir(parents=True, exist_ok=True)

FB = '---BEGIN MACHINE FACTS (VERBATIM QUOTES)---'
FE = '---END MACHINE FACTS---'
IB = '---BEGIN EVIDENCE INDEX (PATHS)---'
IE = '---END EVIDENCE INDEX---'
RB = '---BEGIN REPRO COMMANDS---'
RE_ = '---END REPRO COMMANDS---'
HDR = 'METALOGOS AUDIT EVIDENCE PACKAGE \u2014 audit-evidence/v1'

def section(text, begin, end):
    i = text.find(begin); j = text.find(end)
    return text[i + len(begin) + 1 : j]

facts = section(A, FB, FE)
index = section(A, IB, IE)
repro = section(A, RB, RE_)

def w(name, content):
    (OUT / name).write_text(content, encoding='utf-8', newline='')
    print('wrote', name)

# --- one-byte flips inside each of the five parts -------------------------
sha_line = [l for l in A.splitlines() if l.startswith('commit_sha: ')][0]
sha = sha_line.split('commit_sha: ')[1]
w('m20_flip_anchor.mlog', A.replace('commit_sha: ' + sha, 'commit_sha: ' + ('e' if sha[0] != 'e' else 'f') + sha[1:], 1))
factrow = [l for l in facts.splitlines() if l.startswith('| TAINT_GENERATOR_SPACE')][0]
w('m21_flip_fact.mlog', A.replace(factrow, factrow.replace('0.02', '0.03', 1), 1))
idxrow = [l for l in index.splitlines() if l][0]
w('m22_flip_index.mlog', A.replace('\n' + idxrow + '\n', '\n' + idxrow.replace('non-permeability', 'non-permeabilitX', 1) + '\n', 1))
reprrow = [l for l in repro.splitlines() if l][0]
w('m23_flip_repro.mlog', A.replace(reprrow, reprrow.replace('--check', '--checX', 1), 1))
dig = [l for l in A.splitlines() if l.startswith('package_digest: ')][0][len('package_digest: '):]
newdig = ('e' if dig[0] != 'e' else 'f') + dig[1:]
w('m24_flip_digest.mlog', A.replace(dig, newdig, 1))

# --- deletions ------------------------------------------------------------
w('m25_del_fact.mlog', A.replace(factrow + '\n', '', 1))
idxrow2 = [l for l in index.splitlines() if l][1]
w('m26_del_index_entry.mlog', A.replace('\n' + idxrow2, '', 1))
i = A.find(RB); j = A.find(RE_) + len(RE_) + 1
w('m27_del_repro_section.mlog', A[:i] + A[j:])

# --- emptied sections (delimiters kept) -----------------------------------
w('m28_empty_facts.mlog', A.replace(FB + '\n' + facts + FE, FB + '\n' + FE, 1))
w('m29_empty_index.mlog', A.replace(IB + '\n' + index + IE, IB + '\n' + IE, 1))

# --- duplications ----------------------------------------------------------
facts_full = FB + '\n' + facts + FE + '\n'
index_full = IB + '\n' + index + IE + '\n'
repro_full = RB + '\n' + repro + RE_ + '\n'
pd_line_pos = A.find('package_digest: ')
w('m30_dup_facts_section.mlog', A[:pd_line_pos] + facts_full + A[pd_line_pos:])
w('m31_dup_index_marker.mlog', A[:pd_line_pos] + IB + '\n' + A[pd_line_pos:])
w('m32_dup_commit_sha.mlog', A[:pd_line_pos] + 'commit_sha: ' + 'ab' * 20 + '\n' + A[pd_line_pos:])
w('m33_dup_version.mlog', A[:pd_line_pos] + 'version: 9.9.9\n' + A[pd_line_pos:])
w('m34_dup_digest.mlog', A[:pd_line_pos] + 'package_digest: ' + '00' * 32 + '\n' + A[pd_line_pos:])

# --- swap / reorder between parts ------------------------------------------
B = (ROOT / 'out' / 'B.mlog').read_text(encoding='utf-8')
bfacts = section(B, FB, FE)
w('m35_swap_facts_AB.mlog', A.replace(FB + '\n' + facts + FE, FB + '\n' + bfacts + FE, 1))
# reorder: index section moved BEFORE the facts section, bytes otherwise identical
facts_blk = FB + '\n' + facts + FE + '\n'
index_blk = IB + '\n' + index + IE + '\n'
reordered = A.replace(facts_blk + index_blk, index_blk + facts_blk, 1)
assert reordered != A
w('m36_reorder_facts_index.mlog', reordered)

# --- signature line ----------------------------------------------------------
w('m37_sig_flip.mlog', A.replace('signature: unsigned', 'signature: signed', 1))
w('m38_sig_deleted.mlog', A.replace('\nsignature: unsigned', '', 1))

# --- smuggled / duplicated structure ---------------------------------------
w('m39_junk_prefix.mlog', 'ATTACKER WAS HERE\n' + A)
gap = A.find(IE) + len(IE) + 1  # between facts END... wait IE is index END; use a gap between repro END and digest
w('m40_junk_between.mlog', A.replace(RE_ + '\n', RE_ + '\nATTACKER WAS HERE\n', 1))
w('m41_junk_after_sig.mlog', A + 'ATTACKER WAS HERE\n')
w('m42_dup_header.mlog', A.replace(RE_ + '\n', RE_ + '\n' + HDR + '\n', 1))

# --- trailing-byte shape mutations -----------------------------------------
w('m43_crlf.mlog', A.replace('\n', '\r\n'))
w('m44_trailing_ws.mlog', A.rstrip('\n') + '   \n')
w('m45_no_final_nl.mlog', A.rstrip('\n'))

# --- anchor form mutations (verify side) ------------------------------------
w('m46_anchor_upper.mlog', A.replace(sha, sha.upper(), 1))
w('m47_anchor_39hex.mlog', A.replace('commit_sha: ' + sha, 'commit_sha: ' + sha[1:], 1))
w('m48_anchor_64hex.mlog', A.replace('commit_sha: ' + sha, 'commit_sha: ' + 'ab' * 32, 1))
w('m49_anchor_nonhex.mlog', A.replace('commit_sha: ' + sha, 'commit_sha: ' + 'zz' * 20, 1))

# --- blank entry inside the index section -----------------------------------
w('m50_index_blank_entry.mlog', A.replace(IB + '\n' + index + IE, IB + '\n\n' + index + IE, 1))
