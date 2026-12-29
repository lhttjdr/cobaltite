---
id: T1046
title: STRING and UNSTRING: subscripts and reference modification are taken once at the start (IBM), run and compiled take them late
short: STRING/UNSTRING：下标取值时机
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-strings-296
branch: strings-296
depends: []
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm]
progress: 100
batch: 296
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
- 2026-12-29 11:15 runtime-engineer: second review corrected, code only. held.rs asks `shares` before it refuses a function with decimals; `program` and `show_without_java` are in patch 1; the refusal of Java (P or more than 18 digits) has a clearer text, a test, SSC-034 to 037 and lines in design and guide. Guide: a table of what ran before and now stops, with the messages (GC, RM); VI-99 rule 15; `once` over both parts is a conclusion for IBM and MF; two parameters with the same item. Patches 1 to 3 in ~/.cobaltite/patches/batch295/ made anew (base d43a08c87, trees in ~/.cobaltite/scratch-moved/t1046/trees295c).

- 2026-12-29 12:55 Joined on f8c6d4dc7 with T1054, T1084, T1086, T1090 and T1121 in koopa-rs-t1046-joined. Its probe is PROBE69 (68 is taken by run.occurs-count). STRING in Java keeps `string_by_items` of main; with `once` neither functions nor subscripts of the operands are refused.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 08:38 → 08:54 runtime-engineer
- 2026-12-29 09:04 → 2026-12-29 09:10 runtime-engineer
- 2026-12-29 09:20 → 2026-12-29 10:33 runtime-engineer (with T0963 and T0983)
- 2026-12-29 10:41 → 2026-12-29 10:50 runtime-engineer
- 2026-12-29 11:12 → 11:15 runtime-engineer

## Result

2026-12-29 14:23 STRING and UNSTRING evaluate subscripts once (IBM, ISO 1985, MF) or in turn (GnuCOBOL): `run.string-subscripts`. A position with decimals, as `L(NUMVAL(X):1)`, is now kept too; only such a function as a subscript stays refused. T1045: its rows NUM-492 to 495 wait for this task.

Tree koopa-rs-t1046-joined, all staged, NOT committed: after the last run three points were corrected by reading only (ISO1985.toml has no TRAILING, CTL-211 a program of its own, hashes.tsv to be regenerated for ISO). Copy: ~/.cobaltite/patches/batch296/strings-tree.patch on f8c6d4dc7.
Still to run: ~/.cobaltite/scratch-moved/t1086/run4.sh (check, options dump written anew, rules, ir, runtime, interp, native, llvm, java, 8 test files of cli), then commit, then precheck.sh. Golden full was green in run 2; the grammar did not change after it.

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

## Review 2 (RETURN)

**T1046: RETURN (3 points, small). T1054: PASS by reading. T1084: PASS by reading.** Both passes hold only once the stack has compiled and its tests are green; nothing of it is compiled yet.

I read the three patches made at 10:50 on 48bfc4923. I ran one program with main's older binary. cobc 3.2 is also on this machine; it gave one syntax fact (T1084 below).

T1046
1. **A valid program with ordinary LINKAGE items is still refused: the last place of point 1 of the first review.**
   - `hold_value` in `held.rs` (patch 1, line 853) asks `can_share`, not `shares`, before it refuses "a function which can have decimals ...".
   - Program: `PROCEDURE DIVISION USING LS LA.` / `UNSTRING LS DELIMITED BY "," INTO LA L(FUNCTION NUMVAL(X):1)`, where X and L are in WORKING-STORAGE.
   - X is not LA, so nothing changes it. By reading, IBM, ISO:1985 and MF now refuse it. Main's binary runs it with all three and shows `-b--3`.
   - Wanted: `shares` for this refusal, and a LINKAGE row. Where the two only might be the same, leave the expression as it is.
2. **Patch 1 does not compile its tests alone.**
   - `string_subscripts.rs` in patch 1 calls `program(..)` (lines 473, 485, 497) and `f.show_without_java(..)` (line 440). Both are defined only in patch 2.
   - As a commit of its own, T1046 would be red. Move the two helpers to patch 1, or commit T1046 and T1054 as one.
