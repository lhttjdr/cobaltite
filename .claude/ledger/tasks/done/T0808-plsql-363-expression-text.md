---
id: T0808
title: PL/SQL interpreter - PLS-00363 shows "?" for expressions such as a function call, CASE, NOT, a literal of DATE
state: merged
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 24
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0783, T0795]
claims: [target_text in the PL/SQL interpreter]
commits: [bcc5b87cf]
---

## Brief

`target_text` gives "?" for many expressions (list in the Result of T0783). `patches/T0795-probe.sql` prints the text of both databases for them: take it over, with a case for each form.

## Time

- 2026-12-27 09:35 → 11:35 procobol-engineer (24 min, share of one session with T0767, T0783, T0784, T0795)

## Log

- 2026-12-27 08:29 pm: created from the report of T0783. Waits for the probe on the box.

- 2026-12-27 11:35 procobol-engineer: committed (bcc5b87cf); green, Oracle included.

- 2026-12-27 17:37 pm: merged with batch 288, main 279f4e789.

## Result

- The text of PLS-00363 for each form, and its position, as both databases show them (AL32UTF8 and JA16SJIS are the same): `argument_show` and `shown_at` in run.rs; 175 cases in tests/cases/out_arguments.toml, made from the probes patches/T0795-probe.sql, T0808-probe.sql, -2.sql and -3.sql.
- Besides the texts: a variable in parentheses, `P((N))`, and a function without arguments, `P(G)`, are PLS-00363 now (they were not); `P(T(1))` is refused as not yet, where it was a wrong PLS-00363. A form which was not measured is refused, no "?" any more.

### Review

2026-12-27 11:10 cobaltite-reviewer, bcc5b87cf (5da5701e2 with the lost line, see T0795), by reading; nothing compiled or run. **PASS**, on condition of the runs.

- `argument_show` has the measured text for each form and None for the others, which are refused; no "?" is left. ' NULL' with its blank, also inside: '+(N,  NULL)', 'F( NULL)'.
- `P((N))` is told by `parentheses`, which are not lost for a method, a constant or a nested expression. `P(T(1))` is refused as not yet.
- plsql.md has the forms in en, zh and ja alike, and the cases name the manual.

## Notes for others
