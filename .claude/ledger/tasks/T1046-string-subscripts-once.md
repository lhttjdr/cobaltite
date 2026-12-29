---
id: T1046
title: STRING and UNSTRING: subscripts and reference modification are taken once at the start (IBM), run and compiled take them late
short: STRING/UNSTRING：下标取值时机
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1046-b295
branch: t1046-b295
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
- 2026-12-29 10:39 runtime-engineer: on batch294 48bfc4923 with T0963 (d43a08c87, a copy of 7009540b5): staged in ../koopa-rs-t1046-b295 with T1054 and T1084, conflict of ir/src/lib.rs solved; one patch for each in ~/.cobaltite/patches/batch295 (1, 2, 3). Rows A14 and B18 of T1030 with `once` for MF are SSC-007 and the new SSC-023 (through an address; the old binary gives 3cc- and 0010). The rows of T0892 (STF-071, 242 to 244, 246 to 248) and two paragraphs of design/strings-functions.md: patch t0892-rows-once-on-4c865f6b2.patch, to be merged with or after T1046, T1054 and T1084. Nothing of today's stack is compiled.
- 2026-12-29 10:50 runtime-engineer: review 1 corrected, code only, not compiled: refusals ask `shares` (held.rs), ordinary LINKAGE runs (SSC-024 to 026); the items of an expression are held, with decimals (SSC-027 to 030); GC refuses a function before which several items stand (SSC-031, 032); Java no longer counts what is inside a function or subscript with `once` (SSC-015); guide: subscript 0 before the statement stops (SSC-033), source of STRING for MF. Known limits: two parameters given the same item, ODOSLIDE, NOBOUND. Patch 1 made anew. Next: machine at 11:40.

## Time

- 2026-12-29 08:38 → 08:54 runtime-engineer
- 2026-12-29 09:04 → 2026-12-29 09:10 runtime-engineer
- 2026-12-29 09:20 → 2026-12-29 10:33 runtime-engineer (with T0963 and T0983)
- 2026-12-29 10:41 → 2026-12-29 10:50 runtime-engineer

## Result

## Notes for others

## Review 1 (RETURN)

**T1046: RETURN (3 points). T1054: RETURN (1 point).**
I read the T1046 index in `/home/demo/Workspaces/koopa-rs-t0963-t0983-t1046` (the same as its patch) and the T1054 worktree `/home/demo/Workspaces/koopa-rs-t1046-string-subscripts`. No cargo. I measured two small programs with the local cobc 3.2 and tried three with main's older binary. Neither task has a commit or test counts yet, so both still need those.

What the written tests cannot find

**1. Both tasks: valid programs with LINKAGE items are refused.** `crates/cobaltite-ir/src/held.rs:23-24`
- `can_share` says yes as soon as one of the two places is a parameter or a based item. That is harmless where a value is only held (IBM, ISO, MF). It is wrong where the answer is a refusal.
- **T1054, GC** (held.rs:103-120). This is refused with "D in a phrase after one whose counter changes it", which is false:
  `PROCEDURE DIVISION USING S N D K.` / `INSPECT S TALLYING N FOR ALL "," K FOR ALL D`
  cobc accepts the syntax. There was no such refusal before.
- **T1046, RM** (held.rs:50). `UNSTRING LK-S DELIMITED BY "," INTO LK-A WS-T(WS-I)` is refused for the missing rule, although nothing changes WS-I. `STRING WS-T(WS-I) ... INTO LK-R` is refused too.
- **T1046, GC** (held.rs:59). The refusal for several items before one DELIMITED BY has the same cause.
- Wanted: refuse only where the two can really be the same storage, with a LINKAGE row for each of the three refusals.

**2. T1046: a wrong result without a word, MF and ISO 1985.** `held.rs:120-122`, through `settle` in `prototypes.rs`
- The value is put into an 18-digit integer, so its decimals are cut.
- Example: J is 3, then `UNSTRING "1,x" DELIMITED BY "," INTO J L(J / 2:1)`. By reading, it writes to L(1:1).
- The same `L(J / 2:1)` in DISPLAY stops: "L(0:1) is not within its 4 characters" (tried with main's binary, MF and ISO).
- Wanted: hold the items which the expression uses, or keep the decimals. Add a row with a division.

**3. T1046: a wrong result without a word, GC.** `held.rs:59` and the hold of the first phrase look only at `Operand::Item`
- A function after DELIMITED BY is evaluated again for each item. cobc evaluates it once for the phrase.
- Program, with R = "-2------", J its second byte, A = "abcd":
  `STRING "33b" "ycb" DELIMITED BY FUNCTION LOWER-CASE(A(J)) INTO R`
- cobc 3.2 shows `33yc----`. Main's binary shows `33y-----`, and the new code takes the same path for GC.
- Wanted: evaluate it once, or refuse it as for items, with a row.

What a run will show
- **SSC-015 in Java should be red.** `crates/cobaltite-java/src/strings.rs:240` still counts J, inside the argument of the function, as changed by INTO. It refuses "STRING into R, which is also one of the items it uses". The test (`string_subscripts.rs:213`) expects `33B` for IBM and MF.

Notes, none holds it up
- **Guide, T1046:** it speaks only of another result. A program whose subscript is 0 before the statement now stops. `01 I PIC 9 VALUE 0` with `UNSTRING S DELIMITED BY "," INTO I C(I)` shows `30040` on main. Name this case and its message (house rule for changes that stop programs).
- **Guide, MF row:** HRLHLHPDFC0B rule 22 is about UNSTRING only. For STRING the source is OLDSTRSUB with its default NOOLDSTRSUB, a conclusion; say so.
- **T1054:** the refusal of a function after REPLACING cites HRLHLHPDF90C to IBM and ISO users too. Name their own pages.
- **T1054:** INS-008, 009, 010 and 013 expect a refusal but have state `ok`; it should be `refused`.
- **T1054:** `t1054-on-t1046.patch` is older than its worktree, which has two more tests and INS-014 to 018. Make it anew before the join.
- **Doubt:** `extent` takes the address with all occurrences. With ODOSLIDE, an item behind a variable table lies nearer, so an overlap through a REDEFINES could be missed.
- **With T1049:** NOBOUND NOBOUNDOPT lets a receiver reach beyond its table, which `extent` does not know either.

Checked and right
- MF `once` for UNSTRING: rules 21 and 22, and the ANS85 mark in HRLHLHNOTN. OLDSTRSUB itself is refused (UDI025).
- IBM: the sentences for STRING, UNSTRING and INSPECT are in the 6.4 Language Reference.
- TRAILING: the diagram of format 5 has one phrase, no BEFORE or AFTER, and REPLACING too. The single-character rule is on the page.
- I did not look up the ISO and RM pages.

**Proposed for cases.md**
- A "can be the same storage" test that is used for a refusal: try it with ordinary LINKAGE items that are not the same.
- A value kept before a statement: try an expression with decimals (`J / 2`), and compare it with the same expression in DISPLAY.
