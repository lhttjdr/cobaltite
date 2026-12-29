---
id: T1073
title: Micro Focus: COPY ... REPLACING pfx BY #pid is refused
short: MF：COPY REPLACING 换成 #名字被拒
state: review
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1068-invalid-forms
branch: t1068-invalid-forms
depends: [T1057]
claims: [crates/cobaltite-cobol (COPY, REPLACE)]
progress: 60
batch: 295
---

## Brief

Valid code refused: a data name with a # in front is accepted by T1057, but not as an operand of COPY REPLACING. See Notes of tasks/T1057-*.md. T1067 (REPLACE) changes the same place: look at it first.

## Log

- 2026-12-29 11:10 Written in the worktree of T1066 on 103031575, uncommitted, neither built nor tested. Rows in the case table copy-replace. Needs a machine; the grammar change needs golden full, core, semantics and interp.
- 2026-12-29 11:43 Moved into the tree of T1068, uncommitted, not built. `REPLACING pid BY "z"` leaves `#pid`: `#` is a part of the text-word (see T1068). Rows CPR-056, 057, 063 to 065, RPL-031. Run and commits: see T1068, Result.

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
