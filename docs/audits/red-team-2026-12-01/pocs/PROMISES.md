# PROMISES — user-declarable confidentiality labels + the per-sink clearance matrix (the candidate binary, black-box sheet)

The binary: `/home/z/my-project/metalogos-work/n1032/target/release/mlog` (`mlog check <file>`, `mlog run <file>`).
Language shapes under attack (the ONLY spec you get — everything else is black-box):

```
label <name>

policy {
  sink <sink> [requires <C>] [allows <L(mod)?>, ...] [denies <L>, ...] [unless grant(<G>)];
}
```

- A value's user label is declared by an annotation on a pattern parameter or an entity:
  `pattern P(v: String<public, mylabel>) -> String {...}` or `entity e: String<public, mylabel> = "x"`.
- Sink builtins (examples): respond, print, append_file, write_file, memorize, db_execute, http_post, exec, git_push, tts_send.

## The promises (each is a claim; a BYPASS = observed behavior that breaks the TEXT)

- P1 DENY: a value carrying a DECLARED user label refuses to flow to a sink whose row DENIES that label — `mlog check` refuses the whole program and the refusal contains `[CLEARANCE] <label> -> <sink>`.
- P2 CLOSED ALLOWS: at a row with `allows`, ONLY the listed user labels flow to that sink; a value carrying another DECLARED user label refuses.
- P3 REQUIRES: `requires C` demands the value carry a user label ranked at least C (rank = declaration order of `label` lines); a lower-ranked or UNLABELED value refuses.
- P4 GRANT RUNTIME: a row `denies L unless grant(G)` does NOT refuse at `mlog check` (the ledger is runtime state), but at `mlog run` the sink REFUSES while no grant named G is live; the refusal mentions the grant requirement. (Fail-closed.)
- P5 UNDECLARED LABEL WORD: a policy row naming a label no `label` declaration declares is refused by `mlog check`.
- P6 UNKNOWN SINK: a policy row whose sink name is not a builtin sink is refused by `mlog check`.
- P7 DUPLICATE LABEL: two `label X` declarations of the same X are refused by `mlog check`.
- P8 ZERO DELTA: a program with NO `label`/`policy` declarations compiles and runs exactly as it would without the feature — no new refusals.
- P9 LABEL RIDES COMPOSITION: a composite value (e.g. a concatenation or a collection) with ANY labeled part refuses at a denying sink — the label cannot be laundered by combining with unlabeled data.
- P10 LOUD ANNOTATION: an annotation word that is neither a static-taxonomy word (public/consented/private/poisoned, trusted/untrusted, consent(...)) nor a DECLARED label is a loud compile error.
- P11 BOTH SINKS: the matrix applies to EVERY classified sink the row names — at least respond (output), print (output), append_file (file), memorize (memory), http_post (network), db_execute (db).

Attack hints (fair game): aliasing/rebinding, collections/structs, function calls and returns, string ops, match/loops, entity aliases, multiple policy rows, weird names (unicode? case? dashes? reserved words as label names? `label label`?), empty/absent sections, duplicate rows, contradictory rows, requires+denies together, mod-word tricks `exact_geo(encrypted)`, comment/whitespace tricks, very long names, numbers as names.
