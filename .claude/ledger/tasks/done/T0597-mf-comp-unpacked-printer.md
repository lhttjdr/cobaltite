---
id: T0597
title: "COMP"UNPACKED" decision and ASSIGN-PRINTER"" (R4)"
owner: manual-researcher
priority: high
size: S
estimate_h: 2
actual_min: 19
progress: 100
state: merged
worktree: ../koopa-rs-t0597-mf-comp-unpacked
branch: t0597-mf-comp-unpacked
depends: T0592
commits: [07d1ef498, cd49b6626]
updated: 2026-12-26 00:48
claims: docs/evidence/micro-focus.md, reference/
---

## Brief

UDI016: RM User Guide 12 App. C (00h-09h digits, sign 0Ch/0Dh) vs ED 12.0 COMP page (display representation) disagree; settle or register. ASSIGN-PRINTER"" from sej1742953123279. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time
- 2026-12-26 00:26 → 2026-12-26 00:43 manual-researcher (17 min)
- 2026-12-26 00:47 → 2026-12-26 00:48 manual-researcher (2 min, review fixes)
- 2026-12-26 00:44 → 2026-12-26 00:46 reviewer (2 min)
- 2026-12-26 00:49 → 2026-12-26 00:49 reviewer re-review (2 min)

## Log

- 2026-12-26 pm: created from T0592's split.

- 2026-12-26 00:26 manual-researcher: started; reading T0592 Result and micro-focus.md.

- 2026-12-26 00:43 manual-researcher: local evidence: ASSIGN-PRINTER empty value `()` in OC 4.1, SE 1.0-5.1, ED 2.1-2.3 (cyadir, HRCDRHCDIR1E), `""` in syntax from ED/VC 2.3U1 to 12.0 (comment still `ASSIGN-PRINTER()`); COMP"UNPACKED": ldo1742952238637 / BKCGCGRMDF (ED 2.2-12.0) "all data types behave in the same way that they do in RM/COBOL", HRLHLHDRMF01/zwz "version 12 of RM/COBOL" -> RM UG 12 App. C; SE 4.0 SP2 cgrmdf and COBOL 3.2 compat guide p.32 describe RM COMP digits 00h-09h. progress 50% (evidence found; web search, docs, commit left).

- 2026-12-26 00:43 manual-researcher: browser search (Yahoo! JAPAN EN/JA/ZH works; Bing off-topic/no results; DuckDuckGo challenge, Google 429, not bypassed); stored BKCGCGRMDF of ED 2.2/2.3/2.3U1/3.0 (amc); docs en/zh/ja; commit 07d1ef498. progress 100% = all brief steps done. No build (evidence/ is not scanned by manual_pages).

- 2026-12-26 00:48 manual-researcher: review fixes (en/zh/ja): RM UG COMPUTATIONAL-VERSION p. 318; UDI016 conflict named ("display representation" literally 30h-39h; 00h-09h an inference from ldo/BKCGCGRMDF + HRLHLHDRMF01 version 12 + RM UG App. C); conclusion scoped to 2.3U2 on (ED 2.2 HRLHLHDRMF01 names RM/COBOL 2.0); `""` spelling: ED 2.3U1+, VC 2.3U2+. Commit cd49b6626.

## Result

Commit 07d1ef498 on t0597-mf-comp-unpacked (docs + reference rows only, no code).

Q1 COMP"UNPACKED" (UDI016): SETTLED. Digits 00h-09h one per byte; signed: trailing sign byte 0Dh minus, 0Ch plus; unsigned: no sign byte.
- ldo1742952238637 (ED 12.0) / BKCGCGRMDF (ED 2.2-3.0 en, ja 5.0-11.0): with DIALECT"RM" "all data types behave in the same way that they do in RM/COBOL"; COMP directive preserves RM COMP behaviour.
- zwz1742952253654 (12.0) / HRLHLHDRMF01 (2.3-11.0): "version 12 of RM/COBOL" -> RM/COBOL UG 12 App. C pp. 461-462 (0Dh/0Ch; 0Bh only with COMPUTATIONAL-VERSION=RMCOBOL2/RMCOS, p. 317, which MF never names).
- zms1742952256573 / HRCDRHCDIR1Z: layout (one digit per byte, trailing sign byte); sjz1742952238557 / GUID-DE0AF376: COMP"UNPACKED" defines the data format of unconverted RM files.
- Older MF books (SE 4.0 SP2 cgrmdf; COBOL 3.2 compatibility guide pp. 32, 102) confirm digits 00h-09h, describe RM/COBOL 2 sign 0Bh for the old RM directive; later pages win.
- Still unspecified: reading a sign byte other than 0Ch/0Dh, or digit bytes > 09h (invalid data) -> UDI016 should be re-worded to that case.

Q2 ASSIGN-PRINTER"": SETTLED. Empty value = ASSIGN TO PRINTER without a file name writes to a file named as the SELECT file name (as `select f assign to printer f`), truncated to the OS max length, no extension unless PRINT-EXT (HRCDRHCDIR58). Spelling: `()` in OC 4.1, SE 1.0-5.1, ED 2.1-2.3 (cyadir, rhcdir1e, HRCDRHCDIR1E); `""` in the syntax from ED/VC 2.3 Update 1 to 12.0 (HRCDRHCDIR1E, sej1742953123279), comments still say `ASSIGN-PRINTER()`. NOASSIGN-PRINTER: LST: (Windows); UNIX file LPT1 only in OC 4.1/4.2. Not told: letter case of the name, dd_ mapping.

