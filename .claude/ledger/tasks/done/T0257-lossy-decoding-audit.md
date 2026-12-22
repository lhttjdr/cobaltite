---
id: T0257
title: "Audit: bytes decoded with silent U+FFFD replacement (sources, copybooks, runtime names)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 15
progress: 100
state: merged
worktree: none (read-only audit; fixes become their own tasks)
branch: none
depends: []
claims: []
evidence: []
commits: []
updated: 2026-12-23
---

## Brief

Read-only audit; output a list in this file's Result, one line per site: file:line, what is decoded (source, copybook, directive file, runtime name such as ASSIGN file name, CALL/INVOKE name, CICS/DLI name, SQL text, message only), the encoding used, what happens to invalid bytes, and the proposed fix (decode in the configured source/runtime encoding; invalid bytes → diagnostic or refusal naming the file/item; message-only uses may stay lossy).
Starting points: cobaltite-core/src/util.rs decode_bytes_with (UTF-8 default with U+FFFD, mirroring Java Koopa) and its callers; how COPY/INCLUDE members are read (same encoding as the main source?) in the parser preprocessing and cobaltite-cobol; `from_utf8_lossy` across crates/*/src and apps/*/src (interp files.rs:152/173, ir entries.rs:45, lower.rs:1130, objects.rs, java objects.rs:341, llvm emit.rs:3295, grammars lib.rs:156, description sql.rs 2745/2837, cics/dli names).
Concern: a Shift_JIS copybook read without the right --encoding, or a Shift_JIS name in a literal, is silently changed (U+FFFD), which breaks layouts (e.g. a VALUE literal swallowing the next level number) instead of being reported. Group the fixes into tasks of at most ~1.5 h each, by crate, and say which must stay lossy for Koopa compatibility of the raw parser output.

## Time

## Log

- 2026-12-23 pm: created (prompted by a user-shown report of this defect class in another tool).

## Result

## Notes for others
Audit by an Explore agent, 2026-12-23 04:50 (read only).

Conclusions:
- COPY, -INC/++INCLUDE and EXEC SQL INCLUDE members are read with the main source's encoding on every path (core util.rs:357 read_source_file_with → decode_bytes → thread/process source_encoding). Gaps: (1) LSP open-document text is decoded by the editor, copybooks from disk with the project encoding, nothing compares them; (2) a project [[override]] encoding matches only the main file's path, never a copybook's; (3) a non-empty project `encoding` (detect writes "UTF-8") silently overrides --encoding.
- Invalid bytes are never reported at read time; they become U+FFFD. Reported only as ProgramArea "bytes" problems in byte-counting dialects (MF/IBM/GC/Pro*COBOL: warning on check, error when executing), literals at IR lowering (run/compile only), hex currency literals. Koopa/default dialects report nothing; U+FFFD counts 2 columns there, so text can pass column 72 silently.
- ASCII delimiters survive both from_utf8_lossy and the WHATWG decoders, so a literal cannot swallow the next level number; the harm is columns, literal bytes and names.
- Compile-time and runtime names (ASSIGN, CALL/CANCEL, INVOKE, ENTRY, EXTERNAL, CICS/DLI) are decoded as UTF-8 whatever the encoding: a Shift_JIS CALL literal never matches its PROGRAM-ID; an ASSIGN name opens another path; CICS name_in (description cics/exec.rs:276) gives PGMIDERR/NOTFND instead of a refusal.
- SQL: description sql.rs:2745 RAW/LONG RAW/VARRAW host variables decoded as UTF-8 lossy (binary corrupted); :2751 ROWID.
- Bug: description cics/bms.rs:183 cuts mapset lines at 71 bytes of a UTF-8 &str (splits characters).

Counts (non-test sites): source/COPY/INCLUDE text 11 (9 stay lossy for Koopa raw output, detection added beside); other file text 9; directive/mapset files strict UTF-8 ignoring --encoding 4 (directives done by T0247); literals already checked 4; compile-time names 25; runtime names 33; SQL 8 (2 real); message only 36.

Site lists per fix (file:line):
- A core: util.rs:174-191, :357-363 — add decode_checked_with (text + bad offsets), decode_strict_with (Result), read_source_file_checked; keep the lossy ones and line_endings.rs:115.
- B parser/backend: parser.rs:375, copy_include.rs:414 (-INC), :588 (COPY), sql_include.rs:290, backend session.rs:65 — warning "FILE:L:C: bytes X'..' are no character of ENC", error when executing; raw tree unchanged; CLI format.rs:113 also checks copybooks. kg lib.rs:87 and grammars lib.rs:156 strict UTF-8.
- C project: [[override]] encoding per copybook path (cobaltite-project lib.rs:262); warn when --encoding meets a project `encoding` (detect.rs:127).
- D LSP: lib.rs:400-412 DidOpen/DidChange text vs disk bytes in the project encoding; analysis.rs:59.
- E semantics: build.rs:2023 refuse instead of value.len(); check-time diagnostic for U+FFFD in literals/names.
- F IR: record encoding in ir::Program; strict name helper at entries.rs:41/45, lower.rs:1130, objects.rs:267/284/402/443, cics.rs:927.
- G interp/runtime/mcs: interp files.rs:152/173, lib.rs:789, objects.rs:261/955/1020/1479, communication.rs:110; runtime outside.rs:52/59, objects/deep.rs:180; mcs cd.rs:63.
- H llvm: emit.rs:661/2999/3110/3295.
- I native: lib.rs:1402, programs.rs:44, objects.rs:737/786/1065/1101, cics.rs:1186, communication.rs:224, objects/callbacks.rs:98.
- J java: calls.rs:152/266/275/436 (+messages 445/487/812/1340), objects.rs:341/792, sql.rs:82.
- K description CICS/BMS: cics/exec.rs:276, exec/web.rs:429/749, cics/bms.rs:183 (bug), cics.rs:341 (mapset in source encoding).
- L description DLI/SQL: dli exec.rs:805, command.rs:359, call.rs:66/73/333/370/415 (refuse non-ASCII); sql.rs:2745 RAW as bytes, :2751 ROWID ASCII.
- M rules: cobsql.rs:227 leading $SET lines in the source encoding (directives.rs done by T0247).
- Message-only sites (36) and heuristics (project detect.rs:114, cli detect.rs:66/100, probe.rs:37) may stay lossy. Later: runtime output.rs:32/43 DISPLAY to terminal ignores the source encoding.
- 2026-12-23 04:40 pm: audit done; follow-ups T0258-T0264.
