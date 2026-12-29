---
id: T1086
title: What IBM, ISO, RM and GnuCOBOL say about fractional positions, UNSTRING phrases, commas of NUMVAL and operands of STRING
short: IBM 等方言：4 条字符串规则未查手册
state: merged
priority: medium
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-strings-296
branch: strings-296
depends: [T0892]
claims: [crates/cobaltite-rules/rules]
progress: 100
batch: 296
---

## Brief

run.fractional-position, run.unstring, run.numval-comma and run.string-operands are set for Micro Focus only; for IBM, ISO, RM and GnuCOBOL their manuals were not looked up (open). Look them up (GnuCOBOL by measuring), set the rules, rows and tests.

## Log

- 2026-12-29 11:06 runtime-engineer: started, code only. Worktree is the stack T1046, T1054, T1084 merged with 1d73ae95a (T0892), where the four rules are; cobc 3.2 measured (~/.cobaltite/scratch-moved/t1086/).

2026-12-29 11:32 runtime-engineer: code, tests, rows, points UAR023/UAR024, guide and compatibility tables (en, zh, ja) written; nothing compiled or tested. Patch `~/.cobaltite/patches/batch295/4-t1086.patch`, onto the three of the stack merged with 1d73ae95a and the research files of 53a7b067f (commit f9bea585f, worktree koopa-rs-t1086-b295). On a machine: `COBALTITE_WRITE_OPTIONS_DUMP=1` and `COBALTITE_WRITE_UNSPECIFIED=1`, then cli `strings_dialects`, `strings_cases`, `string_subscripts`, interp, semantics, rules, java, native, NIST.

- 2026-12-29 12:55 Points of review 1 corrected in the joined tree: value of the test, guide on GnuCOBOL divisions and what ran before, STF-363 (ISO expressions; the message cuts, so 4.99999999999999), wording for items not of USAGE DISPLAY. `K / 2 * 2` with ISO is 5 as before: my earlier note that it can stop was wrong.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:06 → 11:32 runtime-engineer
- 2026-12-29 12:19 → 14:23 runtime-engineer (joined tree, with T1046, T1054, T1084, T1086, T1090, T1121)

## Result

2026-12-29 14:23 Four rules for strings of IBM, ISO 1985, RM and GnuCOBOL. Rows STF-320 to 363 are in design/cases/strings-dialects.tsv with design/strings-dialects.md, not in rules-to-code. When t0997-mf-research is merged, its STF-320 to 362 have to go, or the ids are there twice. Correction: ISO `K / 2 * 2` with K 5 gives 5 as before, it does not stop.

Tree koopa-rs-t1046-joined, all staged, NOT committed: after the last run three points were corrected by reading only (ISO1985.toml has no TRAILING, CTL-211 a program of its own, hashes.tsv to be regenerated for ISO). Copy: ~/.cobaltite/patches/batch296/strings-tree.patch on f8c6d4dc7.
Still to run: ~/.cobaltite/scratch-moved/t1086/run4.sh (check, options dump written anew, rules, ir, runtime, interp, native, llvm, java, 8 test files of cli), then commit, then precheck.sh. Golden full was green in run 2; the grammar did not change after it.

## Notes for others
- STF-360: GnuCOBOL keeps the last digits of a POINTER which gets too small; the run stops here with "P is too small for 11".

### Research, 2026-12-29

Commit 53a7b067f on t0997-mf-research. Rows STF-320 to 359 (design/cases/rules-to-code.tsv), page design/rules-to-code.md, evidence docs/evidence/README.md#string-rules-of-other-dialects.

Values for the TOML files (then "manual", GnuCOBOL measured):

- IBM-run: fractional-position = cut-or-rounded; numval-comma = exchanged; unstring = new value (USAGE DISPLAY receivers, functions as sender); string-operands = new value (as checked, but a group may be the receiver of STRING).
- ISO1985: fractional-position = not-supported; the other three as IBM.
- RM-run: not-supported, display-only, not-supported; string-operands = as IBM, without the size of the POINTER of UNSTRING.
- GC-run: fractional-position = new value (each operand cut, floating point too; literals and COMP/COMP-3/COMP-5 with decimals refused); unstring = any-usage, floating point included; numval-comma = exchanged, a point passed over; string-operands = not-checked.

Tests in cobaltite-interp/tests/micro_focus.rs (positions_with_decimals_, unstring_into_any_usage_, numval_with_decimal_comma_, string_operands_) and micro_focus_probes.rs use IBM and GnuCOBOL as the refusing dialects: they change with this.

Nothing is coded; no cargo was run.

## Review 1 (RETURN)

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
