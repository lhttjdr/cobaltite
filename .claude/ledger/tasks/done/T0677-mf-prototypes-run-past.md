---
id: T0677
title: Micro Focus - call prototypes (IS EXTERNAL): run a source that holds them (piece A)
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
depends: [T0595, T0661]
started: 2026-12-26 17:31
actual_min: 29
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes
branch: t0677-prototypes
commits: [27fbc5d67]
updated: 2026-12-26 19:00
---

## Brief

Piece A: a source with prototypes runs; a CALL that would take anything from the prototype (convention, BY phrase, RETURNING, checks) is refused before the run until T0678 and T0679. Brings the evidence text and the fetched pages into the repo. IS PROTOTYPE below level 12 is refused by the grammar's level check.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-26 17:31 → 2026-12-26 17:47 runtime-engineer (16 min)
- 2026-12-26 18:18 → 2026-12-26 18:29 runtime-engineer (2 min)
- 2026-12-26 18:29 → 2026-12-26 18:31 runtime-engineer (2 min)
- 2026-12-26 18:37 → 2026-12-26 19:00 runtime-engineer (9 min)

## Log

- 2026-12-26 12:42 pm: created from the split of T0657.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 17:31 runtime-engineer: started; read the ledger and the Result of T0657.
- 2026-12-26 18:12 runtime-engineer: code written: prototypes left out of lowering (ir/lower.rs, ir/prototypes.rs), run ids and coverage, sql, Java (nest.rs, lib.rs); grammar: IS PROTOTYPE from level 12; UCA033 and UCA037.
- 2026-12-26 18:12 runtime-engineer: reference: 26 pages of pending-reference/T0657 (5 HHCLCHCALL, 21 COBCH) copied to reference/ of the main checkout (ignored by git), README row, SHA256SUMS and sources.tsv updated.
- 2026-12-26 18:12 runtime-engineer: evidence: web search completed with Chinese queries and the Wayback Machine; nothing on the open points; section mf-prototypes-t0657 in en, zh, ja.
- 2026-12-26 18:12 runtime-engineer: tests of UCA017 in interp, java and cli changed: at unguaranteed the program after the prototype now runs.
- 2026-12-26 18:12 runtime-engineer: self-check done by reading twice; found and fixed two wrong calls in the new test file. Worktree `C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes`, uncommitted; diff with new files (T0677 to T0679 together): `C:/Users/lhttjdr/.cobaltite/patches/T0677.patch`. Nothing was compiled or run.
- 2026-12-26 18:12 runtime-engineer: state blocked: needs EC2 (box off, start not approved). progress 80% = code, tests and docs written; compile, test runs and fixes left.
- 2026-12-26 18:12 runtime-engineer: the three tasks were worked on together from 17:31 to 18:12 (41 min in all); the split between them is an estimate, not measured.
- 2026-12-26 18:29 runtime-engineer: review finding 3 done: 409 points, `UCA` 16 in unspecified-behaviour.md (en, zh, ja), counted in the toml files of this branch. Patch written again (one diff for T0677 to T0679), matches the worktree. Nothing was compiled or run.
- 2026-12-26 18:29 runtime-engineer: state blocked: needs EC2. The three tasks took 11 min together from 18:18; the split is an estimate.
- 2026-12-26 18:30 runtime-engineer: docs rule "Conclusions only" applied to the changed paragraphs of all three tasks (en, zh, ja, inventory): no task ids, no history; anchor `mf-prototypes` in place of `mf-prototypes-t0657`, also in calls.toml. Patch refreshed, matches the worktree. Nothing was compiled or run.
- 2026-12-26 18:31 runtime-engineer: the rows UCA030 to UCA037 of docs/unspecified-inventory.tsv, which my update of the line numbers at 18:29 had overwritten with lines of the source, are restored (6 columns each). Patch refreshed again.
- 2026-12-26 19:00 runtime-engineer: EC2: check of the workspace 0 warnings; rules, semantics, interp, and cli compile and unspecified: 91 results, 1940 passed, 0 failed; parser dialects, diagrams, issues, java micro_focus, cli coverage passed; golden full 971 files, 0 differ; diagram overview unchanged. Changed beyond the reviewed patch: enum Point in semantics/prototypes.rs (decide with the code written out, as the registry test asks), PROTOSIZE a program of its own in call-prototypes-mf.cbl, platform for the P64 test, new test arguments_of_a_copybook. Committed 27fbc5d67. 23 min for the three, split evenly. Left: merge of T0663.
- 2026-12-26 19:03 runtime-engineer: pm: the author of T0663 merges against 27fbc5d67; that merge is not part of this task any more.

