---
id: T1163
title: A COPY inside a data description whose copybook is missing is ignored and the program runs
short: 描述中的 COPY 缺文件仍执行
state: running
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: ../koopa-rs-t1163-copy-left
branch: t1163-copy-left
depends: []
claims: [design/copy-replace.md, design/cases/copy-left.tsv, crates/cobaltite-semantics/src/build.rs, crates/cobaltite-semantics/src/layout.rs, crates/cobaltite-semantics/src/syntax.rs, crates/cobaltite-ir/src/syntax.rs, crates/cobaltite-ir/src/lower.rs, crates/cobaltite-ir/src/prototypes.rs, crates/cobaltite-parser/src/parser.rs, crates/cobaltite-parser/src/tokens.rs, crates/cobaltite-parser/src/preprocessing/, crates/cobaltite-backend/src/parser.rs, docs/using/copybooks.md]
progress: 80
batch: 298
---

## Brief

`01 X PIC X(4) COPY NOTHERE.` with a missing copybook: run, compile and java execute the program with rc 0, without a word (MF and IBM); `COPY NOTHERE.` alone and `01 X. COPY NOTHERE.` are refused (something is missing here). Refuse everywhere where a COPY stays in the text: run, compile, java and test, with and without preprocessing (T0964 rows OLC-039, 095, 096 expect this message). Also: check without --preprocess tells nothing of a program with COPY statements; say it once (design rule: nothing is lost without a word).

## Log

- 2026-12-30 00:59 internal-designer: design b978c23eb in t1163-copy-left: section "A COPY or REPLACE left in the text" of design/copy-replace.md, table design/cases/copy-left.tsv (CPL-001 to 026; range 001 to 049 taken). About 100 small programs tried with run of the existing binary. Silent today: COPY behind a clause of a data description entry (every data section, nested and called programs, level 77), REPLACE outside sentences without --preprocess, ++INCLUDE in a comment line with PANVALET"2" without --preprocess, OSVS comment-entry. All other places refuse already. java tried for two programs, compile writes the program, but no compiled program starts on this machine (a valid one neither).
- 2026-12-30 01:03 internal-designer: 6af9db355, the four points of t1163-design-review1.md corrected; CPL-027 to 030 new (order of certainty, undefined names, PROCEDURE DIVISION in the copybook).

- 2026-12-30 01:04 internal-designer: 07ffd2515, which findings of check depend on the place of the COPY; CPL-031, 032.

- 2026-12-30 01:05 grammar-engineer: code started from the passed design (07ffd2515).
- 2026-12-30 01:21 grammar-engineer: code, docs and tests written; rows (copy_left.rs, 93 programs) and guide tests ran in the pool, last two test corrections open. Two places of the design did not hold and are changed in design/copy-replace.md, to be read again: (1) `incomplete` alone cannot take the length away (`05 A PIC X.` before `COPY M.` has it too), so the item has `lacks_clauses`; (2) CPL-025 said that no data flow is claimed, but the graph has never held it back for a missing copybook, and step 3 says the code of the graph is not changed. Related tests are running.

## Time

- 2026-12-30 00:49 → 00:59 internal-designer (10 min)
- 2026-12-30 01:05 → (open) grammar-engineer

## Result

Design ready for review (07ffd2515).

## Notes for others

## Review 1 (RETURN)

T1163 design, b978c23eb: **RETURN** (points 1 to 3; 4 is small). By reading, plus trials with the existing binary in `/tmp/claude-1000/s/880630107846/scratchpad/t1163` and `t1163b`. compile was not run; analyze and the indexer by reading only.
1. **Plain `check` and lint change their exit status, against step 3 ("nothing is to be changed there") and step 5.** `certainty()` in `build.rs` depends on the order: a finding before the first gap is Sure, one after it Unsure. With `gaps` filled at the start of `program()`, all become Unsure. Trial: `05 X PIC X.` then `COPY NOTHERE.` is "problem: level 05 item without a level 01 item", rc 1, today; with the COPY first it is "uncertain", rc 0. The first would become the second, and a certain mistake is lost. Keep the order (all five callers of `certainty()`), and add a row for both orders.
2. **`01 X COPY NOTHERE.`: `check` and lint go from rc 1 to rc 0**, with and without `--preprocess`, as step 2 removes "the length of X is not known". That may be right, but the page says the status stays. Decide it, tell it under what changes and in the guide, and give CPL-008 and CPL-023 the exit status.
3. **Two expected messages will not come:**
   - CPL-016, second half: a COPY between END PROGRAM and the next program makes a unit without a heading. `lower.rs` (near line 471) returns there with `refused` only, before `Lowerer::check`, so `gaps` are never told. Today: only "what starts here is not a program" (`btw.cbl`). The same for REPLACE (`btr.cbl`). Tell `gaps` there too.
   - T0964's **OLC-096**: its R6 is a parse error, so lowering, the only place with this message, is not reached (`both.cbl` shows it with a bad `$IF`: "Could not parse", nothing on the COPY left). The program is refused, but the inner COPY has only "Recursive inclusion". Correct that row, or tell the left COPY in the parser too. OLC-039 and OLC-095 do get their message.
4. **Guess for the coder:** `GrammarParser` returns `preprocessing: Vec::new()` today. Say that the new `Problem` goes into that field as well as into `warnings`; the graph and the unit key read only the field.
**Holds:** every COPY I put inside a sentence is refused today (CALL USING, IF, EVALUATE, DISPLAY, MOVE, PERFORM, ON SIZE ERROR, dead code), and the search of the whole unit covers the other places of the grammar, nested units included. REPLACE before IDENTIFICATION DIVISION (today rc 0 and no output, `r0.cbl`) falls under it. Comments, literals, comment-entries and names are no such nodes. run, java, test and `check --for` all lower. The old words are in the two tests named. The indexer gets one line per file, as only one of the two parsers reads a file.
