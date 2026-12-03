#!/usr/bin/env python3
"""№467 (gh#688): the typed-signature share metric over BUILTIN_REGISTRY.

Stage 0 of the type system (gate gh#680 decision 3-A): a builtin spec row
is TYPED when it carries the documented return-type string (the `spec!(
..., handler, "Type")` variant); its `Type::from_path` conversion happens
at the registry fill site. This script computes the share of typed rows
over the registry from the checked-in source and gates it against the
baseline floor:

  - the share may ONLY GROW (the owner's strengthening: the metric rises
    every release — a share BELOW the floor is a regression and fails CI);
  - the floor moves only up (a raise happens in the same PR that types
    more rows — the baseline header records the history).

Usage:
  type_signature_share.py                 → prints the share report
  type_signature_share.py --list          → the untyped builtin names
  type_signature_share.py --gate BASELINE → exit 1 if share < floor
"""
import re
import sys

ROOT = __file__.rsplit('/scripts/ci/', 1)[0]
REGISTRY = ROOT + '/src/builtins/registry.rs'

SPEC_RE = re.compile(r'spec!\("([a-z_0-9]+)"')
# №809 (ADR-0199): the maturity tier literal — the №796 trailing argument
# of every spec! row (the vocabulary is closed: stable | experimental | parked).
TIER_RE = re.compile(r'"(stable|experimental|parked)"')
TYPED_RE = re.compile(
    r'spec!\("([a-z_0-9]+)",[^\n;]*;\s*[A-Za-z_0-9]+\s*,\s*"' + r'(?!stable"|experimental"|parked")' + r'([A-Za-z][A-Za-z0-9<>{}:,_|]*)"(?:\s*,\s*"(?:stable|experimental|parked)")?\s*\)'
)  # №796: the trailing tier literal is part of every row — the type capture ends before it AND must not BE the tier word (the handler-only rows carry the tier, not a type)

# №560 (gh#921; the audit 02.10 M-4): the PRECISE type set — a typed row
# counts as precise when its signature names the exact shape, not just the
# family. The registry's stage-0 spec strings are bare (no `List<Param>` /
# `Struct(Name)` parameterized forms exist in the source — the honest fact
# the metric records), so precise == the bare scalar shapes
# {String, Float, Bool, Unit}; a bare `List`/`Struct` is typed-but-coarse
# (the audit: ≈49% of the typed rows). The set grows when the registry
# starts carrying parameterized signatures — by a registry PR, never by
# loosening this definition.
PRECISE_TYPES = {'String', 'Float', 'Bool', 'Unit'}

# №627 (gh#1110): the field-label stage-0 vocabulary — the byte-exact
# mirror of the Rust `Label::as_str` tokens and the №627 grammar checkers
# in `src/builtins/sig_types.rs` (`split_field_meta`,
# `path_is_parameterized`, `field_meta_well_formed`). The two locks
# cannot drift: this script counts the SOURCE rows, the in-tree test
# counts the COMPILED specs.
FIELD_LABELS = {'internal', 'private', 'untrusted'}
FIELD_NAME_RE = re.compile(r'[A-Za-z0-9_]+')


def split_field_meta(s):
    """Mirror of the Rust const fn split_field_meta (№627): (head, meta) —
    the section exists when the string ends with `}` and there is a `{`
    whose preceding byte is `>`; meta "" = absent."""
    if len(s) < 2 or not s.endswith('}'):
        return s, ''
    o = s.rfind('{')
    if o >= 1 and s[o - 1] == '>':
        return s[:o], s[o + 1:-1]
    return s, ''


def path_is_parameterized(s):
    """Mirror of the Rust const fn (№623 + the №627 brace extension):
    the ORIGINAL rule runs on the head verbatim. №740: a TOP-LEVEL-union
    string is NEVER parameterized (the union is its own category); a
    pipe INSIDE <> is an inner union — `List<Float|String|Unit>` stays a
    parameterized List (the byte-exact twin of the Rust depth probe)."""
    if _has_top_level_pipe(s):
        return False
    head, _ = split_field_meta(s)
    if not head.endswith('>'):
        return False
    if not (head.startswith('List<') or head.startswith('Struct<')):
        return False
    return not (
        head.endswith('<private>')
        or head.endswith('<internal>')
        or head.endswith('<untrusted>')
    )


