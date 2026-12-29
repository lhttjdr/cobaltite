---
id: T1073
title: Micro Focus: COPY ... REPLACING pfx BY #pid is refused
short: MF：COPY REPLACING 换成 #名字被拒
state: merged
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1068-invalid-forms
branch: t1068-invalid-forms
depends: [T1057]
claims: [crates/cobaltite-cobol (COPY, REPLACE)]
progress: 100
batch: 296
---

## Brief

Valid code refused: a data name with a # in front is accepted by T1057, but not as an operand of COPY REPLACING. See Notes of tasks/T1057-*.md. T1067 (REPLACE) changes the same place: look at it first.

## Log

- 2026-12-29 11:10 Written in the worktree of T1066 on 103031575, uncommitted, neither built nor tested. Rows in the case table copy-replace. Needs a machine; the grammar change needs golden full, core, semantics and interp.
- 2026-12-29 11:43 Moved into the tree of T1068, uncommitted, not built. `REPLACING pid BY "z"` leaves `#pid`: `#` is a part of the text-word (see T1068). Rows CPR-056, 057, 063 to 065, RPL-031. Run and commits: see T1068, Result.
- 2026-12-29 12:07 Rows for `#1st` written after the join, not run: CPR-085, CPR-086, RPL-054 (tree of T1068).
- 2026-12-29 13:20 Committed with T1068 in 08e2b16cd; tests and counts are in the log of T1068.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

## Result

## Notes for others

## Review 1 (RETURN)

**T1068: RETURN. T1073: RETURN. T1096: RETURN.** By reading, plus small trials with main's older binary. Nothing here has been built. I saw no compile error in either diff.

**T1068, holds it up**
1. **Valid code refused: `LEADING ==WS_== BY ==LS_==`.** `_` is a SEPARATOR token (cobaltite-core separation.rs; cobaltite-grammars/src/base.rs `is_cobol_word_part`), so `count_of_text_words` (replacing.rs) counts `WS` and `_` as two text-words. It joins only `-`. Main runs this program and shows `w`. The same goes for `==WS_A==`, `==_X==` and an underscore in partial-word-2. Underscore is a letter of a COBOL word (HRLHLHCLANU005). Correct the splitting itself, see 2; rows for `WS_`, `_X`, `WS_A` in COPY and REPLACE.
2. **Same cause, wrong text without a word (on main; missed before, T0895/T1067):** `COPY W REPLACING ==W== BY ==V==` changes `W_A` to `V_A`. `W_A` is one text-word and must not match. T1068 does not touch it. Correct it here, or make it a task at high priority.
3. **Guide says something false.** replace.md (en, zh, ja) exempts comments from the 256 bytes, but `check_long_line` exempts only a `*` or `/` in column 1. An indented `*> ...` line over 256 bytes, which runs on main, would be refused. Exempt it, or change the guide; add a row.

**T1068, the three points settled on paper**
- **MIF-037: settled, no point to register.** `$END` ends "the innermost $IF" (HRLHLHCOMP0M), and copied text replaces the COPY (HRLHLHCOMP02). The one-text rule is only on the pages of `>>IF` and `>>EVALUATE`. Cases 1 to 3 follow.
- **Case 4 is settled too, with no conflict.** `$IF` leaves parts of the source "not included in the compilation" and its lines "are ignored" (HRLHLHCOMP0N). A COPY there is not part of what is compiled, so its `$END` is never read. MIF-020 rests on the same rule.
  - Its message should add that a COPY in the text left out is not read, else "has no $END" misleads.
  - Add case 5: as 4, with a second `$end` in the source. That one closes the block, and nothing is told.
  - Change the row from `unsettled`, call it our reading of these pages, and put the search into docs/evidence.
- **322 characters:** agreed, REPLACE only (HRLHLHCOMP03).
- **250 characters:** agreed. I checked 2.1 en (250) and 3.0 ja (256), not 2.3.

