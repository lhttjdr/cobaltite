---
id: T0259
title: "Report invalid source/copybook bytes (parser, backend, format, grammar files)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 34
progress: 100
state: merged
worktree: ../koopa-rs-t0259-invalid-bytes-diagnostics
branch: t0259-invalid-bytes-diagnostics
depends: [T0258]
claims: [crates/cobaltite-parser/src/parser.rs, preprocessing/copy_include.rs, preprocessing/sql_include.rs, crates/cobaltite-backend/src/session.rs, apps/cobaltite-cli/src/format.rs, crates/cobaltite-kg/src/lib.rs, crates/cobaltite-grammars/src/lib.rs, crates/cobaltite-parser/src/bad_bytes.rs (new), crates/cobaltite-parser/tests/bad_bytes.rs (new), crates/cobaltite-backend/src/parser.rs, crates/cobaltite-backend/src/lib.rs, crates/cobaltite-graph/src/lib.rs (Unit.bad_bytes), crates/cobaltite-semantics/src/ids.rs (one id), apps/cobaltite-cli/src/{reading,run,main,analyze}.rs, apps/cobaltite-cli/tests/{bad_bytes,format}.rs, crates/cobaltite-kg/tests/files.rs, crates/cobaltite-grammars/tests/files.rs, docs/{,zh/,ja/}{input,json,graph-export}.md]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [8acb22f91, 168381593]
updated: 2026-12-23 05:21
started: 2026-12-23 04:50
---

## Brief

Part B of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item B). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time
- 2026-12-23 04:47 → 05:13 grammar-engineer (26 min)
- 2026-12-23 05:13 → 05:21 grammar-engineer (8 min)

## Log

- 2026-12-23 pm: created from the T0257 audit.

- 2026-12-23 04:47 grammar-engineer: started; read brief, T0257 item B, T0258 API.
- 2026-12-23 05:01 grammar-engineer: code written (uncompiled): bad_bytes.rs places each U+FFFD via a LineSplitter built as the parser builds its own (line endings, column rule; PM review notes 1-3: parser line/col, check_encoding before naming); CobolParser::parse_read/parse_again_read; CopyInclude/SqlInclude MemberBytes (once per file); backend ParseOptions.bad_bytes, session read_source_checked, Checking.bad_bytes; json id check.encoding.bytes; analyze manifest unit bad_bytes; format names first bad bytes; kg/grammars strict UTF-8. Claims extended (no other running task claims them). Progress 60% by brief steps (code+tests+docs written, build/test pending).

- 2026-12-23 05:10 grammar-engineer: EC2: check --workspace --tests 0 warnings; parser/backend/kg/grammars/graph, semantics+interp, cli json/format/graph/input, lsp: 1680 passed, 5 failed (expected changes, see Result), fixed; rerun input 47/47, format 35/35; golden full cobol85 510/510 + pp 459/459, 0 differ.
- 2026-12-23 05:13 grammar-engineer: committed 8acb22f91; state review.
- 2026-12-23 05:21 grammar-engineer: PM decision: bad bytes in comments (comment line, *>, comment entry, sequence/identification area) warning also when executing; BadByteTokens pass-through source + commentEntry nodes classify; JSON/manifest field "in": comment|program; input.rs 3 tests restored to running with warning asserted. EC2: check 0 warnings; cli input 47, format 35, json 20, graph 33, bad_bytes 4; parser+backend 360; semantics+interp 1108; all passed; golden full cobol85 510/510 + pp 459/459, 0 differ. Commit 168381593.

## Result

Commit 8acb22f91 (branch t0259-invalid-bytes-diagnostics, on t0258).
Fix commit 168381593 (PM decision 2026-12-23): bytes in comment lines, inline comments, comment entries, sequence and identification areas are a warning also when executing (message ends "; in a comment, which does not change what runs"); program text stays an error. JSON diagnostics and manifest bad_bytes have "in": "comment" | "program". The changed-expectations note below for the three input.rs comment cases is superseded: they run again, with the warning asserted.
- New crates/cobaltite-parser/src/bad_bytes.rs: placed() maps each BadSourceBytes (T0258 line/col) to its char index, then to a token of the U+FFFD from a LineSplitter built like the parser's (line_endings::choices / opts line endings, columns_for / column_rule) - addresses PM review notes 1 and 2 (parser line numbering, byte columns in MF/IBM/GC; position_in_line as all other messages). encoding_read() runs check_encoding before naming (note 3). MemberBytes: COPY, -INC, EXEC SQL INCLUDE read checked, each file told once.
- CobolParser::parse_file checked; new parse_read / parse_again_read. Backend: ParseOptions.bad_bytes, session::read_source_checked, Checking.bad_bytes, Session/Backend parse_read; GrammarParser places them too. Warning on parse/check, error + not accepted when executing, every dialect.
- JSON: new id check.encoding.bytes (ids.rs, docs/json.md x3), check/run --json; analyze manifest unit `bad_bytes` [{file,line,column,text}] (graph Unit.bad_bytes). format: refusal names first bytes + line. kg translate_file and grammars replace_from: strict UTF-8, error names the file.
- Tests: parser tests/bad_bytes.rs (4: SJIS as UTF-8, executing, EUC-JP as Shift_JIS in none/MF/IBM/GC + byte column, copybook/SQL member/-INC), lib unit tests 2, kg/grammars tests/files.rs, cli tests/bad_bytes.rs (check --json incl. project, run --json incl. project, analyze manifest), format shift_jis_stays_shift_jis.
- Changed expectations (explained in commit): input.rs characters_of_unknown_bytes_in_the_areas, _in_variable_format, utf8_characters_across_an_area_are_refused: X'FF' in a comment line / last on a line is now refused by the reader when executing (area taking still tested with a JIS X 0212 char); literals_in_the_encoding_of_the_source: reader refusal before the literal one; format the_command_with_a_project: new refusal text.
- Docs: input.md (encoding section), json.md, graph-export.md, en/zh/ja. No compatibility.md change (no dialect support change).
- Not run: NIST (batch). LSP analysis.rs:59 still uses read_source (lossy, T-D territory): editor text has no bad bytes to tell.

## Notes for others
- 2026-12-23 05:15 pm: verified 8acb22f91 (trailer, clean tree, no ledger files). Decision: bad bytes only in comments (comment lines, comment entries, *>, after the last area) are a warning, also when executing; in program text an error when executing. Restore the three input.rs tests, add a comment/program field to the JSON, fix commit. Sent back.
- 2026-12-23 05:21 pm: verified 168381593; sequence area as comment accepted; ready-to-merge (batch 211).
- 2026-12-23 05:39 pm: merged in batch 211 (main e9025b7b1), pushed.