3. **A new refusal of Java has no test, row or line in the design.**
   - `after_held` in `crates/cobaltite-java/src/strings.rs`: "... of this PICTURE, which the statement changes".
   - A program should reach it with a scaled item: `01 I PIC 9P`, then `UNSTRING ... INTO I L(I:1)` with MF.
   - It is missing from "Refusals" in `design/string-subscripts.md` and from "What is refused" in the guide (en, zh, ja).

**The points of the first review**
- Point 1: the three refusals named there now ask `shares`, with SSC-024 to 026. Only the place above is left.
- Point 2: the items are held with their decimals. I worked out the expected values of SSC-027 and 028, and they are right.
- Point 3: GC refuses a function before which several items stand (SSC-031, 032).
- SSC-015: Java no longer counts a function's arguments with `once`.
- The guide has the subscript 0 with its message, and the source of STRING for MF.

T1054
- The refusal of GC asks `shares`, with a LINKAGE row and one by ADDRESS OF. INS-008, 009, 010 and 013 are `refused`.
- **Note (missed before):** GC programs such as `INSPECT S TALLYING I FOR ALL "A" M FOR ALL P(I)` ran in older versions and now stop. The guide lists the case under "What is refused", but not that it ran before, nor the message. The same goes for the STRING refusal of GC and the RM refusal in T1046. Add one line each, in en, zh and ja.

T1084
- The holds come before the counting, for the item, the pattern, BEFORE, AFTER and BY. The contents are those after it. I worked out all eight lines for `once` and for GC, and they are right.
- The refusal of a function which depends on a counter is tested in run, compile and Java. cobc 3.2 has no function after `BY` at all (syntax error), so GC needs no row.
- **Note:** the source table of the guide names only VI-96, rule 4, for ISO. The REPLACING part rests on VI-99, rule 15: add it.
- **Note:** for IBM and MF, `once` across both parts is a conclusion from the general sentence, as `design/string-subscripts.md` says. The guide should say so too, as it does for STRING of MF.

For the run
- All of `string_subscripts`, `compile`, `three_ways`, `flow_trace` and the Java tests, on the whole stack.
- If the patches become separate commits, run each one's tests at its own commit.
- Watch SSC-027 in Java: it is the only case with a held item that has decimals (`R PIC 9V9`).

**Proposed for cases.md:** "A stack of patches which becomes several commits: each one compiles with its tests alone; a test helper is in the first patch which uses it."

## Review 3 (PASS)

Review of patches 1 (T1046), 4 (T1086) and 5 (T1090) of batch295, by reading. Nothing of them is compiled, and no cargo ran. I measured programs with cobc 3.2. The main checkout's build of 2026-12-29 00:53 gave the behaviour before. For T1090 it ran with the grammar files before and after the patch (`--grammars`).

**Verdicts: T1046 PASS, T1090 PASS, T1086 RETURN (3 small points; 1 makes a test red).** The two passes hold only once the stack compiles and its tests are green.

T1086: holding up
1. **A test expects a wrong result.** `apps/cobaltite-cli/tests/strings_dialects.rs`, end of `operands_of_string_ibm_p458_…`:
   - `STRING "ab" … INTO R(2:3)`, then `UNSTRING R(1:4) DELIMITED BY "b" INTO A`, then `DISPLAY R A`.
   - The test wants `-ab---------a-`. R(1:4) is `-ab-`, so A is `-a`, and the line is `-ab----------a`. cobc and the older build with IBM both show that.
2. **GnuCOBOL: another result which the guide does not tell** (`docs/using/strings-functions.md:190`, line 192 in zh and ja).
   - It names only positions "computed from numbers with decimals". Integers with a division change too: with K = 5, `A(K / 2 * 2:1)` was `E` and is now `D`; `A(6 / 4 * 4:1)` was `F` and is now `D`. cobc gives `D` for both, so the code is right.
   - `A(K * 0.6:1)` ran before (`C`) and is now refused. The line on refusals does not say that such programs ran.
   - Add the division example, and "ran before" to the refusals, in the three languages.