**T1068, notes**
- BINLIT: the page says it for 11.0 en (YG_KLQcp4_rj44fxtt1Gug) and 12.0 (kof1742953057980; cite it). `>>EVALUATE TRUE` with `>>WHEN V`, and `DEFINE V(TRUE)` with `AS PARAMETER`, stop too: no row, not in the guide.
- Pages checked and right: area A, `X"` `N"` `G"` `H"` on one line, operands of COPY and REPLACE, one REPLACING in nested COPY, `$DISPLAY`, SITE-2 (Pro*COBOL 18 ja: digit first or a dash is an error, underscore allowed).
- `not_done` in parser.rs works for every dialect, not only MF. Read golden full for that.
- The changed rows say `ok` or `refused` and `yes` though none has run. Do not commit the table before the run.

**T1073, holds it up**
4. **`REPLACING pid BY "z"` still changes `#pid`.** Main gives `#"z" "z"`, "not understood", so a valid program is refused. The patch changes only the grammar of the operand, not the matching. CPR-046 hides it: `#pid BY pid` comes first and takes the word, so its text "# is a part of the word" is not shown. Make `#` part of the text-word for MF, and add a row with `pid BY ...` alone, also for `==pid==` and REPLACE.
- Note: `#1st`, a name since T1057 (batch294), is not in this base. Add a row after the join.

**T1096, holds it up**
5. **MIF-040 cannot hold.** It expects 2024 from `$set CONSTANT EXP_DATE (2024)`, the page's own example. The rule `name` in Directives.kg:682 takes no `_`, and the patch leaves it so. Main says "EXP_DATE is not defined". Take `_` into the name.
- HRCDRHCDIR24 (11.0 ja) does say that name and value can be in parentheses together, and refusing it for DEFINE is right. The correction in build.rs for names whose letters are in CONSTANT is right: main fails on `CONSTANT A(5)`.

**Not checked:** zh and ja texts in full; Java; all tests, golden full, precheck. The ids MIF-039 to 041 and CPR-045, 046 need a check against T1068 at the join, as its author says.

**Proposed line for cases.md:** "Words with `_`, `#` or a digit first, in every rule that counts, splits or matches words: they are several tokens here."

## Review 2 (PASS)

T1068 RETURN (two small points), T1073 PASS, T1096 PASS. I read /home/demo/Workspaces/koopa-rs-t1068-invalid-forms (uncommitted, on c0e4fd871). Nothing of this tree was compiled or run. I ran only cobc 3.2 and the old `cobaltite` binary of 00:53 from the main checkout. `:TAG:` was left out, as you said.

**T1068: RETURN**

1. **The `_` rule also changes programs of IBM, GC and RM, and nobody is told** (new; crates/cobaltite-cobol/src/sources/replacing.rs `is_sign_of_name`, and its use in crates/cobaltite-parser/src/preprocessing/replacing.rs).
   - Program: `01 W_A PIC X VALUE "a". 01 V_A PIC X VALUE "v".`, then `REPLACE ==W== BY ==V==. DISPLAY W_A.`
   - The old binary shows `v` with `--dialect GC`, `IBM`, `RM` and `MF`. By the new code it is `a` in all four.
   - `A_W` shows the same in GC and IBM. By reading, so does `TRAILING ==W==` or `==A==` when it meets only a part of such a name.
   - The new result is right for GC. `cobc -E` leaves `W_A`, `_W`, `W_`, `A_W_B` and `W-_W` alone for `==W== BY ==V==`, also with `-std=ibm`, `mf`, `acu` and `rm`. It replaces `LEADING ==WS_==`, `TRAILING ==_W==` and `==W_A==`. The author's "not measured with cobc" can go.
   - `#` stays Micro Focus only, which also fits: cobc makes `V#A` of `W#A`.
   - Missing in the docs: docs/using/replace.md:55 is a page "(Micro Focus)" and cites only MF pages. docs/dialects/compatibility/execution.md:240, for all dialects, speaks only of the hyphen. Add old and new there in en, zh and ja, with an IBM page for `_` in a word. I did not find that page in a short search.
   - Missing in the tests: none of the 274 cases in source_cases.json has a GC or IBM option, and the new tests use MF only. Add one test each for GC and IBM.

2. **After the join, `check` will refuse a valid literal** (crates/cobaltite-semantics/src/resolve.rs, `hexadecimal_literal`).
   - It reports any odd number of digits as a sure error.
   - f01c9be8a, which is in 145452925 but not in this base, lets MF have an odd number (`odd-hexadecimal-digits`, HRLHLHCLANU014F001 of ED 2.1).
   - `DISPLAY X"123"` would then run, while `check` calls it "not a hexadecimal literal". ACU also takes an odd number there.
   - Use `hexadecimal_bytes` with `OddDigits::of` when joining, and add a `check` row for an odd literal.

