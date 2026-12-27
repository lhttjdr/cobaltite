---
id: T0319
title: "ORACA ORASFNMC (file name) in the source encoding bytes, cut before a character"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0319-orasfnmc
branch: t0319-orasfnmc
depends: T0315
claims: crates/cobaltite-description sql.rs (ORACA), Java ORACA write, tests, docs/input.md ORACA section
evidence: tasks/T0315-orastxtc-codes.md (Open); Pro*COBOL Programmer's Guide 19, 8.4.5.9 (8-23), Figure 8-3 (8-20)
commits: [e76689faa]
updated: 2026-12-23 12:06
---

## Brief

After T0315, ORASTXTC holds the statement bytes; ORASFNMC (the file name) is still the first 70 bytes of UTF-8. Make it the bytes of the name in the source/NLS encoding as the manual describes, cut before a character, same in interpreter, native and Java; test with a Japanese file name citing the page; docs en/zh/ja.

## Time
- 2026-12-23 11:49 → 12:06 procobol-engineer (17 min)

## Log

- 2026-12-23 pm: created from T0315 Open.
- 2026-12-23 11:55 Manual: ORASFNM is 19, 8.4.5.9 (8-23), not 8.4.5.8; silent on the bytes (EN PDF + JA HTML searched: ORASFNM, filename, INAME, NLS_LANG). Old code: prefix_bytes(UTF-8, 70) then set_place(Text) -> host_bytes in NLS_LANG, so ORASFNML (UTF-8 len) and stored bytes disagreed for a non-ASCII name.
- 2026-12-23 11:58 Decision: bytes of the name in the source encoding (as a literal; encode_with), not NLS_LANG (SQLLIB has the name only from the generated program; no DB data). Not known (both fields) if a char inside the field has no code / several codes / U+FFFD; char beyond the field ignored. ASCII names unchanged (set_place Text, EBCDIC path kept).
- 2026-12-23 12:03 EC2: cargo check --workspace --tests clean (0 warnings); interp sql 142/142, java sql 144/144 (new test runs in Java, not NOT_YET), cli compile oras/oraca 2/2 (not skipped), cli input 47/47, rules manual_pages 3/3.
- 2026-12-23 12:05 commit e76689faa. progress 100 (all done-items of the brief).

## Result

Commit e76689faa on t0319-orasfnmc (from d5b1e6ccc, T0315).

Done:
- description sql.rs: `file_name_bytes(file, encoding, limit)`; `Executing::oraca` fills ORASFNMC with the bytes (limit min(70, field size)), ORASFNML = bytes stored; errors -> oraca_not_known(ORASFNML, ORASFNMC). Native uses the same code.
- Java CobolSql.java: `fileNameBytes` (via Cobol.bytesIn, decoder map `nameDecoder` = encoded.rs `decoder`), same messages; other encodings with a non-ASCII name refused in Java ("not supported in Java ...").
- Tests: cases.rs `orasfnmc_holds_the_bytes_of_the_name_of_the_file_8_23` (顧客更新.cbl in Shift_JIS 12 bytes X'8CDA..', in UTF-8 16; cut 68A+顧 keeps / 69A+顧 cuts at 69; ≒ and é not known for ORASFNMC and ORASFNML; ≒ after 70 bytes known), helper `model_of_source_named`; compile.rs `orasfnmc_in_the_encoding_of_the_source_compiled_8_23` (run = compiled; ≒ name: run stops at read, compiled exits 3 at statement).
- Docs: input.md ORACA bullet (3 sub-bullets), compatibility.md two-code row (+ORASFNMC, T0319, 19, 8.4.5.9), evidence.md `procobol-orasfnmc-bytes`; en/zh/ja.

Open:
- Not run against real Oracle (ORACA is SQLLIB's; nothing from the DB).
- Group ORASFNM not known is not tested separately (Java names the marked field, not the group: same as T0315 open item).
- evidence.md (en/zh/ja) and compile.rs are outside the literal claims; touched for the search record and the compiled test.

## Notes for others
- 2026-12-23 11:48 pm: dispatched from t0315-orastxtc-codes d5b1e6ccc.
- 2026-12-23 12:06 pm: e76689faa verified (trailer, clean, no disallowed wording). Source-encoding reading accepted (name only reaches SQLLIB from the generated program; documented in evidence.md); evidence.md/compile.rs outside claims accepted. Small, tests on all three back ends: no separate review. ready-to-merge, batch 224 (contains T0315).
- 2026-12-23 12:29 pm: merged in batch 224 (main c981ab820, 2990/0).
