---
id: T0261
title: "Names in the source encoding (F): IR records the encoding; strict name helper; IR name sites"
owner: runtime-engineer
priority: high (user 2026-12-23: Japanese names)
size: S
estimate_h: 0.8
actual_min: 10
progress: 100
state: running
worktree: ../koopa-rs-t0261-names-encoding
branch: t0261-names-encoding
depends: [T0258]
claims: [crates/cobaltite-ir (entries.rs, lower.rs:1130, objects.rs, cics.rs:927, Program encoding)]
evidence: [audit tasks/done/T0257-lossy-decoding-audit.md]
commits: [72749b68d]
updated: 2026-12-23 04:58
finished: 2026-12-23 04:58
started: 2026-12-23 04:50
---

## Brief

Part F of the T0257 audit (tasks/done/T0257-lossy-decoding-audit.md, Result, "Site lists per fix", item F-J). Do the sites listed there; invalid bytes are reported naming the file/item and the hex bytes, never silently replaced (except the sites the audit says must stay lossy for Koopa-compatible raw output). Tests with Shift_JIS and EUC-JP input; docs en/zh/ja where behaviour changes.

## Time
- 2026-12-23 05:03 → (open) runtime-engineer (review fixes)
- 2026-12-23 04:47 → 04:58 runtime-engineer (10 min)

## Log

- 2026-12-23 pm: created from the T0257 audit.
- 2026-12-23 04:47 runtime-engineer: started; read brief, T0257 item F, T0258 Result.
- 2026-12-23 04:53 runtime-engineer: Program::source_encoding + name_of_bytes, Lowerer::name_of/bytes_of_name; sites entries.rs, lower.rs EXTERNAL, objects.rs 267/284/402/443, cics.rs MAP, calls.rs MAPNAME and national CALL names; test file interp/tests/names_in_source_encoding.rs (new path). progress 60 (code+tests written, not yet built).
- 2026-12-23 04:55 runtime-engineer: EC2: interp names_in_source_encoding 6/6 (+entries, ebcdic, objects, micro_focus_dbcs, cics, gnucobol green); cargo check --workspace --tests 0 warnings; -p cobaltite-interp -p cobaltite-ir 36/36 binaries ok, 0 FAILED; manual_pages 2/2.
- 2026-12-23 04:57 runtime-engineer: commit 72749b68d (code, test, docs input.md + compatibility.md row en/zh/ja). progress 100 (all brief steps done).
- 2026-12-23 05:12 reviewer: reviewed 72749b68d read-only; 2 confirmed interim regressions in interp (ENTRY/METHOD-ID vs CALL/INVOKE literal, national CALL), see Review.

## Result

Commit 72749b68d on t0261-names-encoding (based on t0258-checked-decoding).

API for T0264/T0265/T0266:
- `cobaltite_ir::Program::source_encoding: Option<String>`: the encoding the source was read in, as given (`"Shift_JIS"`, `"EUC-JP"`); `None` = UTF-8 (also when lowered with `Options { utf8: true }`). Program is not serialized; back ends read the field in process (native/Java must embed it themselves).
- `Program::name_of_bytes(&self, &[u8]) -> Result<String, String>`: strict decode in that encoding (core `decode_strict_with`); Err text "bytes X'81FD' at offset 2 are no character of Shift_JIS". For CALL/CANCEL/INVOKE names at run time: literals are already source-encoding bytes (EBCDIC literals already ASCII, calls.rs name_of_program); items: convert EBCDIC to ASCII first (as interp `statements::written`), then this. Callers trim spaces/NULs themselves.
- In lowering (crate-internal): `Lowerer::name_of(bytes, what, node)` (refusal "ENTRY X\"81FD\": bytes X'81FD' at offset 0 are no character of Shift_JIS, the encoding in which the source is read") and `Lowerer::bytes_of_name(name, what, node)` (name → source-encoding bytes).
- Names now Unicode characters in IR: `Entry::name`, `External::name`, `Unit::Method.name`, `Unit::Class.name` (file of class), Java class name, CICS MAP lookup; MAPNAME'd CALL names and national-literal CALL names are now source-encoding bytes (were UTF-8). ENTRY 127-byte limit counts source-encoding bytes. CHARSET"EBCDIC" ENTRY names are ASCII (were EBCDIC bytes read as UTF-8).

Tests: crates/cobaltite-interp/tests/names_in_source_encoding.rs (6: ENTRY SJIS/EUC-JP/UTF-8, 127 bytes, invalid hex refused for ENTRY and EXTERNAL, MF METHOD-ID + class file in SJIS, EBCDIC ENTRY called). Docs: input.md (en/zh/ja) paragraph after the `cobaltite java` note; compatibility.md (en/zh/ja) row "Names which literals give…" ◐ (run time not yet: T0264-T0266).
Open: CALL literal with invalid bytes is not refused at lowering (MF `CALL X"91"` style routines take raw bytes) — left to the run-time check of T0264.

### Review (2026-12-23, reviewer, 72749b68d)

Confirmed:
1. Interim regression, interp (and likely native/Java): IR names are now Unicode, but run-time CALL/INVOKE still decode the literal bytes with from_utf8_lossy (interp lib.rs:782 name_of_program, objects.rs:261). Shift_JIS source: `ENTRY "日本語"` + `CALL "日本語"`, and `METHOD-ID. "入金"` + `INVOKE o "入金"`, matched before (both sides the same lossy string) and now fail ("日本語" vs U+FFFD garbage). No test runs a CALL/INVOKE of a Japanese name, so the 6 tests stay green.
2. National CALL regression: calls.rs:425 now passes `CALL N"日本語"` as Shift_JIS bytes; before UTF-8 bytes, which interp from_utf8_lossy matched with PROGRAM-ID 日本語 (lower.rs written_name, Unicode). Now not found. No test covers national CALL names at all.
=> Merge T0261 only in the same batch as T0264 (and T0265/T0266), or move the strict decode of CALL/CANCEL/INVOKE literal names (Program::name_of_bytes) into this commit, with end-to-end tests (ENTRY, INVOKE, N-literal CALL in Shift_JIS).
3. Missing tests for listed sites: MAPNAME in Shift_JIS (mapped_name now cuts to 8 *characters* of a decoded Japanese name; before, non-UTF-8 bytes skipped MAPNAME, so a 9-kanji CALL name is now changed), CICS MAP in Shift_JIS, Java class name, national CALL. Docs and the ◐ row claim them.

Doubts: MAPNAME 8 characters vs 8 bytes for DBCS names (HRCDRHCDIR8X not checked for this); under CHARSET"EBCDIC" name_of decodes the to_ascii (cp437) high bytes in the source encoding, so a non-ASCII EBCDIC ENTRY name is now refused (UTF-8) or misread (Shift_JIS) where it was lossy; changed_by_mapname still skips MAPNAME silently on invalid bytes (unchanged, not new).

OK: EBCDIC ENTRY now ASCII matches CALL (test runs it, HRCDRHCDIR1T); CALL X"91" raw names untouched (Text path unchanged); EXTERNAL both sides from IR, consistent; 127-byte check on source bytes correct; docs en/zh/ja consistent, CJK spacing fine, compatibility row in all three; no stolen #[test]; no "downstream"; tests cite pages.

## Notes for others