**The five points of review 1, all answered in the code**
- 1: `WS_`, `_X`, `WS_A` count as one text-word (CPR-058, 059, 061; RPL-028, 030).
- 2: `W` no longer matches in `W_A` (CPR-060, RPL-029), apart from the gap above.
- 3: an indented `*>` is exempt, and the limit is 250 before 3.0 and 256 from 3.0 or without a release (SRF-052 to 058).
- 4 (T1073): `pid` leaves `#pid` alone (CPR-057, 063, 064; RPL-031). The joined word `#qid` parses, as `cobolWord` takes a single WORD token.
- 5 (T1096): `name` takes `_` and `-`. The example of the page is MIF-043, `CONSTANT(N(3))` is MIF-042, and the refusal is MIF-044.

The paper points are answered too: 322 characters, `$IF` and `$END` in two texts, `>>WHEN` and AS PARAMETER with BINLIT.

**Compile errors:** none found by reading. I checked the changed signatures and their callers, the borrows in `settings` and `refused_operand`, and the imports.

**Notes, not holding up**
- `joined_tags` (parser replacing.rs:618): with `LEADING ==W==` on `WS_A`, the rest `S` has no tags, so the new word keeps SEPARATOR. I found no wrong result from it, only a wrong category in crates/cobaltite-backend/src/convert.rs.
- crates/cobaltite-backend/src/parser.rs did not get the check for a COPY or REPLACE left in the text, which `CobolParser` has.
- The rows marked ok/yes are expectations until the tree has run.
- The `#1st` row for T1073 is still to be added after the join.

T1062: not reviewed, as you gave it to another agent.

## Review 3 (PASS)

08e2b16cd (T1068, T1073, T1096), second look at the product code: PASS. No dialect, release or level gets another answer than before.

By reading only, nothing compiled or run. I compared every file under `src/` and `kg/` of the commit (32 files) with the reviewed tree (`after-join.patch` applied to 145452925). Only five differ: `cobaltite-grammars/src/dialects.rs`, `cobaltite-parser/src/{parser,tokens}.rs`, `cobaltite-parser/src/preprocessing/copy_include.rs`, `cobaltite-backend/src/parser.rs`.

Confirmed:
- **Conditions:** the four new properties (`dialects.rs:859-877`) have the same conditions as the places they replace. Three are `name == "MF"`; `has_no_copy_in_comment_entries` is `name == "MF" && !word_directives.osvs`, word for word the old one.
- **Releases and levels:** neither the old nor the new conditions ask for one, so `MF:VC-x`, `MF:SX-x`, `MF:LEVEL-n`, IBM and ISO versions answer as before.
- **No dialect:** still false at all callers (`is_some_and` is kept). `RenameNames` (`copy_include.rs:692`) still takes the dialect that is there.
- **Same dialect object:** each caller asks the same one as before (`self.dialect`, `opts.dialect`, `dialect`), so nothing moved between `strict` and `dialect`.
- **Split variable:** `micro_focus` in `tokens.rs` became `joins_literals` and `words_of_micro_focus`. Both equal the old value, and each goes to the right place.

Notes, neither holds the commit up:
1. `tokens.rs:157`: `Replace::of_micro_focus` gets `has_text_words_of_micro_focus()`, but it also switches the rules for comment-entries and for the end of REPLACE (`replace.rs:71`). The result is right today; it would go wrong only if that property were changed for another dialect. Marks: C 0 (wording), M 1, R 0, G 1, U 2.
2. `preprocessing/replacing.rs:134`: `OperandRules::of(d.name)` still asks for the dialect by name, in a `match` with "MF", "IBM" and "GC". The `dialect_questions` test does not see it, because it looks for `== "MF"`, `!= "MF"`, `matches!(d.name, "` and `"MF:`. The answers are unchanged from the reviewed tree. A property in `dialects.rs` would fit the rule. Marks: C 0 (no effect on results), M 2 (the test misses any such `match`), R 0, G 2, U 2.
