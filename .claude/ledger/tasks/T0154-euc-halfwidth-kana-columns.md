---
id: T0154
title: "EUC half-width katakana in fixed-format source: columns in bytes or characters (Micro Focus, Pro*COBOL)"
owner: manual-researcher
priority: 1
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0154-euc-kana
branch: t0154-euc-kana
depends: []
claims: [docs/{,zh/,ja/}evidence.md new section #euc-halfwidth-kana-columns]
evidence: [T0139 evidence.md#procobol-multibyte-columns (in main): bug 1885390 (wrong generated length with half-width kana, fixed 9.2.0), 265143 "72 bytes not columns"; T0123 8203f8dd7 refuses EUC half-width katakana whose area differs counted in bytes vs columns]
commits: []
updated: 2026-12-22
---
## Brief

User asked 2026-12-22 whether no source settles this. In EUC-JP a half-width katakana is 2 bytes (SS2 0x8E + byte) but 1 display column; in Shift_JIS it is 1 byte. T0123 refuses an EXEC line where such a character falls in a different area (7, 8-11, 12-72, 73-80) by bytes than by Cobaltite's columns. Search: (1) Micro Focus (Server Express / Net Express / Visual COBOL, Japanese manuals on amc.rocketsoftware.co.jp and docs.rocketsoftware.com): how source columns are counted for EUC and DBCS/MBCS source ("EUC", "半角カナ", "桁", "カラム", "バイト", NCHAR/DBCS directives, "SOSI"), and how Cobaltite's MF reading should count them; (2) Pro*COBOL: bug 1885390 text and any Japanese Oracle note on 半角カナ/EUC in Pro*COBOL source; (3) IBM Enterprise COBOL (DBCS source columns) only as context. Record every place searched in evidence.md en/zh/ja; recommend keep the refusal or count bytes. Branch from main. Save found pages to reference/ (not committed) and list them in Notes. Commit with the trailer.

## Time
- 2026-12-22 03:25 → (open) manual-researcher

## Log
- 2026-12-22 03:25 manual-researcher: started; worktree ../koopa-rs-t0154-euc-kana created from 0cd0f0586
- 2026-12-22 03:35 manual-researcher: VC 11.0 ja: FLAGEUC HRCDRHCDIRCH msg 1092 (SJIS kana expands to 2 bytes in EUC, source no longer compiles), variable format HRLHLHINTR01U999 (250 single-byte / 125 double-byte chars), free HRLHLHINTR01U008 (256 bytes); progress 30% (step 1 of 3 of the brief half done)

## Result

## Notes for others