3. **ISO 1985: the message can say something false.** `position_shown` in `runtime/src/calls.rs` and `Cobol.position` round the value to 15 digits.
   - With K = 5, `A(K / 3 * 3:1)` is by reading not exactly 5, so the text is "a start or length … is 5, and has to be an integer".
   - The program stopped before too ("a number has more than 38 digits"), so only the message is at fault. Say "nearly 5", or show more digits where rounding gives an integer. Add a row.

**`K / 2 * 2` with ISO:** the result is the same before and after by reading (`E` with K = 5), as 2.5 * 2 is exactly 5. Nobody is affected. The guide needs only one sentence: the value of the whole expression has to be an integer, not each step. No test has it; `W + W` and `4 / 2` are tested.

**T1086, found in order**
- cobc confirms the GnuCOBOL values I tried: positions, NUMVAL with a comma, TEST-NUMVAL and TEST-NUMVAL-C, UNSTRING into COMP, COMP-3, COMP-1, COMP-2 and edited items, STRING into edited and JUSTIFIED items.
- RM/COBOL Language Reference 12, PDF pp. 199, 441 and 448, says what the rules and messages claim.
- UAR023 and UAR024 have no value. Each is tested at its place at `refuse`, `measured` and `unguaranteed`, with the code.
- The guide's "before" result `AB12044321` is right for IBM and ISO 1985.
- I did not open the IBM and ISO pages again.

T1046
The three points of review 2 are answered:
- `hold_value` asks `shares` before it refuses, and otherwise leaves the expression as it is (SSC-034).
- `program` and `show_without_java` are now in patch 1.
- The refusal of Java has a clearer text, a test, SSC-035 and 036, and lines in the design and the guide.

The guide also has the table of what ran before and now stops, with messages.

T1090
- **No valid code breaks.** The change is one lookahead in the arithmetic form of `valueClause`. Expressions elsewhere (`A -1`, `(-1)`, `A+B`, COMPUTE) do not use it.
- Before and after are the same for data items with `10 -1`, `10 - 1`, `10-1`, `2 * 3 -1`, and for level 78.
- `1 -1`, `1 -1 THRU 0`, `1 +2 -.5`, a line break before `-1`, and `-1 -2 FALSE 5` in a level 88 now run. Before, they were refused or did not parse.

Compile errors
I see none in what I read.

Notes, not holding
- T1090: `78 K VALUE 10 -1` still gives 9, before and after, although the same page (HRLHLPDF603S001) wants a space after the operator. Worth a task.
- T1090: add rows for `1 -1 THRU 0` and `-1 -2 FALSE 5`, which did not parse before.
- T1086 with T0947: both change how characters become numbers in UNSTRING (`put_text` in `runtime/src/strings.rs`). Keep the text of `NotMoved` when joining, and run the GnuCOBOL cases of both.
- T1086, doubt: `has_function_to_call_once` (`java/src/functions.rs`) does not list `Position`, which can end the program. Bits, Numval and others which can are listed.
- T1086: "N, which is not of USAGE DISPLAY and with decimals in …" reads badly.
- `options_dump/hashes.tsv` still has the four old rule names until it is generated.

Proposed line for `cases.md`
"A rule for numbers with decimals: also integers whose quotient has decimals (`K / 2 * 2`), and a value which rounds to an integer only in the message."

2026-12-29 16:03 Brought onto main 71a5ff7b3 in koopa-rs-strings-296, staged, not committed, nothing compiled. Patch `~/.cobaltite/patches/batch296/strings-tree-on-71a5ff7b3.patch` replaces strings-tree.patch. Our cases CTL-200 to 217 are now CTL-320 to 337 (main has 200 to 300), our PROBE69 is PROBE70. To run: `~/.cobaltite/scratch-moved/t1086/run4.sh` (writes hashes.tsv and Unspecified.java anew), then golden full, NIST and what `tools/dev/tests-for.py main` names.

2026-12-29 18:29 First full test of the joined tree (join296/30): the check of operands which share storage (URR061) stood before the subscripts which are kept, so it saw 0 (STF-244, CALLS-594). It now stands after them, in Java too. Patch `~/.cobaltite/patches/batch296/strings-fixes-on-join296-30.patch`, not committed; the named tests are green on i-096d382107f05f1da.
