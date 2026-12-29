---
id: T0992
title: Micro Focus - data names with # inside or a digit after it
short: MF：名字中间有 # 的数据项
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-join-t1002
branch:
depends: [T0974]
claims: [lexer, crates/cobaltite-grammars]
progress: 70
batch: 295
---

## Brief

a#c is only answered by the misleading message that the length of MSG is not known; #1st is not read as a name. Find whether Micro Focus allows them (rules for user-defined words, NATIONAL characters of IBM), then read them or refuse with a message which says so.

## Cases
design/cases/json-xml-names.tsv JXN-017 (a#c, a-1#c, 1#c, #a#c, a#1c; #move and #1st run; 'a#c' as text). JXN-014 to 016 (#1st, #12) came with T0974.

## Log
- 11:52 Review answered in the joined tree: comment entries and the text of NOTE are left out (test: AUTHOR and PROGRAM-ID with #); guide tells `a#` apart; the cut of IDENTIFIERLEN is told as the reason only between two names (build.rs, test in options.rs). Not compiled. Patch written anew.
- 11:40 In the joined tree /home/demo/Workspaces/koopa-rs-join-t1002; the common run is in T1002's Result.
- 11:32 Written, not compiled, not committed: ~/.cobaltite/patches/batch295/t0992-uncommitted.patch on batch294 (569d9b11d).
- 07:04 research done, commit 45f639019 in t0997-mf-research (worktree koopa-rs-t0997-mf-research). Not implemented.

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