Tests that should pin (implementation task, code outside claims): options.rs COMP"UNPACKED" accepted under DIALECT"RM"/alone with storage tests (S9(3)V99 -731.24 -> 07 03 01 02 04 0D; +123.4567 -> ...0C; unsigned no sign byte) naming ldo1742952238637, zwz1742952253654, zms1742952256573; refusal test for invalid sign/digit byte (UDI016 re-worded) at default and non-default level; ASSIGN-PRINTER"" from 2.3U1 and ASSIGN-PRINTER() for all versions: run test that ASSIGN TO PRINTER without name writes file named as the SELECT name, PRINT-EXT adds extension, filename in clause wins, naming sej1742953123279 / HRCDRHCDIR1E / HRCDRHCDIR58; refusal of ASSIGN-PRINTER"" before 2.3U1. micro_focus_defaults.rs line 182 and options.rs 4449/7136/7236 texts become wrong when implemented.

Docs: docs/{,zh/,ja/}evidence/micro-focus.md (new section #mf-comp-unpacked-assign-printer, line ~590 updated), docs/{,zh/,ja/}evidence/README.md (#mf-comp-unpacked-assign-printer-t0597); reference/README.md row, SHA256SUMS 4 lines. No compatibility table change (support unchanged).
Merge note: T0592 (ready-to-merge) also appends to the end of docs/*/evidence/{micro-focus,README}.md and reference/README.md: append-only conflicts, keep both.
## Notes for others
- 2026-12-26 00:24 pm: note from T0592 review: zms1742952256573 continues "one decimal digit per byte with a trailing sign byte" (same layout as RM UG 12 App. C); only the byte values (00h-09h vs display digits) are open.
- 2026-12-26 00:26 pm: when decided, also update docs/evidence/micro-focus.md list item ~line 590 (says the bytes of COMP"UNPACKED" are not told).
- 2026-12-26 00:26 pm: dispatched from origin/main.
- 2026-12-26 00:44 pm: 07d1ef498 verified; review dispatched; implementation -> T0603, T0604.

## Review (reviewer, 2026-12-26, 07d1ef498)

Verdict: MUST-FIX (2 small doc corrections; conclusions themselves hold).

Verified: 4 stored BKCGCGRMDF pages match their SHA256SUMS lines (sha256sum -c in main checkout reference/, 4/4 OK; files are gitignored as designed), each has a sources.tsv row, all from amc.rocketsoftware.co.jp; ED 3.0 page text matches the quote; RM UG 12 App. C pp. 461-462 match (0Dh/0Ch, 07 03 01 02 04 0D); HRLHLHDRMF01 names version 12 in ED 2.3/2.3U1/11.0; HRCDRHCDIR1Z has UNPACKED from 2.3U2, not 2.3U1; HRCDRHCDIR1E diagram is `()` in ED 2.3 and `""` in 2.3U1; en/zh/ja say the same; CJK spacing fine; no support claim, no code, compatibility table rightly unchanged; no todo.md item.

Must fix:
1. docs/{,zh/,ja/}evidence/micro-focus.md (RM UG bullet, "Chapter 10, p. 317" / 第 10 章第 317 页 / 第 10 章 317 ページ) and docs/{,zh/,ja/}evidence/README.md ("Chapter 10 p. 317"): COMPUTATIONAL-VERSION is on p. 318 of rm-cobol-12-users-guide.pdf (footer "RM/COBOL User's Guide 317" ends before the keyword; text runs to footer "318"). COMPUTATIONAL-TYPE spans 317-318. Cite p. 318 (or pp. 317-318).
2. Same section, first paragraph: the conflict that made UDI016 is not named. zms1742952256573 uses the same words "specifies display representation of the numeric value" for both DISPLAY and UNPACKED; read literally that means display digits (30h-39h). The text only says "The COMP page gives only the layout". Add one sentence saying the phrase, read literally, would mean display digits, and that the byte values 00h-09h are an inference (RM data types page "all data types behave ... as in RM/COBOL", plus HRLHLHDRMF01 "version 12", plus RM UG 12 App. C) that wins over the loose wording, backed by the "that is, one decimal digit per byte with a trailing sign byte" clause and the older MF books (01 02 03). en/zh/ja.

Doubts / minor (not blocking):
- BKCGCGRMDF of ED 2.2 is listed as support, but ED 2.2's HRLHLHDRMF01 names RM/COBOL Language Reference version 2.0 (whose plus sign is 0Bh), and COMP"UNPACKED" has no parameter page before 2.3U2. The 2.2/2.3/2.3U1 copies prove the sentence is old, not the bytes; consider saying the conclusion applies from 2.3U2 (where version 12 is named).
- ASSIGN-PRINTER paragraph says `""` from "Enterprise Developer and Visual COBOL 2.3 Update 1"; the evidence list has Visual COBOL from 2.3 Update 2 only.
- 2026-12-26 00:47 pm: review must-fix (page 318; name the "display representation" conflict; scope 2.3U2+; VC from 2.3U2) sent to author; goes to batch 277.

## Re-review (reviewer, 2026-12-26 00:49, 07d1ef498..cd49b6626)

Verdict: PASS. Both must-fixes and both doubts are addressed in en/zh/ja (6 doc files, nothing else): COMPUTATIONAL-VERSION cited at p. 318 (README: pp. 317-318); the "display representation" conflict of zms1742952256573 is named and 00h-09h is stated as an inference with its three pages plus the "that is" clause and the 01 02 03 of older books; the conclusion is scoped to 2.3 Update 2 on, and before that it is not settled (ED 2.2 HRLHLHDRMF01 = RM/COBOL 2.0, plus sign 0Bh); the VC "" spelling now starts at 2.3U2 (earliest VC set searched). The three languages agree; CJK spacing is right; the trailer is right.
- 2026-12-26 00:49 pm: re-review PASS; ready-to-merge at cd49b6626 (batch 277).
- 2026-12-26 01:06 pm: merged in batch 276 (main a480da89b).