## Result

A source with call or program prototypes runs, compiles and is translated to Java; prototypes are never executed (HRLHLHPDF601); only prototypes: refused. IS PROTOTYPE is taken from level 12. As B and C are written, no interim refusal was written.

Worktree `C:/Users/lhttjdr/Workspace/koopa-rs-t0677-prototypes`, uncommitted; diff with new files (T0677 to T0679 together): `C:/Users/lhttjdr/.cobaltite/patches/T0677.patch`. Committed as 27fbc5d67; tests in the log of 2026-12-26 19:00.

To run on EC2, first `cargo check --locked --workspace --tests` (warnings), then:

- `cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects --test diagrams --test issues`
- `COBALTITE_GOLDEN=full cargo test --release --locked -p cobaltite-cli --test golden` (grammar change)
- `cargo test --locked --no-fail-fast -p cobaltite-semantics -p cobaltite-interp`
- `cargo test --locked -p cobaltite-interp --test micro_focus_prototypes -- a_prototype_is_never_run errors_in_a_prototype uca033 uca037`
- `cargo test --locked -p cobaltite-interp --test micro_focus uca017`, `--test micro_focus_conventions`
- `cargo test --locked -p cobaltite-java --test micro_focus`
- `cargo test --locked -p cobaltite-cli --test unspecified --test coverage`
- `cargo test --locked -p cobaltite-rules --test unspecified --test manual_pages`
- diagram overview: `COBALTITE_WRITE_OVERVIEW=1 cargo test -p cobaltite-parser --test diagrams syntax_diagram_overview`; commit the pages if they change

## Notes for others

- T0663: functions touched on the call paths: IR `Lowerer::call`, visibility of `argument`, `copied`, `number_to_pass`, `conventions_of` moved to cobaltite-semantics, text of `check_returned_item`; Java `translate_into` and `nest::programs`. Second round: IR `copied` split into `copied` and `copies_parameter`; interp `copies_omitted` and llvm `operation` also skip the STRING into such a copy.
- T0689: in cobaltite-rules only `unspecified/calls.toml` (UCA030 to UCA037 appended).
- A prototype and the program of the same name in one file: the graph id of the program becomes `NAME~2`.
- Lint rules run over prototypes too: possible false unused-data remarks. Not checked.

## Review

2026-12-26 reviewer, T0677 to T0679 together. Read only (uncommitted diff on bcccd3e02), nothing compiled or run. T0677: PASS but for finding 3. T0678: RETURN (findings 1, 2, 4). T0679: RETURN (finding 4, its EBCDIC and size refusals).

Confirmed by reading:

1. A group after RETURNING is always a mismatch: crates/cobaltite-semantics/src/prototypes.rs:700-712. `returning` accepts only `is_same`, which is false for every group (line 883), so the last arm reports UCA030.
   - Scenario: the prototype has `01 L. 05 L1 PIC 9(4) COMP-5. 05 L2 PIC XX.` with `RETURNING L`, and the CALL has `RETURNING R`, where R is described the same, or both are `USAGE` of one group TYPEDEF. HRLHLHDPF602 asks for the same data definition, which this is; refused by default as "is not described as L".
   - Groups after RETURNING are taken without a prototype (`check_nonnumeric`, crates/cobaltite-ir/src/calls.rs:723; micro_focus_conventions.rs, GUID-96D1FF11). Compare the groups, or say "not supported", not mismatch. No test has a group there.
2. An alphanumeric argument of variable length is refused at every level, also where it surely is long enough: prototypes.rs:745-748 gives no size, and 622-627 then says "not known before the run".
   - Scenario A: `CALL 'PRINTF' USING MSG(1:LEN)` for `PIC X DELIMITED`, the form which HRLHLHEXAM02 recommends for C strings. A part has at least 1 byte, so it fits.
   - Scenario B: a record with OCCURS DEPENDING ON whose fixed part alone is longer than the parameter.
   - Both are valid by HRLHLHDPF602 ("at least as long"). Compare the least length (1 for a computed part, the minimum of the table for ODO), and refuse only when that is too short. The existing test of `C2(1:K)` for PIC XX stays right.
