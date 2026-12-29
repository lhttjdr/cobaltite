---
id: T1046
title: STRING and UNSTRING: subscripts and reference modification are taken once at the start (IBM), run and compiled take them late
short: STRING/UNSTRING：下标取值时机
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0963-t0983-t1046
branch: t0963-t0983-t1046
depends: []
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm]
progress: 85
batch: 295
---

## Brief

IBM LR p. 487 (STRING) and p. 498 (UNSTRING): subscripts are evaluated once at the start of the statement. run and compiled evaluate them late: a silent wrong result where the statement changes the subscript. Rows A11 to A13 of tasks/T1030-*.md; Java is right in A11 and wrong in A13 (correct that too, apart from T1030's own places). What the pages of Micro Focus, ISO and the other dialects say decides for each. Rows, tests in three ways, guide.

## Cases

When a subscript, reference modification, OCCURS DEPENDING ON or function of each operand is evaluated. "once" = at the start, whatever the statement changes.

| Operand | IBM (LR 6.4 p. 487, 498-499; 3.1, 6.5, VSE, Linux the same) | ISO 85 (XVII-68 (33), XVII-69 (34)); 2002 14.7.3 | Micro Focus | GnuCOBOL (cobc 3.2, -std=default, ibm, mf, cobol85) | run, compiled now | Java now |
|---|---|---|---|---|---|---|
| STRING sender | once | once | once (1) | when its turn comes | its turn | once |
| STRING DELIMITED BY | once | once | once (1) | before the first sender of its phrase | at each sender | once |
| STRING INTO | once | once | once (1) | once | once | once |
| STRING POINTER | once | once | once (1) | once | read at the start, written at the end: WRONG | after INTO: WRONG |
| UNSTRING sender | once | once | once (rule 21) | once | once | once |
| UNSTRING DELIMITED BY | once | once | once (rule 22) | once | once | once |
| UNSTRING INTO | once | once | once (rule 22) | before the piece is moved | before its move: WRONG | WRONG |
| DELIMITER IN, COUNT IN | once | once | once (rule 22) | before the piece of the same INTO is moved | after it: WRONG, also for GC | WRONG |
| UNSTRING POINTER | once | once | once (rule 21) | once | read at the start, written at the end: WRONG, also for GC | WRONG |
| TALLYING | once | once | once (rule 21) | at the end | at the end: WRONG but for GC | WRONG |

(1) HRLHLHPDFC07 is silent. What settles STRING, and rule 21 against rule 22 of HRLHLHPDFC0B: the directive OLDSTRSUB (Object COBOL 4.1 cyadir.htm; COBOL for UNIX 5.0 system-reference-2-39.htm) evaluates "after implicit move operations with STRING, UNSTRING or INSPECT", "not ANSI'85 compliant", for COBOL/2 and LEVEL II; the default is NOOLDSTRSUB, also in the dialect sets of ED 2.1 to 5.0. Rule 22 has the mark ANS85, and rules with it are valid for Micro Focus (HRLHLHNOTN). So the expectations of T1030 A14 and B18 (late) do not hold for MF.

Others: OS/VS COBOL (GC26-3857-3 p. 210) and BS2000 (p. 353) take INTO, DELIMITED BY, DELIMITER, COUNT of UNSTRING late; ILE (SC09-2539-11 p. 476) says both; RM/COBOL (LRM), Fujitsu, Hitachi tell nothing found. None of these is a dialect with a value for the rule.

## Log

- 2026-12-29 08:51 runtime-engineer: pages read, cobc 3.2 measured, table written.
- 2026-12-29 08:54 runtime-engineer: paused for T0983 and T0963. Uncommitted, nothing compiled: rule run.string-subscripts (once, in-turn), PROBE68 with outputs of cobc, `held.rs` of cobaltite-ir (hidden items before the statement), interp, llvm, java strings.rs. Not yet: options_dump hashes, tests, design rows, docs. T1054 uses held.rs too.
- 2026-12-29 09:10 runtime-engineer: written: tests (cli `string_subscripts`, compile `string-subscripts`), design/string-subscripts.md with SSC-001 to 022, guide docs/using/string-subscripts.md, compatibility, semantic-rules (74 rules), evidence. Patch ~/.cobaltite/patches/batch294/t1046.patch on 6392beb6e; in the worktree it is the index (staged), T1054 is what is not staged. Nothing compiled.
  - To do on a machine: options_dump/hashes.tsv anew; rules (all), ir, interp, cli `--test string_subscripts --test compile --test arithmetic_cases`, java, three_ways.
  - T0892's rows STF-071, 246 to 248 and T1030's A14, B18 have the late values for Micro Focus: they have to become those of `once`.
- 2026-12-29 10:33 runtime-engineer: not committed, for batch 295. Staged in ../koopa-rs-t0963-t0983-t1046, patch ~/.cobaltite/patches/batch295/t1046-on-5b4bffc11.patch. Compiles without warnings; first run 18 failures, all corrected; second run: rules, ir, interp and java without failure as far as its log goes (cut off, /tmp was full). Still to run: cli string_subscripts, compile, flow_trace, three_ways; java again.

## Time

- 2026-12-29 08:38 → 08:54 runtime-engineer
- 2026-12-29 09:04 → 2026-12-29 09:10 runtime-engineer
- 2026-12-29 09:20 → 2026-12-29 10:33 runtime-engineer (with T0963 and T0983)

## Result

## Notes for others