def _has_top_level_pipe(s):
    """№740 mirror of the Rust bytes_has_top_level_pipe: a `|` at depth 0
    (outside any `<>`) — the union split point; a pipe inside `<>` is an
    inner union (the erasure's parameter business)."""
    depth = 0
    for ch in s:
        if ch == '<':
            depth += 1
        elif ch == '>':
            depth -= 1
        elif ch == '|' and depth == 0:
            return True
    return False


def union_arms(s):
    """№740 mirror of the Rust depth-aware union split: the top-level
    `|` segments, or None when the string carries no top-level pipe
    (not a union candidate)."""
    if not _has_top_level_pipe(s):
        return None
    arms, start, depth = [], 0, 0
    for i, ch in enumerate(s):
        if ch == '<':
            depth += 1
        elif ch == '>':
            depth -= 1
        elif ch == '|' and depth == 0:
            arms.append(s[start:i])
            start = i + 1
    arms.append(s[start:])
    return arms


def _arm_is_stage0_clean(arm):
    """№740 mirror of the Rust arm_is_clean (the drop-free accept-set
    mirror of from_path): the flat names (the documented vocabulary —
    the aliases Dict/SeriesHandle included), the List</Struct< forms,
    the №627 meta form."""
    flat = {
        'Int', 'Float', 'Bool', 'String', 'Unit', 'List', 'Map', 'Dict',
        'Struct', 'Fluid', 'Secret', 'Reflex', 'Grant', 'Series',
        'SeriesHandle', 'Media', 'Embodied',
    }
    if arm in flat:
        return True
    if arm.startswith('List<') and arm.endswith('>'):
        return True
    if arm.startswith('Struct<') and arm.endswith('>'):
        return True
    if arm.endswith('}'):
        head, meta = split_field_meta(arm)
        return (
            head.startswith('Struct<')
            and head.endswith('>')
            and bool(meta)
            and field_meta_well_formed(meta)
        )
    return False


def union_well_formed(s):
    """№740 mirror of the Rust union_well_formed: ≥2 top-level arms,
    every arm a stage-0-clean spelling, STRICTLY ascending byte order
    (the canonical form — duplicates and unsorted arms fail closed)."""
    arms = union_arms(s)
    if arms is None or len(arms) < 2:
        return False
    for arm in arms:
        if not _arm_is_stage0_clean(arm):
            return False
    return all(a < b for a, b in zip(arms, arms[1:]))


def union_arm_covered(arm):
    """№740: the per-arm covered grade — the SAME rules the №644 top
    level applies (scalar ∨ parameterized, a Struct-shaped arm needs
    the well-formed meta). A union row is covered when EVERY arm is
    covered-grade (the false-warn guard: every reachable arm is named
    and precisely shaped)."""
    if arm in PRECISE_TYPES:
        return True
    if not path_is_parameterized(arm):
        return False
    if arm.startswith('Struct<'):
        meta = field_meta_of(arm)
        return bool(meta) and field_meta_well_formed(meta)
    return True


def field_meta_well_formed(meta):
    """Mirror of the Rust const fn field_meta_well_formed (№627):
    entry (',' entry)*, entry = name:label, the name [A-Za-z0-9_]+ (ASCII,
    non-empty), the label in the stage-0 vocabulary, NO spaces, at least
    one entry, no trailing comma."""
    if not meta:
        return False
    for entry in meta.split(','):
        if ':' not in entry:
            return False
        name, _, label = entry.partition(':')
        if not name or not FIELD_NAME_RE.fullmatch(name):
            return False
        if label not in FIELD_LABELS:
            return False
    return True


def field_meta_of(s):
    """Mirror of the Rust fill-site extractor: the section inner when the
    head is the Struct< spelling, else "" (shape-only — the well-formedness
    armor lives in from_path and the in-tree grammar test)."""
    head, meta = split_field_meta(s)
    if head.startswith('Struct<') and head.endswith('>'):
        return meta
    return ''