3. The count of points is not updated: docs/unspecified-behaviour.md:5, and zh and ja. It says 401 and `UCA` 8; with these it is 409 and 16 (counted in the toml files). T0663 changes the same line.
4. Refusals without a test at their place (testing.md):
   - prototypes.rs:489, a prototype with something not followed (OPTIONAL in the header, CONSTANT in ENTRY);
   - prototypes.rs:496, COPY among the arguments;
   - prototypes.rs:587 and 696, an unknown description of the parameter or of the item of RETURNING;
   - crates/cobaltite-ir/src/prototypes.rs:89, DELIMITED with EBCDIC;
   - crates/cobaltite-ir/src/prototypes.rs:155, a binary item or parameter larger than an address (PIC X(8) COMP-5 with addresses of 4 bytes).
   Where no program reaches one, remove it or make it an internal error.

Doubts:

5. UCA032 refuses two prototypes which are the same (the test uses the same text twice), while UCA031 leaves equal ones alone because "nothing depends on it". A copybook copied twice is then refused. Ask only if the signatures differ?
6. A numeric literal from 128 to 255 for a 1-byte unsigned parameter BY VALUE, or from 32768 for 2 bytes, is refused ("does not fit"), as with SIZE. HRLHLHPDF804 calls the item signed, so it is defensible, but the parameter can hold the value. Already in the notes of T0679; needs a follow-up task.
7. A DELIMITED argument which is an omitted formal parameter ends the run, while HRLHLHPDF60L rule 1c passes it on as omitted. In the notes of T0679, but neither in the docs nor in a test.

Asked, and found right:

- Sources without prototypes: `prototyped` is empty, so `Lowerer::call`, the arguments and the data flow take the old paths; the indexes, `not_first` and the parent numbers are the same. The only change is the grammar: IS PROTOTYPE below level 12, tested in dialects.rs.
- Allowed by the pages and not refused: ANY, REPEATED (0 to infinite, and ranges), OMITTED BY REFERENCE, groups for alphanumeric parameters, literals BY VALUE, RELAXED sizes and usages, TYPEDEFs. Fewer arguments are an error by HRLHLHDPF602. OPTIONAL is refused as not supported (finding 4).
- Values: the binary copy takes the whole bytes, cuts to the low ones, keeps the sign, and has the usage of the parameter; the order of the bytes is turned by `by_value` as before. BY VALUE, BY CONTENT and DELIMITED are copies, so changes do not come back; BY REFERENCE is the item itself. The copy of DELIMITED is one byte longer, and TRIM of spaces gives an empty text, so x"00" is first.
- Compiled programs use the same IR; Java refuses both copies before translating.
- UCA030 to UCA037 are each reached at the default, `measured` and `unguaranteed` in micro_focus_prototypes.rs; `UCA036` also for a literal.
- Compile errors: none found by reading, Rust and .kg; no .java file is changed. Docs in en, zh and ja with the version table; no vendor compiler compared, no Cargo.toml change, no `#[test]` taken.

2026-12-26 reviewer, second round (findings 1 to 7 and their fixes; read only, nothing compiled or run). T0677, T0678, T0679: PASS, provided the related tests pass on EC2.

- 1, 2, 4, 5 and 7 are fixed, each with a test at its place; 3 is fixed in en, zh and ja (409, `UCA` 16); 6 is T0716. No compile error found by reading.
- Omitted parameter to DELIMITED: interpreter and LLVM both skip the Move and the STRING into the copy but not the first x"00", so UCA036 is not asked, and the argument is passed as omitted.
- For T0736, not blocking: crates/cobaltite-semantics/src/prototypes.rs:865-876 (`length_of_part`) takes only digits as a known length. With `78 LEN VALUE 5`, `C6(1:LEN)` for PIC X(5) is refused as "not known before the run", though it is known and long enough.
- For T0736, already in its brief: no test has a COPY among the arguments which was read, now accepted (prototypes.rs:512); a part of a DBCS item counts characters.

2026-12-26 reviewer, final: commit 27fbc5d67 against the patch of 18:31. T0677, T0678, T0679: PASS. Same behaviour with `enum Point`; the test of a COPY which was read is now there, so T0736 keeps only the DBCS part and the length by a constant (`length_of_part`).
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
