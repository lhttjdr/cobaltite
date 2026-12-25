---
id: T0262
title: "CICS/DLI names strict, BMS 71-byte cut bug, mapset encoding, SQL RAW/ROWID as bytes; cobsql $SET lines"
owner: procobol-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 1.6
actual_min: 33
progress: 100
state: merged
worktree: ../koopa-rs-t0262-description-names
branch: t0262-description-names
depends: [T0258, T0252]
claims: [crates/cobaltite-description/src/cics, dli, sql.rs (RAW/ROWID), crates/cobaltite-rules/src/cobsql.rs, "added: description Cargo.toml + Cargo.lock (cobaltite-core dep), interp/native src/cics.rs (one trait method), project lib.rs (one call), rules tests/cobsql.rs, interp tests dli.rs + 2 new files, cli tests/compile/cics-names-shift-jis-mf.*"]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md, HRLHLHPDF902, HRLHLHPDF804, dfhp3cf, BMSCH1083W, dfhp4_webparseurl, HHBUCHCOMP08, Pro*COBOL G 10.2 4-6 4-7]
commits: [bf1938246]
updated: 2026-12-23 06:47
---

## Brief

Part K-M of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item K-M). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time
- 2026-12-23 06:14 → 06:47 procobol-engineer (33 min)

## Log

- 2026-12-23 pm: created from the T0257 audit.
- 2026-12-23 06:14 procobol-engineer: started; reading sites K-M.
- 2026-12-23 06:28 code done for K (cics name_in, web URL/MEDIATYPE, bms bytes parser + mapset encoding), L (dli name_text, ASCII description names, CHNG refusal; sql RAW/ROWID), M (cobsql leading_sets/of_source_in). check of touched crates: 0 warnings.
- 2026-12-23 06:40 tests: description lib 28/28, project 37/37, rules cobsql 16/16 + manual_pages 2/2, interp cics 61, cics_options, cics_names_in_source_encoding 5/5, dli 21/21, sql 126/126, sql_raw_and_rowid_bytes 2/2, cobsql, run_time_names 8/8 all green; check --workspace --tests 0 warnings. One fix in between: screen trace showed SJIS trail bytes as `{ \` -> Screen::shown now takes the encoding.
- 2026-12-23 06:46 cli compile (native vs run) incl. new cics-names-shift-jis-mf: 1/1 passed, not skipped (--nocapture, no "Skipped"). Commit bf1938246. progress 100 (all K-M sites done, tests+docs).

## Result

Done (commit bf1938246, branch t0262-description-names):
- K: `cics::exec::Executes::source_encoding()` (interp: program's `source_encoding`; native: `meta.source_encoding`); `name_in` decodes strictly ("not supported: PROGRAM of EXEC CICS LINK: bytes X'81FD' at offset 0 are no character of Shift_JIS, ..."). BMS: `bms::mapset_in(bytes, encoding)` parses bytes (INITIAL raw bytes; col 71/72 split, bad bytes, LENGTH cutting a char, non-ASCII outside quotes/PICIN/XINIT refused); description `mapsets.X = { path|source, encoding }`; SEND MAP refuses non-ASCII INITIAL when mapset and program encodings differ; `Screen::shown(encoding)` shows multi-byte chars. WEB PARSE URL / WEB SEND MEDIATYPE refuse non-ASCII.
- L: DL/I `name_text` (non-ASCII -> X'..', names nothing: AC/AK/AD as IMS), description IMS names ASCII-only, CHNG non-ASCII refused. SQL host_value: RAW non-UTF-8 refused with the mock answers (hex when `[database] connect`), ROWID non-ASCII refused.
- M: `cobsql::leading_sets(text, layout, encoding) -> Result`, `of_source_in`; project `with_cobsql` passes its encoding.
- Docs en/zh/ja: cics.md (values and characters, "The encoding of a mapset", web), dli.md, input.md (RAW/ROWID, pre-scan), compatibility.md names row.
Open (not in K-M, noted for PM): Java CobolSql.java:6313 still reads RAW/ROWID lossy (parity with sql_raw_and_rowid_bytes); texts CICS puts into program items (ASSIGN PROGRAM etc.) and description texts (cics.input values, commarea) are UTF-8 bytes regardless of the program encoding.

## Notes for others
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
- 2026-12-23 06:47 procobol-engineer: touched outside the brief's claims (no running task claims them): crates/cobaltite-project/src/lib.rs (with_cobsql calls of_source_in with the project encoding; T0260 ready-to-merge also edits this file, one-line merge), interp/native src/cics.rs (+source_encoding impl), description Cargo.toml + Cargo.lock (cobaltite-core). Java (T0268): CobolSql.java:6313 RAW/ROWID still lossy; the new interp-only test sql_raw_and_rowid_bytes.rs is kept out of sql/cases.rs for that reason.
- 2026-12-23 06:47 pm: verified bf1938246; out-of-claim edits accepted; next batch. Open -> T0286.
- 2026-12-23 07:17 pm: batch 214 red on oracle varsend: RW of RAW X'0102ABFF' refused against the answers mock (sql.rs ~2900). Taken out of 214; the fix goes into t0286-cics-texts (on this branch); merge with T0286 in 215.
- 2026-12-23 07:44 pm: re-review passed (74e6ef2d4); ready for batch 215 (merge t0286-cics-texts, which contains T0262).
- 2026-12-23 08:22 pm: merged in batch 215 (main 2871605c0, pushed).