def rows():
    text = open(REGISTRY, encoding='utf-8').read()
    total = SPEC_RE.findall(text)
    typed = TYPED_RE.findall(text)
    typed_types = {name: t for name, t in typed}
    # №809 (ADR-0199): the per-row maturity tier — the №796 trailing
    # literal on the spec! line. Line-based like every other reader here;
    # the tier is the LAST tier literal on the line (the macro grammar
    # makes it the row's trailing argument).
    tiers = {}
    for line in text.splitlines():
        nm = SPEC_RE.search(line)
        if not nm:
            continue
        tm = TIER_RE.findall(line)
        if tm:
            tiers[nm.group(1)] = tm[-1]
    return total, typed_types, tiers


def stable_share():
    """№809 (the C3-a T3 owner decision, ADR-0199): the typed share over
    the STABLE tier — the new PRIMARY definition. The reasoning: the
    reference level is what the users get by default; the experimental
    and parked rows sit outside the primary contract (the parked ones
    refuse at check by the №799 gate), so counting them in the primary
    denominator diluted the honest figure. The full-526 general share
    stays beside it (the definition is a CHANGE of the primary figure,
    not an erasure of the old one) — and the floors of BOTH only move
    up."""
    total, typed_types, tiers = rows()
    stable_total = sum(1 for name in total if tiers.get(name) == 'stable')
    stable_typed = sum(1 for name in typed_types if tiers.get(name) == 'stable')
    stable_bp = (stable_typed * 10000) // stable_total if stable_total else 0
    return stable_typed, stable_total, stable_bp


# №661 (issue #1162; the К-Б stage-2 verdict gh#1144): the ENFORCEMENT —
# every parameterized Struct row of the registry MUST carry a well-formed
# field-meta section. The carve-out is a NAMED list — the dynamic forms
# whose fields are whatever the user sent (limitations.md: outside the
# per-field tables BY CONSTRUCTION). Growing this list = an explicit,
# reviewed edit in a PR — never a default, never a silent skip (the
# anti-Goodhart posture).
FIELD_META_ENFORCE_EXCEPTIONS = {
    'json_body': 'JsonBody is dynamic — the fields are whatever the user sent '
    '(limitations.md): outside the per-field tables BY CONSTRUCTION',
    'form_data': 'FormData is dynamic — the fields are whatever the user sent '
    '(limitations.md): outside the per-field tables BY CONSTRUCTION',
    # №1034 (ADR-0225): the pg row shape is the query's projection — the
    # fields are whatever the schema returned (the cell ladder); the
    # static per-field labeling would be the fictional table the №712
    # armor refuses. The LABELS ride the whole-value posture
    # (pg_row_flow_label), not the field-meta.
    'pg_query_one': 'Row is dynamic — the fields are whatever the query '
    'returned (the schema projection; ADR-0225 §rows): outside the '
    'per-field tables BY CONSTRUCTION',
}


def compute():
    """(total, typed, typed_bp, precise, precise_bp, ls_total, param,
    param_bp, struct_total, fieldmeta, fieldmeta_bp) — integer-exact bp."""
    total, typed_types, _tiers = rows()
    n_total = len(total)
    n_typed = len(typed_types)
    # №1040 (gh#2145): the parameterized forms exist in the source now —
    # the metric's own clause ("the set grows when the registry starts
    # carrying parameterized signatures — by a registry PR, never by
    # loosening this definition") activates: a parameterized spelling
    # names the exact shape (the №740 covered-grade rule agrees — the
    # same predicate the per-arm grade applies).
    n_precise = sum(
        1
        for t in typed_types.values()
        if t in PRECISE_TYPES or path_is_parameterized(t)
    )
    # №623 (gh#1086): the THIRD metric — the parameterized share among the
    # List/Struct rows. The denominator: every typed row whose base type
    # (before `<`) is List or Struct (the audit t94 base: 84 bare); the
    # numerator: the rows carrying the parameterized spelling
    # (`List<T>` / `Struct<Name>`). Only-up; the Z-2 verdict (gh#1077
    # superseded) stopped the precise-share movement by scalars — THIS
    # metric is where the typed movement of the 0.30 cycle lives.
    ls_types = {
        n: t
        for n, t in typed_types.items()
        if union_arms(t) is None and t.split('<', 1)[0] in ('List', 'Struct')
    }
    n_ls = len(ls_types)
    n_param = sum(1 for t in ls_types.values() if '<' in t)
    # №627 (gh#1110): the FOURTH metric — the field-label share among the
    # parameterized Struct rows. The denominator: every typed row whose
    # spelling is the parameterized Struct form (Struct<Name>, with or
    # without the field-meta section — the path_is_parameterized mirror);
    # the numerator: the rows carrying a well-formed non-empty field-meta
    # section (the №627 grammar mirror — the same checker the Rust fill
    # site + from_path enforce). Only-up; the №757 floor procedure.
    n_struct = 0
    n_fieldmeta = 0
    for t in typed_types.values():
        if not t.startswith('Struct<') or not path_is_parameterized(t):
            continue
        n_struct += 1
        meta = field_meta_of(t)
        if meta and field_meta_well_formed(meta):
            n_fieldmeta += 1
    typed_bp = (n_typed * 10000) // n_total if n_total else 0
    precise_bp = (n_precise * 10000) // n_total if n_total else 0
    param_bp = (n_param * 10000) // n_ls if n_ls else 0
    fieldmeta_bp = (n_fieldmeta * 10000) // n_struct if n_struct else 0
    return (
        n_total,
        n_typed,
        typed_bp,
        n_precise,
        precise_bp,
        n_ls,
        n_param,
        param_bp,
        n_struct,
        n_fieldmeta,
        fieldmeta_bp,
    )


