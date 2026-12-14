# ADR-0239: the cron_add dispatch-target guard — the check-time refusal

**Status:** Proposed (executed within naryad №1108, MX-009 out-of-queue, P2 — the status flips to Accepted at the owner's acceptance)
**Date:** 2026-12-14
**Naryad:** №1108 (issue #2312)
**Depends on:** ADR-0175 (the cron tick-context), ADR-0009 (the unknown-name check class), №413 (the CRON_JOB_FAILED stamp), №418 (the cron reliability contract), the Kamerton defect report #116 (the fact source, pinned v0.42.0)
**Extends:** nothing — a semantic-check addition over the existing contracts. Supersedes nothing.
**Owner decisions:** the issue states «Решение владельца: Не дано. Выбор (а)/(б)/(в) — через ADR» — the variant choice is recorded HERE as the naryad's execution decision (Proposed, like ADR-0235/0236/0237/0238): **variant (а)**, the check-time guard, with the scoping and the boundaries fixed in §3.

## 1. Context

`cron_add(cron_expr, prompt)` registers a recurring job whose `prompt`
IS a dispatch-target name — the source contract says so explicitly
(`CronJobSpec`, src/builtins/cron.rs: «a builtin or pattern NAME») —
and the scheduler fires due jobs «by calling the prompt as a pattern».
A registration whose prompt is a string literal that resolves to
NOTHING passes silently today, and the failure surfaces at every tick:
`[CRON_JOB_FAILED] unknown pattern: <name>` — the live defect of the
flagship application (Kamerton `setup_register()` →
`cron_add(weekly, "tg_weekly_tick")`, Kamerton #116, дефект со времён
Н2-13). `mlog check` does not catch the class: the second argument is
never resolved against the declared patterns — the second hole of the
same class ADR-0009 closed for flow steps.

The №418 runtime contract (arity 2..5, D1–D6, the persistent store,
the pure fire decision, «a missing handler is not an error» for the
D5 reminder-delivery channel) is the pinned ground the guard may not
move; ADR-0175's fail-closed refusals stay loud and stamped.

## 2. The variant choice (why (а))

- **(б) the runtime registration guard** would refuse the registration
  the moment the call executes — and the pinned №418 program
  (`LIST_SRC`: `cron_add("30 21 * * *", "OfficeEvening", …)` — the
  registration-shape pin) registers against a target the test program
  never declares: the guard would red the byte-in-byte protected test.
  The variant also changes the D5-adjacent semantics (what a prompt
  MAY be at the moment of registration) — a contract move the issue
  reserves for the explicit различение, and the heavier one (the
  pattern table must reach the builtin on BOTH backends — the VM
  parity surface).
- **(в) leave as is** — the least preferred per the issue: the check
  could have caught the flagship defect before the deploy.
- **(а) the check-time guard** catches the class at the ADR-0009 point
  (the same walk, the same unknown-name shape, zero runtime change,
  zero backend surface), and its scoping keeps every pinned test green
  (§3). CHOSEN.

## 3. The guard (the scoping and the boundaries)

For every `cron_add(expr, prompt, …)` call inside a pattern body
(walker: the direct call and the container forms — let/assign/each/
while/if/match/try/return; the best-effort boundary is the №266
statement payloads), the check refuses

```
cron_add: the prompt '<name>' is not a known pattern, builtin, or
learnable — the job would fail [CRON_JOB_FAILED] on every fire
(ADR-0239); declare the pattern, resolve the name, or wrap the
registration in try
```

when ALL of the following hold:

1. `expr` is a string literal passing the registration's OWN shape
   check (`cron::is_valid_cron_expr` — the same 5-field contract) — a
   call doomed on the expression is not the defect class (the
   registration fails there anyway; the №413 stamps own it);
2. `prompt` is a string literal in the identifier form — the
   dispatch-target name shape; a free-text literal (spaces, punctuation)
   and a runtime-known (non-literal) name stay outside the guard;
3. the name resolves to NO declared pattern, learnable, or builtin —
   the resolution set is exactly the CronJobSpec contract («a builtin
   or pattern NAME»; the flow-step check uses the same three sets);
4. the call is NOT wrapped in `try` — a wrapped registration is the
   program's DECLARED failure path (the runtime handles the refusal;
   the №413 forms stay green unchanged).

The refusal is a check error (the blocking path — the program does not
compile until the target is declared or the registration is guarded),
naming the prompt, the defect class and the ADR.

## 4. The declared boundaries (the honest scope)

- **Tool-method bodies**: the first cut walks the pattern bodies only
  (`Declaration::Pattern`); a `cron_add` inside a tool method is the
  same class and the walker extends mechanically (the body shapes are
  identical) — recorded as the extension, not silently skipped forever.
- **The runtime-known names** (the second argument computed at runtime,
  the Kamerton shape after the name leaves a variable) — the check-time
  variant cannot see them; the runtime keeps the loud stamped failure
  at every fire (unchanged). Closing THAT half is (б)'s territory and
  needs the owner's различение decision first.
- **The non-identifier-form literals** — the free-text prompts are
  outside the guard by construction (the name form is the distinguishing
  predicate the issue names).
- The runtime contract (ADR-0175, №418) is byte-for-byte unchanged: no
  builtin signature, no store shape, no fire decision, no stamp text.

## 5. Consequences

- One naryad test file pins the mutation («the Kamerton registration
  reds at check») and every boundary; the №418 accommodation is two
  lines (the test program declares the target pattern its registration
  names — the pinned contract assertions untouched).
- No new builtin, no registry row, no grammar change; `is_valid_cron_expr`
  is the extracted registration shape check (the same count contract,
  now shared) — the registration behavior is unchanged.
- The check-gate class grows by one member (the ADR-0009 family) — the
  blocking-set semantics ride the existing error channel; no new gate.
