---
id: T0154
title: "EUC half-width katakana in fixed-format source: columns in bytes or characters (Micro Focus, Pro*COBOL)"
owner: manual-researcher
priority: 1
size: S
estimate_h: 0.4
actual_min: 26
progress: 100
state: ready-to-merge
worktree: ../koopa-rs-t0154-euc-kana
branch: t0154-euc-kana
depends: []
claims: [docs/{,zh/,ja/}evidence.md new section #euc-halfwidth-kana-columns]
evidence: [T0139 evidence.md#procobol-multibyte-columns (in main): bug 1885390 (wrong generated length with half-width kana, fixed 9.2.0), 265143 "72 bytes not columns"; T0123 8203f8dd7 refuses EUC half-width katakana whose area differs counted in bytes vs columns]
commits: [e00aea2d7, 28b90e8a7]
updated: 2026-12-22 04:23
---
## Brief

User asked 2026-12-22 whether no source settles this. In EUC-JP a half-width katakana is 2 bytes (SS2 0x8E + byte) but 1 display column; in Shift_JIS it is 1 byte. T0123 refuses an EXEC line where such a character falls in a different area (7, 8-11, 12-72, 73-80) by bytes than by Cobaltite's columns. Search: (1) Micro Focus (Server Express / Net Express / Visual COBOL, Japanese manuals on amc.rocketsoftware.co.jp and docs.rocketsoftware.com): how source columns are counted for EUC and DBCS/MBCS source ("EUC", "半角カナ", "桁", "カラム", "バイト", NCHAR/DBCS directives, "SOSI"), and how Cobaltite's MF reading should count them; (2) Pro*COBOL: bug 1885390 text and any Japanese Oracle note on 半角カナ/EUC in Pro*COBOL source; (3) IBM Enterprise COBOL (DBCS source columns) only as context. Record every place searched in evidence.md en/zh/ja; recommend keep the refusal or count bytes. Branch from main. Save found pages to reference/ (not committed) and list them in Notes. Commit with the trailer.

## Time
- 2026-12-22 03:25 → 03:43 manual-researcher (18 min)
- 2026-12-22 04:16 → 04:24 docs-writer (8 min)

## Log
- 2026-12-22 03:25 manual-researcher: started; worktree ../koopa-rs-t0154-euc-kana created from 0cd0f0586
- 2026-12-22 03:35 manual-researcher: VC 11.0 ja: FLAGEUC HRCDRHCDIRCH msg 1092 (SJIS kana expands to 2 bytes in EUC, source no longer compiles), variable format HRLHLHINTR01U999 (250 single-byte / 125 double-byte chars), free HRLHLHINTR01U008 (256 bytes); progress 30% (step 1 of 3 of the brief half done)

- 2026-12-22 03:40 manual-researcher: MF glossary column = character position (OC 4.1 lrglos, VC11 ja HRLHLHGLOS01); SE 5.0/5.1 ja lhedbc01 EUC kana 2 bytes; Pro*COBOL J06341-01 and web searches: nothing; IBM 6.4 LR glossary column = byte position (context)
- 2026-12-22 03:43 manual-researcher: commit e00aea2d7 docs/{,zh/,ja/}evidence.md#euc-halfwidth-kana-columns; no code, no tests run (docs only; evidence.md not scanned by manual_pages); progress 100% (3 of 3 brief steps)
- 2026-12-22 03:56 reviewer: e00aea2d7 APPROVE WITH MINOR FIXES. All quotes match saved/local pages (HRCDRHCDIRCH 1090/1092, COBCH titles nlk/rmb/oan, HRLHLHINTR01U999 en/ja, U008, lrglos/HRLHLHGLOS01, DBCS01S015, EDBC0I, prnals, J06341-01 nothing); en/zh/ja line for line; no vendor-compiler comparison. Fix: evidence.md:1790 (zh 1771, ja 1772) states 'counts as two columns for both / never different areas' as fact though Pro*COBOL has no page; mark the Pro*COBOL half as Cobaltite's decision on indirect evidence. :1796 MF glossary column is 'within a print line', not a source line; say it is inference. ja:1775-1776 half-width ': ' vs '：'. README/SHA256SUMS rows for reference/*/t0154 missing (PM).

- 2026-12-22 04:23 docs-writer: review fixes committed 28b90e8a7 (en/zh/ja evidence.md#euc-halfwidth-kana-columns): Pro*COBOL half labelled the user decision of 2026-12-22 (count bytes of --encoding) on indirect evidence (T0139); MF glossary 'print line' marked as inference for source columns; ja full-width colons (FLAGEUC 1092/1090, 可変長形式). Docs only, no cargo. progress 100

## Result

Conclusion: Micro Focus counts fixed-format columns in bytes (FLAGEUC msg 1092 HRCDRHCDIRCH; HRLHLHINTR01U999 250 single-byte/125 double-byte; glossary). Pro*COBOL: no page; indirect evidence bytes (T0139). Recommend dropping the T0123 refusal and counting bytes of --encoding for MF and Pro*COBOL alike. Tests to pin (follow-up task): EUC line whose half-width katakana pushes text past byte 72 (ignored as 73-80) vs same line in Shift_JIS (stays in area B), naming HRCDRHCDIRCH and HRLHLHINTR01U999. Commit e00aea2d7 on t0154-euc-kana. Docs: docs/{,zh/,ja/}evidence.md. No tests run (docs only).

Review round (2026-12-22): 28b90e8a7 applies the reviewer's three fixes. Untested claims: none new; the follow-up code task must add the EUC/Shift_JIS byte-column tests named above.

## Notes for others
- Pages saved under reference/ (not committed): reference/micro-focus/t0154/vc80-en-HRCDRHCDIRCH.html, reference/micro-focus/t0154/msg12-{nlk1742953220937,rmb1742953221009,oan1742953221084}.json, reference/oracle/t0154/J06341-01.pdf (+ j.txt). README/SHA256SUMS rows not added.
- PM: a follow-up code task is needed to drop the T0123 refusal (8203f8dd7) and to check that the MF fixed-format reader counts bytes of --encoding; it should add the tests named in Result.
- 2026-12-22 PM: review approve with minor fixes (next round, docs-writer): evidence.md:1790 label the Pro*COBOL half as the user decision of 2026-12-22 (count bytes of --encoding) on indirect evidence; :1796 glossary "print line" -> say it is an inference; ja:1775-1776 full-width colons. Registration of t0154 pages is in T0153.
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 PM: fix round checked against the review list; ready-to-merge.
