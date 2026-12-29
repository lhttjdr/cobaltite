---
id: T1103
title: Micro Focus - NOBWZSTAR is the default of Object COBOL 4.1 and Server Express 1.0 to 5.1; external names of a program must differ
short: MF：BWZSTAR 旧版本默认值
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-join-t1002
branch:
depends: [T1061]
claims: [crates/cobaltite-rules/directives/MF.toml (BWZSTAR), crates/cobaltite-rules/src/options, crates/cobaltite-semantics/src/build.rs (EXTERNAL)]
progress: 100
batch: 296
---

## Brief

BWZSTAR is on for every release here. HRCDRHCDIR1L and the pages of the older releases. HRLHLHPDF409: external names of a program must differ, checked only where IDENTIFIERLEN cuts.

## Cases
design/cases/calls.tsv CALLS-619 to 623; rules `default_of_bwz_star_by_release_hrcdrhcdir1l` (17 releases, each form); semantics `external_names_of_a_program_differ_hrlhlhpdf409` (AS, BY, literal = other name, letters, twice the same record, record and file, two programs, one in the other, GnuCOBOL not); interp `bwz_star_by_release`.

## Log
- 11:40 In the joined tree /home/demo/Workspaces/koopa-rs-join-t1002; the common run is in T1002's Result. CALLS-619 to 623 are CALLS-664 to 668 there; the refusal of T1002 for names which IDENTIFIERLEN makes the same is gone, this check tells it.
- 11:27 The page rhcdir1l of level 12 was fetched for Server Express 4.0, 4.0 SP2, 5.0 and 5.1 (now in reference/): "Default: BWZSTAR". So NOBWZSTAR is the default up to level 11 only, not up to 5.1 as the title says.
- 11:29 Written, not compiled, not committed. ~/.cobaltite/patches/batch295/t1103-uncommitted.patch on 13602f916 (alone), t1061-t1103-together.patch on 13602f916 (both, joined, conflicts resolved).

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 11:23 → 11:30 runtime-engineer (code only)

## Result
NOBWZSTAR up to level 11 by default; BWZSTAR refused up to Object COBOL 4.1 (needs EARLY-RELEASE). Two EXTERNAL entries of one Micro Focus program with one external name: error check.data.external-name.

To run: cargo check --locked --workspace --tests; COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump (hashes.tsv), then all of cobaltite-rules; cobaltite-semantics; cobaltite-interp micro_focus, micro_focus_dialects, names_in_source_encoding; cobaltite-cli call_cases, arithmetic_cases, graph, three_ways.

Affected: docs/using/numbers.md (last row of the table), docs/using/calls.md (Two EXTERNAL entries with one external name), en, zh, ja.

## Notes for others
- T1002 has a refusal of its own in ir lower.rs `external()` for names which IDENTIFIERLEN makes the same. With this check the error comes first from semantics. When both are joined: keep one (this one), and give its text the words on the cut.
- Only Micro Focus: other dialects not looked at (question for a task: what IBM and GnuCOBOL say of two EXTERNAL records of one name).

## Review 1 (PASS)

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
