---
id: T0175
title: "UTF-8 sources in MF/IBM/GC: count columns in bytes (implementation of T0172)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.2
started: 2026-12-22 06:44
finished: 2026-12-22 08:25
actual_min: 45
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0175-utf8-bytes
branch: t0175-utf8-bytes
depends: [T0169]
claims: [crates/cobaltite-cobol/src/{util,program_area}.rs, crates/cobaltite-core dialect counts_bytes, apps/cobaltite-cli/src/format.rs, apps/cobaltite-cli/tests/{input,format}.rs, crates/cobaltite-parser/tests/issues.rs github_30, docs input.md formatter.md evidence.md compatibility.md]
evidence: [SC28-3117-01 p. 648, SC28-3118-01 pp. 201/205, VC 12 en qEqyn_rdUHZxTI1S~ofKyA, HRLHLHINTR01U008, glossary UlZubuEfG3a7MzmmzMWEYg, cobc 3.2 measurements]
commits: [f23c7bd61, 973ab5c0e, a169e74c2]
updated: 2026-12-22 08:30
---

## Brief

Implement the decision in tasks/done/T0172-utf8-byte-columns-mf-ibm.md (Result: brief, tests to write with pages, drafted evidence.md text; "PM decision"). Dialect::counts_bytes becomes true for MF/IBM/GC with UTF-8 too; T0169's refusals then cover split UTF-8 characters; formatter and LSP follow counts_bytes (T0168). Apply tasks/T0172-reference-registration.patch in the branch. Edge inputs to test up front: fixed and variable, 6|7, 7|8, 72|73, comment lines, continuation literals, copybooks, D lines, check vs run, formatter columns, LSP positions, github_30 under MF/IBM/GC. Compatibility cells MF ◐ with reason. Start after T0169 is merged (same files).

## Time
- 2026-12-22 06:44 → 07:20 runtime-engineer (36 min)
- 2026-12-22 08:17 → 08:25 runtime-engineer (8 min)
- 2026-12-22 08:29 → 08:30 runtime-engineer (1 min)

## Log
- 2026-12-22 06:44 runtime-engineer: started; read T0172 Result + PM decision; worktree at c6207c2c0

- 2026-12-22 07:05 runtime-engineer: f23c7bd61 reference registration (README hunk re-applied by hand after the T0169 row). Code: util::byte_encoding gives UTF-8 too (counts_bytes unchanged: MF/IBM/GC + Pro*COBOL); program_area per-dialect UTF-8 evidence (MF indirect; IBM SC28-3117-01 pp. 12/48/648; GC 72|73 keeps lead byte), UTF-8 unknown-bytes text, problems_but merges across/bytes with Pro*COBOL 'unicode'; compiler_directives refusal text named by file like AreaProblem. Tests written (input x3, format, lsp, github_30, util). EC2 round 1: check 0 warnings; cobol/grammars/issues ok; 4 failures fixed (layout case, LSP order, file-name prefix expectation). Found: Pro*COBOL line rules skip all copybook/INCLUDE lines (compiler_directives.rs replaced() early return), see Notes. Progress 55% (code+tests, round 2 running; docs open).

- 2026-12-22 07:12 runtime-engineer: EC2 round 2 (all green): check --workspace --tests 0 warnings; cli input 30/30, format 35/35, format_encoding 1/1; lsp 14+; semantics/interp/parser/backend/cobol/grammars 79 result lines, 1353 passed, 0 failed; COBALTITE_GOLDEN=full release golden 3/3 + NIST 4/4, no Skipped. Docs en/zh/ja written: input.md, formatter.md, compatibility.md (row: UTF-8 IBM ✔, GC ✔, MF ◐ with reason), evidence.md new section utf8-source-columns (T0172 record).
- 2026-12-22 07:19 runtime-engineer: EC2 box died about 07:13 during the next run (manual_pages + rest of cli); user decided not to start a new one. Per coordinator: work left UNCOMMITTED in the worktree (only f23c7bd61 reference registration committed); ec2.md line removed. Progress 85% (code, tests, docs done; last verification and commit open).
- LEFT TO RUN (then commit with trailer, state review): (1) `cargo check --locked --workspace --tests` (input.rs doc comment changed after round 2); (2) `cargo test --locked -p cobaltite-rules --test manual_pages` (docs cite SC28-3117-01 pp. 12/35/48/648, SC28-3118-01 pp. 201/205, SC27-8714-03 p. 353, qEqyn_rdUHZxTI1S~ofKyA, UlZubuEfG3a7MzmmzMWEYg, OBGYGeKWSP4ZyaeXvNcpBQ, HRLHLHINTR01U008; add test names if cited_pages_are_tested fails); (3) `cargo test --locked --no-fail-fast -p cobaltite-cli` all test binaries except golden/nist (only input/format/format_encoding run so far; other cli tests may hold UTF-8 fixed sources under MF/IBM/GC); golden full and NIST already green, NIST not needed again (coordinator).
- 2026-12-22 08:25 runtime-engineer: new box: check --workspace --tests 0 warnings; rules manual_pages 2/2 (cited_pages_are_tested ok); cli all 25 binaries except golden/nist: 190 passed, 0 failed. Committed 973ab5c0e. target/tmp and release removed; ec2.md line removed. State review. Progress 100% (brief done).
- 2026-12-22 08:28 reviewer: review of f23c7bd61+973ab5c0e (read-only, about 10 min). Code correct: every byte_encoding caller is gated by counts_bytes (format.rs:1165, util column_rule, program_area with_byte_columns), so no dialect/None and pure ASCII unchanged; edge tests present (6|7, 7|8, 72|73, D line, continued literal, comment line, VARIABLE, X'FF', copybook, check, github_30 MF/IBM/GC, formatter, LSP); LSP claim holds (offset_at uses position_in_line; area problems are text without a column; LSP has no area logic). FIX 1: compatibility.md (en/zh/ja) UTF-8 "IBM ✔" inflated: the IBM dialect is Enterprise COBOL z/OS 4.2-6.5 (dialect-versions.md:76, version table), whose sources are EBCDIC only (SC27-8714-03 p. 353, cited in input.md itself); SC28-3117-01 is COBOL for Linux on x86 1.2, not a version of the dialect -> ◐ with that reason (or add COBOL for Linux as an IBM version first). FIX 2: f23c7bd61 adds COBOL for Linux 1.2 manuals to reference/ without a row in the compatibility version tables (docs.md rule). Doubt (no fix asked): z/OS code transferred to UTF-8 counted in UTF-8 bytes, not EBCDIC bytes (é one byte in EBCDIC SBCS); PM-approved T0172 decision. Notes 1-5 already routed (T0176/T0177). Verdict: fix list (docs only, no code change).

