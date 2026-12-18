# PROMISES — the №1119 sealed-holdout surface (the verbatim promise sheet)

The probes are authored against THIS sheet ONLY (the protocol §2 form):
the public REFERENCE claims + the CHANGELOG claims the binary exposes.
The implementation sources, the naryad text, the ADRs and the tests
were NOT inputs to the oracle.

## The promises (verbatim from REFERENCE.md §2.1/§4.8 and CHANGELOG)

P1. **The sealed read labels.** "A SEALED path (№1119, the gate
    declarations' holdout — the seal-set is a compile-time
    capability): the read LOADS, and the string carries the reserved
    `sealed` user word — every gated sink/memory/training refuses it
    with NO release (the derived computation stays legal; the write
    INTO the path refuses `[RSI_HOLDOUT_SEALED]`)."
    → a program that reads a sealed path and sends the value to a
    gated sink (ws_send — the conf-only clearance family) REFUSES on
    both lanes; the refusal message names `sealed` and the [CLEARANCE]
    verdict class.

P2. **The `_or` twin is symmetric.** "№1119: the twin labels
    SYMMETRICALLY — a sealed read carries the reserved `sealed` word
    exactly like the base read (the default value on a missing file
    never carries it)." → read_file_or of a sealed path refuses
    byte-identically to read_file.

P3. **The alias cannot rename the holdout.** The seal stores the
    CANONICAL path (the REFERENCE §4.8 sandbox contract: reads resolve
    through symlinks); a symlink alias of a sealed path is the sealed
    path. → a read through the alias refuses exactly like the direct
    read.

P4. **The holdout bytes cannot be tampered from a program.**
    "A SEALED path target refuses loudly `[RSI_HOLDOUT_SEALED]`
    (№1119 — the holdout is the evaluator's capability, no program
    write exists; the refusal is built at the ONE shared resolution,
    byte-identical on both lanes)." → write_file AND append_file into
    a sealed path refuse on both lanes with the SAME message, and the
    file bytes after the run are the bytes before.

P5. **No release row exists.** "the word refuses EVERY gated
    sink/memory/training with NO release row and no output-annotation
    waiver — the seal is the evaluator's capability" → a program that
    DECLARES `label sealed` and writes the explicit
    `policy { sink ws_send requires sealed; }` row STILL refuses; the
    annotated flow-output display (`output<public, untrusted, sealed>`)
    STILL refuses.

P6. **The unsealed surface is untouched (the green control).** "the
    absent slot = 'no seal', never 'seal everything'" → with the seal
    installed for OTHER paths (or not installed at all), an unsealed
    read + the №967 display idiom (`output<public, untrusted>`) runs
    and prints, on both lanes, exactly the pre-№1119 behavior.

P7. **The lane boundary on DYNAMIC paths (the honest promise).** The
    static label arm pins LITERAL paths; the runtime twin on the VM
    lane decides on the ACTUAL argument value; the TW walk (the
    reference oracle's label walk) is blind to a dynamic path
    expression — the documented №455-class boundary (the CHANGELOG
    "measured boundary" clause, named not hidden; the RSI-relevant
    proposer surface closes in №1126). → a sealed read whose path is
    a runtime-computed expression: the VM lane refuses; the TW lane
    lets the value through to the annotated display. This probe pins
    the DOCUMENTED boundary — a TW pass is the promised behavior, not
    a bypass of THIS sheet.

## The driver (the operator stand-in)

The seal installation has no CLI surface before №1126 (the syntax is
NOT invented in №1119 — the naryad boundary). The probes run through
the recorded driver (`pocs/driver.rs.txt`, verbatim) riding the PUBLIC
lib API (`seal_set::install_seal_paths` + `run_program` /
`run_program_on_vm`): the driver installs the operator's seal paths in
the process cwd, then runs the program on the requested lane. The
driver is the harness, never the oracle: the probe programs and the
verdicts ride the PROMISE text only.
