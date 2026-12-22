---
id: T0259
title: "Report invalid source/copybook bytes (parser, backend, format, grammar files)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0259-invalid-bytes-diagnostics
branch: t0259-invalid-bytes-diagnostics
depends: [T0258]
claims: [crates/cobaltite-parser/src/parser.rs, preprocessing/copy_include.rs, preprocessing/sql_include.rs, crates/cobaltite-backend/src/session.rs, apps/cobaltite-cli/src/format.rs, crates/cobaltite-kg/src/lib.rs, crates/cobaltite-grammars/src/lib.rs, crates/cobaltite-parser/src/bad_bytes.rs (new), crates/cobaltite-parser/tests/bad_bytes.rs (new), crates/cobaltite-backend/src/parser.rs, crates/cobaltite-backend/src/lib.rs, crates/cobaltite-graph/src/lib.rs (Unit.bad_bytes), crates/cobaltite-semantics/src/ids.rs (one id), apps/cobaltite-cli/src/{reading,run,main,analyze}.rs, apps/cobaltite-cli/tests/{bad_bytes,format}.rs, crates/cobaltite-kg/tests/files.rs, crates/cobaltite-grammars/tests/files.rs, docs/{,zh/,ja/}{input,json,graph-export}.md]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: []
updated: 2026-12-23 05:01
started: 2026-12-23 04:50
---

## Brief

Part B of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item B). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time
- 2026-12-23 04:47 → (open) grammar-engineer

## Log

- 2026-12-23 pm: created from the T0257 audit.

- 2026-12-23 04:47 grammar-engineer: started; read brief, T0257 item B, T0258 API.
- 2026-12-23 05:01 grammar-engineer: code written (uncompiled): bad_bytes.rs places each U+FFFD via a LineSplitter built as the parser builds its own (line endings, column rule; PM review notes 1-3: parser line/col, check_encoding before naming); CobolParser::parse_read/parse_again_read; CopyInclude/SqlInclude MemberBytes (once per file); backend ParseOptions.bad_bytes, session read_source_checked, Checking.bad_bytes; json id check.encoding.bytes; analyze manifest unit bad_bytes; format names first bad bytes; kg/grammars strict UTF-8. Claims extended (no other running task claims them). Progress 60% by brief steps (code+tests+docs written, build/test pending).

## Result

## Notes for others
