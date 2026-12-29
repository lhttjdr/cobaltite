---
id: T0992
title: Micro Focus - data names with # inside or a digit after it
short: MF：名字中间有 # 的数据项
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-join-t1002
branch:
depends: [T0974]
claims: [lexer, crates/cobaltite-grammars]
progress: 100
batch: 296
---

## Brief

a#c is only answered by the misleading message that the length of MSG is not known; #1st is not read as a name. Find whether Micro Focus allows them (rules for user-defined words, NATIONAL characters of IBM), then read them or refuse with a message which says so.

## Cases
design/cases/json-xml-names.tsv JXN-017 (a#c, a-1#c, 1#c, #a#c, a#1c; #move and #1st run; 'a#c' as text). JXN-014 to 016 (#1st, #12) came with T0974.

## Log
- 11:46 Review answered in the joined tree: comment entries and the text of NOTE are left out (test: AUTHOR and PROGRAM-ID with #); guide tells `a#` apart; the cut of IDENTIFIERLEN is told as the reason only between two names (build.rs, test in options.rs). Not compiled. Patch written anew.
- 11:40 In the joined tree /home/demo/Workspaces/koopa-rs-join-t1002; the common run is in T1002's Result.
- 11:32 Written, not compiled, not committed: ~/.cobaltite/patches/batch295/t0992-uncommitted.patch on batch294 (569d9b11d).
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 06:56 → 07:04 manual-researcher (research, worktree koopa-rs-t0997-mf-research)
- 2026-12-29 11:31 → 11:32 runtime-engineer (code only)

## Result
#1st and #move already run in batch294 (T0974). Here: a # after the start is refused with one message of its own (check.names.number-sign), and what followed from reading a#c as two names is no longer told.

To run: cargo check --locked --workspace --tests; cobaltite-semantics; cobaltite-interp markup; cobaltite-rules design_cases, docs_contents, manual_pages; cobaltite-cli lint, check, graph. No grammar change, so no golden.

Affected: none ran before; the message is another one (docs/using/json-names.md, en, zh, ja).

Limit: `a#` followed by a space in a statement is still the general parse error at the #.

Research (docs/evidence/micro-focus.md#mf-hash-in-names):
- # at the start of a data name: valid (MAiFIN4xY6iPJGWv~M5oZA; JSON/XML pages of T0974). Since: Visual COBOL (GUID-FA7E8BDD of 3.0 per the search engine); no older book has it.
- # inside (a#c): not valid (HRLHLHCLANU002, HRLHLHCLANU005): refuse with a message which says so. #1st: valid by two rules (1st is a name, # can stand before it); no page shows it.
- NATIONAL and NSYMBOL do not change names. IBM: @ # $ not in data names either.
- Tests: 01 #move, 01 #1st, a#c refused with its message.

## Notes for others

## Decisions (pm, 2026-12-29 07:05)
#1st is read as a name (two rules of the book); a#c is refused with a message of its own which names HRLHLHCLANU002.

## Review 1 (RETURN)

Joined tree /home/demo/Workspaces/koopa-rs-join-t1002, by reading. The new code was not run; "old binary" is the main checkout's target/debug/cobaltite.

**T0992: RETURN** (one point, small)
- crates/cobaltite-semantics/src/number_signs.rs:17-21: `is_other` does not leave out comment entries (`commentEntry`, `commentEntryAfterProgramName`). Their words are ordinary tokens in the tree (seen with `parse`): program text, not tagged as comment. `lower_as` (crates/cobaltite-ir/src/lower.rs:325) then refuses the whole program.
  - Fails: `PROGRAM-ID. T.` / `AUTHOR. J#SMITH, TICKET#42.` / `DISPLAY "OK"`. The old binary prints OK. By the new code it stops with "J#SMITH is no name". INSTALLATION, SECURITY and the like go the same way, and so does `PROGRAM-ID. T. a#1 comment.`, which also ran.
  - Page: HRLHLHPDFX01 (ED 2.1 en), "The comment-entry can be any combination of the characters from the computer's character set".
  - Fix: add both nodes to `is_other`, with a test that runs AUTHOR and the comment after PROGRAM-ID.
- Your question, `a#` with a space: not misleading enough to hold up. The old binary says `not understood: #` at the exact column and runs nothing. With it comes `A is not defined` in a statement, or `the length of A is not known` in an entry; these only follow from the first.
- Note: docs/using/json-names.md:25 (zh and ja too) says every `#` not at the start now gets "A#C is no name". That does not hold for `a#`. Say "between two characters of a name", and that `a#` gives `not understood: #`.

**T1103: PASS**
- The default and the refusal of BWZSTAR by level are tested by release in options.rs, and in all three ways by CALLS-664 to 666. Two EXTERNAL entries: CALLS-667 and 668, and semantics tests/options.rs. numbers.md and calls.md tell who is affected, old, new and remedy, in en, zh and ja.
- Note, crates/cobaltite-semantics/src/build.rs:411-415: the reason "as IDENTIFIERLEN cuts their names" depends only on whether the second name was cut.
  - If both entries have `AS "SHARED"` and the second name is a cut one, the reason given is wrong. The refusal itself is right.
  - If only the first name was cut, the reason is missing.
  - Fix: give the reason only when neither entry has a literal and either name was cut.

**T1002, corrections: PASS**
- UDI080 now also holds between sources (`check_classes`, crates/cobaltite-ir/src/objects.rs:290). `run` reaches it through `lowered_together`, Java at lib.rs:346. I did not follow `compile` to its call; the mdv-187 cases with `given SUB.cbl` have to show it.
- It is tested at refuse, measured and unguaranteed, with one file and with two. A program with AS no longer counts as cut.

**T1061, corrections: PASS**
- The index uses the called name for entries and owners, and the project test covers path, callees, callers and table.
- The Java class name (`S.java` becomes `Other.java`) is told in three languages with a tested example. The case numbers CALLS-660 to 668 have no duplicates.

**Your question, PICTURE on a group:** yes, it is told. docs/using/numbers.md:268, zh and ja :270, gives an example, old, new, "for every dialect" and the remedy. Tested by CALLS-663 (three ways) and semantics tests/options.rs:379.

**Compile errors:** none found by reading. I checked the new `Program` and `Lowerer` fields and their only literals, the derives, imports, visibility, the borrows in `external_names_differ` and `number_signs::check`, and the `Error::refused` signature. This does not replace `cargo check --tests`.

**Proposed line for cases.md:** "A check that walks all tokens of a program: comment entries (AUTHOR and the others, the text after PROGRAM-ID), embedded languages, pictures, literals and COPY/REPLACE text each need a valid look-alike that still runs."

I once ran `git add -N .` in this worktree. Everything was already staged, no file is left as intent-to-add, and I edited nothing.

## Review 2 (PASS)

**T1033: PASS. T0992 corrections: PASS. T1068: RETURN, two small points.**
None of the three trees has been compiled or run. I read the diffs and made small trials with the old `cobaltite` binary (T1033's grammar loaded with `--grammars`) and with cobc 3.2.

**T1068: RETURN** (/home/demo/Workspaces/koopa-rs-t1068-invalid-forms)

1. **`TRAILING ==:TAG:==` no longer replaces in RM, ACU, ISO and FUJITSU, and nothing tells it.**
   - Place: crates/cobaltite-parser/src/preprocessing/replacing.rs:845 (`ReplaceTrailing`). It reads one text-word, now only `:`, and `rest_of_word` adds text only after a hyphen, so `:TAG:` never matches. `ReplaceLeading` (line 758) collects several text-words and still matches.
   - Program: `REPLACE TRAILING ==:TAG:== BY ==AB==.`, `01 WS-:TAG: PIC X VALUE "t".`, `DISPLAY WS-AB`. The old binary shows `t` with `--dialect RM`. ACU, ISO and FUJITSU also replace it, tried with `--rules MF`.
   - By reading, the new code leaves `WS-:TAG:` in the text. The old binary, given that text, says only "WS-AB is not defined", which does not name the cause.
   - The table in docs/dialects/compatibility/execution.md:265 names only GnuCOBOL, IBM and Micro Focus as changed. The task file says the other dialects have no such rule.
   - Correct it either way: let `ReplaceTrailing` match several text-words as `ReplaceLeading` does, or refuse both for these dialects with a source and put them in the table. Add an RM test for LEADING and TRAILING; there is none now.

2. **The guide contradicts itself about `:TAG:`.** docs/dialects/compatibility/execution.md:250-254 still says "it is part of the word". The paragraph right after it says a colon is a text-word of its own. zh and ja say the same, both at line 197. Correct all three.

**Your question about the common `:TAG:` forms: same result in every dialect, by reading.**
- `==:TAG:==` and `==TAG==` against `:TAG:-X`, `WS-:TAG:`, `WS-:TAG:-X` and `:TAG:_X` replace as before. Empty text after BY and `:N1-T:` do too. cobc gives the same for the forms I ran; I did not run `:N1-T:`.
- What changes is `==:TAG==`, `==TAG:==`, `==:==`, and LEADING or TRAILING with colons. The guide tells these except for point 1.
- Refusing `LEADING ==:TAG:==` is right for MF (HRLHLHCOMP02: one text-word), IBM 6.5 and GC (cobc: syntax error).
- My two earlier points are answered: `_` for GC and IBM has tests and docs, and `check` takes odd hexadecimal digits as `run` does (LIT-031).
- Note: `==:TAG:==` now also matches `: TAG :` with spaces, as in cobc. No row shows it.
- I read the replacing part, its callers, the `check` change and the related docs and rows. I did not read the rest of the 13,896-line patch again.

**T1033: PASS** (/home/demo/Workspaces/koopa-rs-t1033-setter)
- **Old programs:** 900 COBOL files give the same `batch` results with the old and the new grammar, for MF, IBM and GC.
- **SETTER:** after a GETTER with its own PROCEDURE DIVISION it now parses, with and without the last period.
- **Colons with subscripts:** `TT(1)::E(2)` and `G::E(1 2)` now parse in all the statements you listed, and `E(1 2)` parses as before.
- **Versions:** the test has 13 forms taken at level 23 and refused at 22 (MINrWe_o30Xc_kMAiR6GUg).
- **run, compiled, Java:** equal by reading, as all three use the same IR.
- **Notes:**
  - That level test has no ADD CORR, ALLOCATE or FREE.
  - `check` without `--for run` does not look at the type of such an operand in COMPUTE and INSPECT TALLYING; the author says so.
  - The diagram overview may need regenerating.

**T0992 corrections: PASS** (/home/demo/Workspaces/koopa-rs-join-t1002)
- Comment entries, NOTE and picture strings are left out of the `#` rule. The guides tell `a#` apart in en, zh and ja. The IDENTIFIERLEN reason is given only where the cut makes the difference, with six tests.
- Note: NOTE has no test of its own; for MF, `run` refuses the statement anyway.

**Proposed line for cases.md:** "A change of how text-words are split: try matching, LEADING and TRAILING each, in a dialect without an operand rule too (RM)."
