---
id: T0139
title: Pro*COBOL: how columns, IRECLEN and ORECLEN count multibyte characters
owner: manual-researcher
priority: 1
size: S
estimate_h: 0.2
actual_min: 27
progress: 100
state: merged
worktree: ../koopa-rs-t0139-procobol-multibyte
branch: t0139-procobol-multibyte
depends: []
claims: [docs/{,zh/,ja/}evidence.md new section #procobol-multibyte-columns, docs/{,zh/,ja/}input.md Pro*COBOL multibyte bullet (wording only)]
evidence: [Pro*COBOL Programmer's Guide 8.0.5 3-2 (columns 12-72, 73-80 ignored), 10.2 2-8 GUID-776F3ADD (area B 12-72), T0123 f1ccec30a refusal]
commits: [cd0e429e4, 5a97437b5]
finished: 2026-12-22 02:56
updated: 2026-12-22 03:11
---
## Brief

T0123 (f1ccec30a) refuses a line with multibyte characters when counting characters or bytes puts the end of the text on different sides of column 72 (in an EXEC block) or of IRECLEN (any line). With sequence numbers up to column 80, every Japanese/Chinese line with a multibyte literal or comment is refused: real code from Japan would fail. Before that refusal stands, search thoroughly:

- Pro*COBOL Programmer's Guides of every version (8.0.5 to 23ai/26): IRECLEN, ORECLEN, "multibyte", "NLS", "NCHAR", "PIC N", "DBCS", "column", "character set"; precompiler option NLS_LOCAL, NLS_CHAR, the "Globalization Support" / "Multibyte NLS Compatibility" sections.
- Oracle Globalization Support / NLS guides (reference/oracle/dl-nls), Pro*C/C++ guide where Pro*COBOL is silent (state it as other-product evidence), Oracle Support/knowledge notes, Japanese Oracle docs (docs.oracle.com/cd/…/ja), Wayback.
- Question: does Pro*COBOL count columns and IRECLEN in bytes (of the client character set) or characters? Is a line longer than IRECLEN in bytes truncated, refused or read whole?

Done: conclusion with page IDs in docs/evidence.md#procobol-multibyte-columns (en/zh/ja), search record including dead ends, one line in input.md; result in Result with a recommendation for T0123's refusal (keep, count bytes, count characters). Download found pages into reference/oracle/ (not committed; list for T0104 in Notes). Committed with the trailer, .claude/ not committed.

## Time
- 2026-12-22 02:33 → 2026-12-22 02:56 manual-researcher (23 min)
- 2026-12-22 03:08 → 2026-12-22 03:11 manual-researcher (4 min)

## Log
- 2026-12-22 02:33 manual-researcher: started; creating worktree

- 2026-12-22 02:53 manual-researcher: searched 17 PG versions (8.0.5-26, en PDF + ja HTML), 1.8 guides, release notes, GS Windows, UNIX Admin Ref 19, NLS 19 Unicode chapter, Pro*C 9.2 options, READMEs 1.8/8.0.5 (BNL mirror) and 10.1 (ja). No page states the unit for input columns/IRECLEN; tabs silent. Found: 11.1+ 'does not support source code written with Unicode' (26 GUID-E8EED541; 11.1 4-30); bug 265143 output continuation in bytes; 606918 output line break between bytes; 495491/547565 lines longer than IRECLEN; Pro*C COMP_CHARSET reads source in NLS_LANG charset. progress 70 (search done, docs left)

- 2026-12-22 02:56 manual-researcher: docs committed cd0e429e4 (evidence en/zh/ja + input bullet); Result and recommendation written; state review. progress 100
- 2026-12-22 02:56 manual-researcher: SHA256 w27 50df020a…, w28 6139ad89…, ch09 40c21e79…, procobol101_readme 4bc97881…, pc_10opt 5414a195…
- 2026-12-22 03:08 reviewer: cd0e429e4 quotes all match the saved pages (11.1 4-30, 26 GUID-E8EED541 en/ja, 265143/606918/495491/547565/706465, 26 IRECLEN/ORECLEN/format GUIDs, Pro*C COMP_CHARSET); zh/ja match en, CJK spacing OK. Changes needed (3 overclaims, 1 gap): (1) "from 11.1 on multibyte source is supported only in a non-Unicode set" and "Shift_JIS/EUC source is supported": the page only says Unicode source is not supported. Fix by citing 11.1 ja README bugs 652497 (shift-based MBCS) and 616759/750712/1885390, or drop "supported"; (2) Pro*C "So an Oracle precompiler reads its source as bytes of NLS_LANG": that is an inference (COMP_CHARSET is about the generated C), mark it as one; (3) 606918 "cut by bytes": the fix stops breaks inside a character, so the unit after the fix is not stated; (4) gap: 11.1 ja README (reference/oracle/pro-cobol-11.1-readme-ja) missing from the search record, its 1885390 (byte length with hankaku kana) is relevant. Minor: zh/ja link input.md#comp5-and-format does not resolve (the headings are translated; T0069 has the same problem). Verdict: changes requested (docs wording only).

- 2026-12-22 03:11 manual-researcher: review fixes (1)-(5) of Log 03:08 committed 5a97437b5: support of non-Unicode sets via 11.1 ja README bugs 652497/616759/750712 (8.1.5) and 1885390 (9.2.0); Pro*C labelled inference; 606918 no unit; explicit anchor procobol-ireclen in input.md en/zh/ja. state review
## Result
Commit cd0e429e4 in t0139-procobol-multibyte (docs only: docs/{,zh/,ja/}evidence.md #procobol-multibyte-columns, one bullet in docs/{,zh/,ja/}input.md after the IRECLEN proposal). No code, no tests run (docs only; manual_pages checks compatibility docs, which are unchanged).

Conclusion: no Pro*COBOL page (8.0.5-26, 1.8, READMEs, release notes, GS Windows, UNIX ref) states the unit of the input columns or IRECLEN, and none mentions tabs. Facts:
- 11.1+: "Pro*COBOL does not support source code written with Unicode. If you want to set UTF8 to locale, source code should be written with only ASCII code." (11.1 B28428-03 4-30; 26 4.10 GUID-E8EED541).
- Output lines are cut by bytes: bug 265143 (1.7.3/1.6.9, "72 *bytes* not columns"), 606918 (1.8.27/8.0.5, break between bytes of a multibyte char).
- Pro*C 9.2 COMP_CHARSET (other product): precompiler reads source as bytes of the NLS_LANG client set (Shift-JIS example).
- Lines longer than IRECLEN: bugs 495491 (8.0.3) and 547565 (8.0.4) fixed spurious errors/hang; what happens after the fix is not stated.
- Guide defers line format to the compiler (26 GUID-776F3ADD, GUID-B054DAC4).

Recommendation for T0123's refusal:
(1) Encoding: counting UTF-8 bytes whatever the file encoding is a defect. Count bytes of the encoding the source is read in (--encoding / encoding / COBALTITE_ENCODING), i.e. re-encode the line, for columns 72/73-80 and IRECLEN (and ORECLEN for generated lines, which the READMEs show are cut by bytes).
(2) Shift_JIS/EUC/other non-Unicode multibyte sources: count bytes and drop the "bytes vs characters differ" refusal. Evidence is indirect (every unit Oracle names for Pro*COBOL lines is bytes; Pro*C reads NLS_LANG bytes; guide defers to the compiler); the docs must say so plainly. If the PM/user wants strictness, the fallback is to keep the refusal but computed with (1); that would still refuse all Japanese code with sequence numbers.
(3) UTF-8 sources with a non-ASCII character in a Pro*COBOL program (11.1+): outside the guide; refuse with GUID-E8EED541 in the message (stricter than today: only where it matters - at least within EXEC blocks/lines Pro*COBOL reads; decision for PM whether comments count, the guide says "source code ... only ASCII"). For 8.0.5-10.2 there is no such sentence; keep T0123's refusal there.
(4) Tabs: no page of any release; keep T0123's refusal of a tab in an EXEC SQL line.
Tests to pin (in T0123's crates): Shift_JIS line with sequence number in 73-80 accepted when bytes fit (name GUID-776F3ADD, README 265143); UTF-8 non-ASCII in EXEC SQL refused (GUID-E8EED541); tab refused (no page; name evidence.md#procobol-multibyte-columns).

## Notes for others
- For T0104 (reference downloads, not committed, in worktree koopa-rs-t0139-procobol-multibyte): reference/oracle/pro-cobol-1.8-8.0.5-readme/{w27,w28}.htm (sdcc.bnl.gov relnote.805 mirror), reference/oracle/pro-cobol-10.1-readme-ja/{procobol101_readme.htm (E16338_01 b56292), ch09.htm (F25597_01 B13723-07, Shift_JIS)}, reference/oracle/pro-c-9.2-options/pc_10opt.htm (B10500_01 a97269); URLs and SHA256 in the T0139 log line 2026-12-22 02:56.
- For T0123: see Result (recommendation (1)-(4)).

- 2026-12-22 04:25 pm: user decisions on T0139: (1) count bytes of the file encoding (--encoding) for columns 72/73-80, IRECLEN, ORECLEN and accept Shift_JIS/EUC lines; docs state the evidence is indirect; (2) for 11.1+ a UTF-8 source with any non-ASCII character (comments included) is refused (GUID-E8EED541). Relayed to T0123.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
