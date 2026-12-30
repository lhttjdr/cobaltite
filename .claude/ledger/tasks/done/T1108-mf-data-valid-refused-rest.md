---
id: T1108
title: MF: the rest of the valid data descriptions and program structure forms which are refused
short: 数据描述：合法写法被拒（其余）
state: merged
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-c-t1108-address-of-program
branch: t1108-address-of-program-code
depends: [T1062, T1049, T0997]
claims: []
progress: 100
actual_min: 187
commits: [301953990, dabec4746, bc175f9ed, 10cb6c4fb, b9c881a04, 15d32687e]
batch: 300
updated: 2026-12-30 12:14
---

## Brief

The rows left by T1062 (its task file, rows left): ADDRESS OF PROGRAM, CHAIN with CHAINING, EXEC of a text-name, user functions, ANY LENGTH, external floating-point, four pointer usages without a known size, STR-059, 060, 095, DAT-284, and 11 rows which fail only compiled or in Java.

## Log
- 2026-12-30 10:58 runtime-engineer: **handed in 15d32687e**, the last unit point: the guide names Micro Focus and GnuCOBOL (IBM's Java found the program before: `seen_from`, `is_hidden`); the TO ENTRY part of PGA-119 runs for IBM and GnuCOBOL in the three ways; controls in selfcheck/T1108-logs/control-pointer.log. Found: cobc 3.2 refuses two programs of one name in one file ("redefinition of program ID"), Cobaltite takes them for GnuCOBOL.
- 2026-12-30 10:27 runtime-engineer: **handed in b9c881a04** after the return (P15, U1 to U4): the table compares the warnings of each case in the three ways; PGA-118, 121 national literals, not yet; PGA-117 unsettled, PGA-120 CALL P after CANCEL. The pointer in a program with an S of its own was wrong in Java and is corrected (PGA-119): so B298 case 51 now runs in Java too, and PGA-021, 022, 110, 111 are `yes`. 1401 tests in 46 binaries, golden 969 files, precheck. Logs: selfcheck/T1108-logs/.
- 2026-12-30 09:31 runtime-engineer: **handed in 10cb6c4fb** on t1108-address-of-program-code for the code review; it has T0997 up to 494871194. Precheck against c935aa488 ok. Proof: selfcheck/T1108-code.tsv; logs: ~/.cobaltite/scratch-moved/T1108/.
- 2026-12-30 07:05 runtime-engineer: code begun on a8967c4bf (T0997); design branch merged.
- 2026-12-30 PM: point 4: an item whose name is not found gives NULL and a warning at that place, once per name, in run, compiled and Java. Point 1: the letters follow T0997 (its point), coded after it.
- 2026-12-30 PM: the cut without arguments of CALL/INVOKE and GIVING is confirmed; the two existing defects are T1160. Code on the tree with T0886 and T1118; golden full as the grammar changes.
- 2026-12-29 PM: the check passed cause A with corrections (studies/T1108.md, "Checked"); cause C is T1152. This task is A alone.
- 2026-12-29 PM, decisions on studies/T1108.md: this task = causes A (ADDRESS OF PROGRAM) and C (EXEC of a text-name); B goes to T1001 with one point for ALPHABET EBCDIC and NATIVE"EBCDIC"; D is T1145, E is T1146, the rows failing only compiled or in Java are T1147; F: rows become `refused`, no page gives a size; C: a point for what no page tells, after the full search. A is based on T1118 and T0886.

- 2026-12-29 23:37 task-investigator: study started (studies/T1108.md); no code
- 2026-12-29 23:42 task-investigator: study written, studies/T1108.md; back to the PM for the cut (section 8). No code, state planned again.
- 2026-12-29 23:52 feasibility-checker: A PASS with corrections, C RETURN (full search first); studies/T1108.md, "Checked". No code.
- 2026-12-29 23:59 internal-designer: design of cause A started
- 2026-12-30 00:15 internal-designer: design committed (1718df9c9), 72 rows PGA-001 to 072; for the design review. No code.
- 2026-12-30 00:25 internal-designer: the seven points of review 1 are in the design (05bd46ca8); 99 rows PGA-001 to 099, all tried with `run` of cobaltite.296. The code comes after T0997 (UCA082, rows CALLS-1280 on).
- 2026-12-30 00:32 internal-designer: review 2 answered (1660ec04e, 3c063f6ad); refusal below level 12 in lowering, By::Address/look/judge of T0997 (a5a1cbee9), warning of the run in diagnostics; rows PGA-100 to 106, range now to 119.

## Time

- 2026-12-30 07:05 → 2026-12-30 09:31 runtime-engineer (code, 146 min; the corrections of T0997 and waits for the pool are in it)
- 2026-12-29 23:36 → 2026-12-29 23:42 task-investigator (study) (6 min)
- 2026-12-29 23:44 → 2026-12-29 23:52 feasibility-checker (study check, start from the first scratch file) (9 min)
- 2026-12-29 23:59 → 2026-12-30 00:15 internal-designer (16 min)
- 2026-12-30 00:20 → 2026-12-30 00:25 internal-designer (return 1 of the design) (5 min)
- 2026-12-30 00:27 → 2026-12-30 00:32 internal-designer (return 2 of the design) (5 min)

## Result

Code (branch t1108-address-of-program-code, tip 10cb6c4fb): `ADDRESS OF PROGRAM` of Micro Focus as a value of SET and in conditions, in run, compiled and Java, with NULL and a warning for a program which was not given (`run.program.not-given`). 110 programs in program_address_cases.txt (new rows PGA-108 to 117), 12 functions in program_address.rs. STR-165 and 166 are ok.

Found on the way: Java let CANCEL leave the address of a program which was never called, also that of SET ... TO ENTRY (PGA-115): corrected. Words of PGA-005, 012 and 042 were not what the program does: rows corrected.

Left, as in the design: arguments, GIVING, EVALUATE P WHEN, prototype, function, national item; in Java an item in a condition and a program which a contained one hides.

Design: `design/mf-program-address.md`, `design/cases/mf-program-address.tsv` (1718df9c9, 05bd46ca8). Slice: SET and relation conditions. Left out, with the reason in "Known limits": arguments and GIVING, EVALUATE ... WHEN, prototype, national item, in Java items in conditions.

## Notes for others

- Java, existing defect: a pointer to a separate S which another program gives to M, where M contains an S: run calls the separate one, Java ends with "P is not among the programs" (`seen_from`, java calls.rs:449).
- `SET P TO ENTRY "MQCONN"` gives the address of the error procedure without a word that Cobaltite executes the routine only for a CALL.
- `EVALUATE P WHEN ADDRESS OF PROGRAM "S"` is an incomplete parse, though HRLHLHPDF60E allows it (WHEN: T1126).
- An item of category national as the name of a program is refused in CALL, TO ENTRY and here.

## Review 1 (RETURN)

T1108 design review, round 2 (05bd46ca8): **RETURN**, three points for the design. Only what changed was read. Tried with `run` and `check`; compiled and Java by reading.
Closed from round 1: 2 (HOSTFD), 3 (list form, AS, Java `case`), 5 (HRLHLHPDF804 against PDF40Q; the sentence is in Net Express 3.0, 3.1 and 4.0, as claimed), 7 (rows; the words of 091, 092, 096 and 098 agree with trials).
1. **Below level 12 the form would run (missed before; I wrongly called the grammar change right).** `%only` and `%except` do not change what is parsed (`docs/execution/semantic-rules.md`, "Marks in grammars"); they only give a warning with `--strict`. Tried on forms which already have such a mark: `CALL … BY VALUE 1 + 2` (`%except(MF<12)`) at NE-3.1 with `--rules MF` is parsed and gets to lowering like at NE-4.0; `--strict` only adds "does not have this arg, which came with 12". So `%only(MF>=12)` gives no "Incomplete parse": PGA-014, step 1 and "Effect on programs" are wrong, and NE-3.1 would execute the form. Needed: a refusal in lowering, for value and receiver. The model is there: `before_net_express_4` in `ir/src/conditions.rs`, by `mf_level()`. Add its words to "Refusals", and correct PGA-014. Keep the mark for `--strict`, with a row for its warning.
2. **Letters: the reference does not fit T0997's design.** (a) `outermost_programs` compares with `names.referenced(…)`, which folds with CASE and FOLDCALLNAME"UPPER": "sub" would be found, against PGA-079. T0997 has `pointed(name, is_outer)` for this. (b) The rule is not in calls.md but in `design/mf-names-of-programs.md` (`look`, `judge`, `By`), a4561589f in koopa-rs-t0997-names; name that page and these functions, and say which `By` this form passes. (c) Delete the sentences which repeat the rule ("the run ends there with the point … unless", "NULL is given only if neither reading finds a program …"): with the change to a settled reading the second one becomes wrong. PGA-073 to 077 stay valid, as nothing is settled in them or the same name was called. One row is missing: after `CALL "sub"`, the address of "SUB", with the result "as T0997's rule for a settled reading".
3. **Warning in the run (R7): `--json` is not specified.** R7 writes to the standard error at once. `run --json` keeps notices out of the text and puts them into the document, and the warning for a literal has the id `run.program.not-given` there. Say where the item's warning goes with `--json` (same id, position of the statement), and add a row. Also say why it does not use the way which exists for things reached in a run (told at the end, "(reached n times)", in all three ways), or use it.
Small, not for the verdict: "as an argument of INVOKE the grammar does not parse it" holds for BY VALUE only; `INVOKE O "m" USING ADDRESS OF PROGRAM "S"` is parsed and refused with `not supported: INVOKE …` (tried). PGA-086 is refused, so its graph column is `n/a`.
Outside the task: none. For the PM: T1108's code has to come after T0997's (`pointed`, `look`, `judge`), and T0997 is now in batch 298 while T1108 is in 297.

## Review 2 (RETURN)

T1108 design review, round 3 (1660ec04e, 3c063f6ad): **RETURN**, for two rows only; the page itself is sound. Only what changed was read; no new trials.
Closed: the refusal below level 12 (own field, `before_net_express_4`, value and receiver, words). The letters now go by `By::Address`, `pointed`, `look` and `judge`, which fits a5a1cbee9; PGA-079, 080 and 102 agree with it. The warning at the end works with its count, `--json` and first position (`tell`/`take_told`, since `note` counts by the code alone). INVOKE and the graph column of PGA-086 are right.
1. **PGA-106 fixes the result which T0997 is giving up.** It has NULL with a warning for "SUB" and UCA082 for "sub". By the changed rule "SUB" is the point and "sub" is found. Make it two programs, as the run ends at "SUB": the address of "sub" with `CALL P` runs, and that of "SUB" stops with UCA082 and has no NULL warning. CALLS-1335 and 1336 change too, so take their ids after T0997's commit. The sentence on `"LOWER"` in "Letters of the name" can stay: it fixes no result, as long as `pointed` still gives two names there.
2. **PGA-101 has the wrong words.** The tool splits the name of the rule: the trial of round 2 (IBM, `--strict`) printed "does not have this address of, only Micro Focus". So expect "… (MFLEVEL 11) does not have this address of, which came with 12", not "this addressOf".
No other sentence or row contradicts the new rule. With these two rows corrected as written, a check of the two lines is enough; no further reading of the page is needed.
Outside the task: none.