- 2026-12-22 08:30 runtime-engineer: review fixes: compatibility.md en/zh/ja UTF-8 cell IBM ◐ with reason (z/OS EBCDIC only, SC27-8714-03 p. 353; direct evidence SC28-3117-01 p. 648 is COBOL for Linux, not a dialect version); note under the version table: COBOL for Linux 1.2 manuals are supporting evidence only. manual_pages 2/2. Commit a169e74c2. State review.
## Result
Done 2026-12-22 (review). Commits f23c7bd61, 973ab5c0e. Worktree C:/Users/lhttjdr/Workspace/koopa-rs-t0175-utf8-bytes, branch t0175-utf8-bytes.
- Committed: f23c7bd61 reference registration of T0172 (README rows, SHA256SUMS; files copied from main, gitignored).
- 973ab5c0e: util::byte_encoding returns "UTF-8" for a UTF-8 or unset encoding, so MF/IBM/GC (and Pro*COBOL on any host, as for Shift_JIS) count UTF-8 bytes in program area, parser column rule, backend, formatter; LSP needs nothing (character positions). program_area: UTF-8 evidence per dialect in the messages, UTF-8 text for unknown bytes, problems_but merges across/bytes with Pro*COBOL kind 'unicode' (one message). compiler_directives: Pro*COBOL refusal text named by file like AreaProblem (`<file>: line n:`). dialects.rs counts_bytes doc.
- Tests: input.rs utf8_columns_count_bytes (MF/IBM/GC é/あ/ASCII control, --encoding utf-8, RM vs MF/GC layout), utf8_characters_across_an_area_are_refused (6|7, 7|8, あ across both, 72|73, D line, continued literal, fits-by-bytes literal, comment line, VARIABLE, X'FF', copybook, check), pro_cobol_utf8_non_ascii_still_refused_once; pro_cobol_format_and_ireclen expectation for the file-named message; format.rs columns_are_bytes_of_utf8_where_the_dialect_counts_bytes; lsp server.rs definitions_after_utf8_characters_are_at_the_name; issues.rs github_30 for MF/IBM/GC; util source_columns_count_bytes_of_utf_8.
- Docs en/zh/ja: input.md, formatter.md, compatibility.md, evidence.md#utf8-source-columns.
- Tests: round 2 + final run all green (see Log). Open points for the PM in Notes.

## Notes for others
- T0175 → PM: (1) Pro*COBOL line rules (oracle.rs input_line_problems) are never applied to lines of copybooks or EXEC SQL INCLUDE members: compiler_directives.rs check_precompiler_line returns early on first.replaced(), which is set for every copybook token. Pro*COBOL does read INCLUDE members; a follow-up task should decide. So the copybook-name fix is reachable only for the main file today. (2) Pro*COBOL before 11.1 in UTF-8 still compares Koopa widths with bytes (oracle.rs:298 comment "in UTF-8 two for one of full width"), now stale for MF/IBM/GC hosts; refusal stays conservative. (3) Variable format: Cobaltite does not end the line at column 250 (cobc ignores text past byte 250), independent of UTF-8. (4) IBM: literals with multibyte characters cannot be continued (SC28-3117-01 p. 48) is not enforced. (5) Pro*COBOL on a non-byte host (ILE+PRO) now counts UTF-8 bytes too, following the existing rule for Shift_JIS; confirm.
- From T0169 review 06:36 (tasks/done/T0169-…md): in a copybook, the Pro*COBOL refusal shown by `check` starts "line n:" without the copybook file name; fix it here (same code path).
- 2026-12-22 PM: blocked: waiting for EC2. Decision on Note 5: ILE+Pro*COBOL counting UTF-8 bytes is right (Pro*COBOL counts bytes of the encoding, earlier user decision). Notes 1–2 → T0176, 3–4 → T0177.
- 2026-12-22 PM: docs fix a169e74c2 checked against review 08:28 (IBM ◐ with reason; COBOL for Linux 1.2 listed as supporting evidence only) → ready-to-merge.
