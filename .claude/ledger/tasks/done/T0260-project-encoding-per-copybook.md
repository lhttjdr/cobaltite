---
id: T0260
title: "Project: [[override]] encoding for copybooks by their own path; warn when --encoding meets a project encoding"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 21
progress: 100
state: merged
worktree: ../koopa-rs-t0260-project-encoding
branch: t0260-project-encoding
depends: [T0259]
claims: [crates/cobaltite-project/src/lib.rs, detect.rs, parser config hook]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [09508da39]
updated: 2026-12-23
---

## Brief

Part C of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item C). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time
- 2026-12-23 05:53 → 06:14 runtime-engineer (21 min)

## Log

- 2026-12-23 pm: created from the T0257 audit.
- 2026-12-23 05:55 design: member encodings travel as ParserSettings.file_encodings (api FileEncoding); cobaltite_project::file_encodings builds the matcher (last override wins; same encoding by another label = none); backend session installs it per thread (cobaltite_cobol::util::set_thread_file_encodings) beside the source encoding.
- 2026-12-23 05:58 parser: MemberBytes::read and columns_for read/count a member in its own encoding (InOwnEncoding guard on the thread source encoding); ProgramArea, SourceCharacters and the Pro*COBOL line check take the byte encoding per file of each line (LastFile cache).
- 2026-12-23 06:00 executing: copybook of another encoding with non-ASCII in program text -> unclear problem (error when executing, warning on check), message cites GUID-8D8BB85B (one SOURCE-ENCODING per compilation, BOM per file only). Literal conversion would differ from every compiler.
- 2026-12-23 06:05 found: --encoding is already refused together with --project (main.rs:803), so audit gap (3) is COBALTITE_ENCODING: detected project (no toml) now takes COBALTITE_ENCODING over its guess; a toml encoding that differs from COBALTITE_ENCODING is warned once on stderr (Project::environment_disagrees, reading::tell_encoding in check/lint, run/compile/java, format).
- 2026-12-23 06:10 EC2: cargo check --locked --workspace --tests 0 warnings; tests green: -p cobaltite-project -p cobaltite-cobol -p cobaltite-parser -p cobaltite-backend -p cobaltite-grammars; cli --test project_encoding (4/4) bad_bytes input format golden(sample) project; rules manual_pages 2/2. Commit 09508da39.

## Result
Done (09508da39, branch t0260-project-encoding): [[override]] encoding applies to copybooks/members by their own paths (read + columns); executing refuses a copybook of another encoding with non-ASCII program text (GUID-8D8BB85B); COBALTITE_ENCODING beats a detected project's guess and is warned against a toml encoding. Docs: input.md#copybook-encodings en/zh/ja. compatibility.md unchanged (no vendor support change). Not covered: a member's UTF-8 BOM overriding the encoding (MF GUID-8D8BB85B) is still not applied per member; analyze/LSP get the per-member encoding through the session, but the LSP has no COBALTITE_ENCODING warning. Touched outside the literal claims (no running task holds them): cobaltite-api types.rs, cobaltite-cobol util/program_area/source_characters/compiler_directives, cobaltite-grammars dialects.rs (one line), cobaltite-parser bad_bytes/parser/tokens, cobaltite-backend session.rs, cli reading/run/main (one line each).

## Notes for others
- 2026-12-23 05:53 pm: dispatched (box up; worktree from main e9025b7b1).
- 2026-12-23 06:15 pm: verified 09508da39; out-of-claim edits accepted (parser/cobol/api/backend/cli). Needs golden full in the batch. T0275 told to merge this branch now. BOM per member + LSP warning -> T0283.
- 2026-12-23 06:55 pm: merged in batch 213 (main 4bef3684a), pushed.
