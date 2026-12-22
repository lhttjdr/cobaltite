---
id: T0240
title: "MF:3.2 as a version: the 3.2 (MPE5.0) word table plus TYPEDEF, and 3.2 defaults (MF(10), lock mode 2)"
owner: grammar-engineer
priority: high (MF 3.2J downstream, user 2026-12-23)
size: M
estimate_h: 1.0
actual_min: 15
progress: 100
started: 2026-12-23 02:13
finished: 2026-12-23 02:33
state: merged
worktree: ../koopa-rs-t0240-mf-3-2-version
branch: t0240-mf-3-2-version
depends: [T0238]
claims: [crates/cobaltite-grammars/src/dialects.rs (MF versions, word tables), crates/cobaltite-rules MF version defaults, docs/dialect-versions.md (3.2 rows), apps/cobaltite-lsp/src/words.rs (one list line)]
evidence: [tasks/T0238-mf-3-2j-research.md Result (gap 3); docs/dialect-versions.md#cobol-32-and-32j and docs/evidence.md#mf-cobol-32j on branch t0238-mf-3-2j-research]
commits: [f3d668eea]
updated: 2026-12-23 02:33
---

## Brief

Level 10 now takes the Object COBOL 4.1 table, which differs from 3.2's (MPE5.0 table in the HP reprint). Add MF:3.2 as a version with the MPE5.0 table plus TYPEDEF (changes.1), decide COMP-6, MODIFIED and INVOKED from the pages, and the 3.2 defaults (MF(10), lock mode 2) with page IDs. Branched from t0238-mf-3-2j-research (its docs). Tests; docs en/zh/ja; compatibility version table.

## Time

- 2026-12-23 02:13 → 02:21 grammar-engineer (8 min)
- 2026-12-23 02:22 → 02:26 reviewer (4 min, pre-review)
- 2026-12-23 02:25 → 02:28 grammar-engineer (3 min)
- 2026-12-23 02:29 → 02:33 grammar-engineer (4 min)

## Log

- 2026-12-23 pm: created from T0238 gaps; dispatched (box down: write uncommitted, pre-review, test in the next round).

- 2026-12-23 02:13 grammar-engineer: started; reading T0238 Result, dialects.rs, MF rules.
- 2026-12-23 02:21 grammar-engineer (two earlier lines had guessed times 02:35/02:36; corrected to the clock): evidence settled from the pages: MPE5.0 Appendix D (language-reference-81..83) has an 11th column "ER" (early release: AS, COMP-6, COMPUTATIONAL-6, TYPEDEF and the OO words) plus INVOKED MFER, SELFCLASS MFOO; changes.1 "COMPATIBILITY ISSUES IN RELEASE V3.2": MF(10) default, TYPEDEF REPEATED OMITTED new at MF(10), MFOO reserves 14 words (incl. INVOKED, not AS/CLASS-OBJECT); changes.1 V3.0: COMP-6 needs directives COMP-6 and ADDRSV(COMP-6). Decision: MF:3.2 = words/mf/3.2.txt = MPE5.0 + TYPEDEF 10 + 14 OO words; MODIFIED, COMP-6, AS not reserved. lock_mode 2: runtime takes any lock_mode and it changes nothing the run gives (configuration.rs OTHERS, HRRTRHRTCF0C) -> documented only.
- 2026-12-23 02:21 grammar-engineer: T0238 review nit done (zh dialect-versions byte-order bullet, no space before “). Added apps/cobaltite-lsp/src/words.rs one LISTS line for mf/3.2.txt (outside claims; its test requires every words file to be listed; no running task claims cobaltite-lsp).
- 2026-12-23 02:21 grammar-engineer: code, test, docs written, uncommitted (box down). Dialect count now 62 (detect.rs asserts < 64: 1 slot left). progress 85 (all written; EC2 run and commit left).

- 2026-12-23 02:26 reviewer (pre-review, read-only): verdict pass with one doc change. Word table: 3.2.txt = MPE5.0 + TYPEDEF 10 + 13 ER->OO + INVOKED MFER->OO; checked against language-reference-81..83 (all 19 ER/MFER/MFOO/MF10 entries, plus ACQUIRE ADDRESS ERASE FORMAT LOWER NCHAR OVERLINE RIGHT-JUSTIFY) and changes.1 V3.2 (14 MFOO words, TYPEDEF REPEATED OMITTED; OMITTED is in MF-ANS74/85 so reserved anyway) and V3.0 (COMP-6 + ADDRSV); AS, CLASS-OBJECT, MODIFIED absent/ER as stated. Wiring: from_name("MF:3.2") via all_versions; level 10 via MICRO_FOCUS_PRODUCTS; micro_focus_table arm; has_predefined position 9 < 9.0 (none, right); detect.rs 62 < 64; MF"9" outside -> level 9 of the 3.2 table; no code keyed on "OC4.1" outside dialects.rs/files.rs. Existing span() asserts that now include 3.2 (FORMAT, AUTO, FIXED, NAME, TRANSACTION, NCHAR, *-JUSTIFY, SELFCLASS) hold by the table. New test placement does not steal #[test]; helpers/types match existing uses. lock_mode=2 already tested in runtime configuration.rs:742-803. No vendor comparison.
- 2026-12-23 02:26 reviewer: change needed: docs/compatibility-notes.md#note-5 (en/zh/ja), which footnote 5 links as "Details", still lists the tables without Appendix D-for-3.2 and has no "At 10" bullet under "Products of one level whose tables differ" (3.2 vs Object COBOL 4.1: MODIFIED, COMP-6/COMPUTATIONAL-6, AS, CLASS-OBJECT with MF-OO, TYPEDEF same). Doubts (not blocking): MF:3.2 run uses the OC4.1 file-name mapping without a 3.2 page (T0243 owns it); COMP-6 usage at MF:3.2 without the COMP-6 directive is not refused (changes.1 V3.0 says it needs COMP-6 + ADDRSV) - out of scope of a word table, could be a note; LSP LISTS line not in alphabetical place (test sorts, harmless).

- 2026-12-23 02:28 grammar-engineer: pre-review changes done. (1) compatibility-notes.md#note-5 en/zh/ja: 3.2 table in "The tables", "At 10" bullet. (2) COMP-6: 3.2.txt now also has AS, COMP-6, COMPUTATIONAL-6 marked ER (Appendix D column); dialects.rs check(): for MF tables with ER words, a keyword marked ER and not reserved (no ADDRSV) is objected to in strict mode ("... is early release, reserved only with ADDRSV."), same mechanism as words dropped by NOMF/MF"n" (HRLHLHNOTN); also applies to INVOKED ER of MPE5.0 at levels 1-9. Test: COMP-6/COMPUTATIONAL-6 USAGE reported at MF:3.2, not with $SET ADDRSV"COMP-6", not at MF:OC4.1 (in micro_focus_3_2_changes_1_and_mpe_appendix_d). Docs dialect-versions en/zh/ja updated. Strict mode only: a non-strict run still takes COMP-6. Untested (box down).

- 2026-12-23 02:32 grammar-engineer: EC2: cargo check --locked --workspace --tests: 0 warnings, 0 errors. cargo test -p cobaltite-parser (all targets) green incl. dialects 126/126; -p cobaltite-grammars -p cobaltite-rules -p cobaltite-lsp green (19 binaries, manual_pages included). Golden full running.

- 2026-12-23 02:33 grammar-engineer: golden full (COBALTITE_GOLDEN=full, release) 3/3 passed, no FAILED/panic. Committed f3d668eea on t0240-mf-3-2-version (on 848d97602). target/tmp and target/release removed; box left up.

- 2026-12-23 02:43 integrator: batch 208 (merge-208 = main ff715a555 + f3d668eea + ea06577e5 + 907e7ee1c) red, main untouched; evidence.md en/zh/ja conflict resolved (both sections kept). Not from this task: failures from T0239 and T0241.

- 2026-12-23 02:49 integrator: batch 208 rerun (with e571f9b81, 35196ea36) green: check 0 warnings, 213 binaries 2697 passed 0 failed, golden full 3/3, NIST Java 380/383/382 0 different, compiled 392/403/403; overview unchanged; main fast-forwarded to d007f8ec3 and pushed.

## Result

Commit f3d668eea on t0240-mf-3-2-version (on top of 848d97602, kept). Tests on EC2: check --tests 0 warnings; -p cobaltite-parser all green (dialects 126/126); -p cobaltite-grammars -p cobaltite-rules -p cobaltite-lsp green (manual_pages incl.); golden full 3/3.

- `crates/cobaltite-grammars/words/mf/3.2.txt` (new): MPE5.0 + `TYPEDEF 10` + 14 MFOO words (INVOKED ER -> OO).
- `crates/cobaltite-grammars/src/dialects.rs`: version "3.2" in the MF list (before OC4.1), MF_VERSIONS entry "COBOL 3.2" with the reasons, table lookup. `MF:10` stays OC4.1.
- `crates/cobaltite-rules/src/lib.rs`: MICRO_FOCUS_PRODUCTS ("3.2", 10).
- `apps/cobaltite-lsp/src/words.rs`: LISTS line for mf/3.2.txt.
- `crates/cobaltite-parser/tests/dialects.rs`: new `micro_focus_3_2_changes_1_and_mpe_appendix_d`; `micro_focus_versions_of_reserved_words` gets 3.2 in the names and 3.2 in SELF/METHOD (MFOO) and REPEATED spans.
- Docs en/zh/ja: dialect-versions.md (intro sentence, tables list, new paragraph #mf-3-2-version, tests line; zh nit), compatibility.md (new MF:3.2 row, footnotes 5 and 6), evidence.md (what the pages leave open: ER column heading, TYPEDEF/INVOKED by changes.1, file-name mapping of 3.2 not documented).

- After pre-review: compatibility-notes.md#note-5 en/zh/ja; 3.2.txt has AS, COMP-6, COMPUTATIONAL-6 as `ER`; dialects.rs `early_release`/`has_early_release` and the strict-mode objection to ER keywords without ADDRSV; test cases for USAGE COMP-6 at MF:3.2.

EC2 commands (worktree t0240-mf-3-2-version), then commit:
1. `cargo check --locked --workspace --tests` (no new warnings)
2. `cargo test --locked --no-fail-fast -p cobaltite-parser --test dialects`
3. `cargo test --locked --no-fail-fast -p cobaltite-grammars -p cobaltite-rules`
4. `cargo test --locked --no-fail-fast -p cobaltite-lsp` (LISTS completeness test)
5. `cargo test --locked -p cobaltite-rules --test manual_pages`
6. `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden` (a word table was added; default MF unchanged, so no golden change expected)

Not run: semantics/interp/NIST (no grammar change; left to the batch).

## Notes for others

- 2026-12-23 02:21 grammar-engineer → PM / runtime owner: `MappingVersion::of("3.2")` (crates/cobaltite-runtime/src/files.rs) falls to level 10 = Object COBOL 4.1's file-name mapping procedure. No 3.2 page describes it (changes.1 points to the COBOL System Reference, not found). Decide whether MF:3.2 should keep that or refuse; recorded in docs/evidence.md#mf-cobol-32j.
- 2026-12-23 02:21 grammar-engineer → PM: detect.rs asserts fewer than 64 dialect versions; with MF:3.2 there are 62.
- 2026-12-23 pm: file-name mapping for 3.2 split to T0243 (research first). Note: detect.rs allows <64 dialect versions, now 62. Pre-review dispatched.
- 2026-12-23 pm: f3d668eea verified (on 848d97602); ready-to-merge, batch 208.