def main():
    total, typed_types, _tiers = rows()
    (
        n_total,
        n_typed,
        typed_bp,
        n_precise,
        precise_bp,
        n_ls,
        n_param,
        param_bp,
        n_struct,
        n_fieldmeta,
        fieldmeta_bp,
    ) = compute()
    args = sys.argv[1:]
    if '--list' in args:
        for name in sorted(total):
            if name not in typed_types:
                print(name)
        return
    if '--enforce-fieldmeta' in args:
        # №661: the BLOCKING coverage rule — embedded in the existing
        # type-signatures (blocking) job (the №535 cell does not grow).
        # A new parameterized Struct row without a well-formed field_meta
        # (and without a named exception) fails the CI here.
        violations = []
        for name, t in typed_types.items():
            if not t.startswith('Struct<') or not path_is_parameterized(t):
                continue
            meta = field_meta_of(t)
            if meta and field_meta_well_formed(meta):
                continue
            if name in FIELD_META_ENFORCE_EXCEPTIONS:
                continue
            violations.append((name, t))
        if violations:
            print(
                '::error::№661 field-meta enforcement — parameterized Struct '
                'rows WITHOUT a well-formed field_meta (and not in the named '
                'exceptions):'
            )
            for name, t in sorted(violations):
                print(f'  {name}: {t}')
            print(
                '  The rule (№661, the К-Б verdict gh#1144): every '
                'parameterized Struct row carries the honest per-field '
                'labels (the №650 mirror rule — the signature mirrors the '
                'real handler form). The dynamic forms are carved out ONLY '
                'by a named entry in FIELD_META_ENFORCE_EXCEPTIONS '
                '(type_signature_share.py) — the growth is an explicit PR '
                'decision.'
            )
            sys.exit(1)
        print(
            f'field-meta enforcement: OK — every parameterized Struct row '
            f'carries a well-formed field_meta ({n_fieldmeta}/{n_struct}); '
            f'the named exceptions: {sorted(FIELD_META_ENFORCE_EXCEPTIONS)}'
        )
        return
    # №560: --precise switches the METRIC (the report and the --gate value)
    # from the general typed share to the precise one. The baseline file
    # decides which floor is checked (the precise baseline carries the
    # precise floor; the general baseline the general one).
    precise = '--precise' in args
    parameterized = '--parameterized' in args
    fieldmeta = '--fieldmeta' in args
    stable = '--stable' in args
    if precise:
        n, bp = n_precise, precise_bp
        print(f'precise signatures: {n}/{n_total} ({bp / 100:.2f}%)')
        print(
            '  (the precise set: String/Float/Bool/Unit; a bare List/Struct is '
            'typed-but-coarse \u2014 the audit 02.10 M-4: the general share is '
            'reachable by coarse types, the precise one is the honest 0.29 target)'
        )
    elif parameterized:
        n, bp = n_param, param_bp
        print(
            f'parameterized signatures: {n}/{n_ls} ({bp / 100:.2f}%) '
            f'— №623: the share among the List/Struct rows'
        )
        print(
            '  (the parameterized spelling: List<T> / Struct<Name>; the '
            'stage-0 enum erases the parameter — the metric is where the '
            'typed movement of the 0.30 cycle lives, the Z-2 verdict)'
        )
    elif fieldmeta:
        n, bp = n_fieldmeta, fieldmeta_bp
        print(
            f'field-label signatures: {n}/{n_struct} ({bp / 100:.2f}%) '
            f'— №627: the share among the parameterized Struct rows'
        )
        print(
            '  (the field-meta form: Struct<Name>{field:label,...}; the '
            'stage-0 enum erases the metadata — it lives in the registry '
            'side-table BuiltinSpec.field_meta, the well-formedness is '
            'fail-closed via from_path + the in-tree grammar test)'
        )
    elif stable:
        s_typed, s_total, s_bp = stable_share()
        n, bp = s_typed, s_bp
        print(
            f'stable typed signatures: {s_typed}/{s_total} ({s_bp / 100:.2f}%) '
            f'— №809: the share among the stable tier (the C3-a T3 PRIMARY '
            f'definition, ADR-0199)'
        )
        print(
            '  (the primary denominator is the STABLE tier — what the users '
            'get by default; the experimental/parked rows sit outside the '
            'primary contract. The full-registry figure stays beside it: '
            f'{n_typed}/{n_total} ({typed_bp / 100:.2f}%) — both floors only move up)'
        )
    else:
        print(f'typed signatures: {n_typed}/{n_total} ({typed_bp / 100:.2f}%)')
        print(
            f'precise signatures: {n_precise}/{n_total} '
            f'({precise_bp / 100:.2f}%) \u2014 №560: the two shares side by side'
        )
        print(
            f'parameterized signatures: {n_param}/{n_ls} '
            f'({param_bp / 100:.2f}%) — №623: the third share (among List/Struct)'
        )
        print(
            f'field-label signatures: {n_fieldmeta}/{n_struct} '
            f'({fieldmeta_bp / 100:.2f}%) — №627: the fourth share (among '
            f'the parameterized Struct rows)'
        )
        s_typed, s_total, s_bp = stable_share()
        print(
            f'stable typed signatures: {s_typed}/{s_total} '
            f'({s_bp / 100:.2f}%) — №809: the PRIMARY definition (ADR-0199; '
            f'the full-526 figure above stays beside it)'
        )
    # basis points keep the comparison integer-exact
    share_bp = param_bp if parameterized else (precise_bp if precise else typed_bp)
    if fieldmeta:
        share_bp = fieldmeta_bp
    if stable:
        _s_t, _s_d, share_bp = stable_share()
    kind = (
        'fieldmeta'
        if fieldmeta
        else (
            'parameterized'
            if parameterized
            else ('stable' if stable else ('precise' if precise else 'general'))
        )
    )
    if '--gate' in args:
        baseline = args[args.index('--gate') + 1]
        floor = None
        for line in open(baseline, encoding='utf-8'):
            m = re.match(r'#\s*threshold_bp:\s*(\d+)', line)
            if m:
                floor = int(m.group(1))
                break
        if floor is None:
            print('::error::baseline fixture has no "# threshold_bp: N" line')
            sys.exit(2)
        if share_bp < floor:
            kind_name = (
                'field-label share'
                if fieldmeta
                else (
                    'parameterized-share'
                    if parameterized
                    else (
                        'stable typed-signature'
                        if stable
                        else ('precise typed-signature' if precise else 'typed-signature')
                    )
                )
            )
            print(
                f'::error::the {kind_name} share regressed: {share_bp} bp < '
                f'{floor} bp floor (№467/№560/№623/№627/№809: the metric rises every '
                f'release; a typed row lost its type or an untyped row was '
                f'added — type the new rows or restore the lost paths).'
            )
            sys.exit(1)
        if share_bp > floor:
            print(
                f'note: the {kind} share rose above the floor ({floor} bp) — '
                f'№467/№560/№623/№627 should raise the baseline floor to {share_bp} '
                f'bp in a follow-up naryad.'
            )


if __name__ == '__main__':
    main()
