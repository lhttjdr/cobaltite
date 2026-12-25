---
id: T0618
title: "OpenTP1 manuals T0589 rests on (3000-3-D51-A0, D54-A0, D50-D0, D55-B0) into reference/; what changed in D55-B0"
owner: manual-researcher
priority: high
size: S
estimate_h: 0.8
actual_min: 9
progress: 100
state: merged
started: 2026-12-26 01:57
finished: 2026-12-26 02:07
commits: [46ab8c7c7, c498ba7da, 1fa8c7f6b]
updated: 2026-12-26 02:07
worktree: ../koopa-rs-t0618-opentp1-b0
branch: t0618-opentp1-b0
depends:
claims: reference/ (Hitachi OpenTP1), docs/evidence
---

## Brief

3000-3-D51-A0 (PROG0043, PROG0061) carries code of T0589 but is not in reference/; the same for D54-A0 and D50-D0 of its search record. T0589 also found a newer edition of the COBOL manual, 3000-3-D55-B0 (reference/ has D55-A0); 12 compared pages have the same text. Fetch all four into reference/ (README row, SHA256SUMS), compare the pages of D55-B0 that T0589 and T0607-T0611 rest on, and report differences as notes. No code.

## Time

- 2026-12-26 01:57 → 02:04 manual-researcher (7 min)
- 2026-12-26 02:04 → 02:05 manual-researcher (1 min)
- 2026-12-26 02:06 → 02:07 manual-researcher (1 min)

## Log

- 2026-12-26 01:55 pm: created from the T0589 report.
- 2026-12-26 02:04 manual-researcher: four PDFs fetched (HTTP 200, whole); all 216 HTML pages and the 32 figures of D55-A0 and D55-B0 compared; 46ab8c7c7 committed. Progress counted by the steps of the brief (4/4 manuals, comparison, notes).
- 2026-12-26 02:05 manual-researcher: at the PM's word D70-60 and D54-B0 added too, c498ba7da; sha256sum -c OK for all six; PRGC0125, 0135, 0153 the same in D54-A0 and -B0.
- 2026-12-26 02:07 manual-researcher: at the PM's word システム定義 D52-C0 and D52-D0 added, 1fa8c7f6b; sha256sum -c OK for all eight.

## Result

Commit 46ab8c7c7 in t0618-opentp1-b0: README rows and SHA256SUMS lines of hitachi/3000-3-{d50-d0,d51-a0,d54-a0,d55-b0}.pdf. The PDFs are in the main checkout's reference/hitachi/ (git ignores them); `sha256sum -c` OK for the four. No cargo test run.

D55-B0 (January 2026, 07-70) against D55-A0 (April 2024, 07-60), text without white space, spaces inside quoted literals, and figures:
- 4 of 216 pages differ: PCBL0002 (preface), PCBL0003 (change list), PCBL0014 (1.2.5(3), link the transaction control object before the OpenTP1 libraries), PCBL0209 (C structure dcmpsv_uoc_rtime: exec_time DCLONG up to 07-60, DCULONG from 07-70).
- Every other page has the same text and the same number, so the PCBL page IDs of T0589 and T0607-T0611 hold for both editions. All 32 figures are byte-identical.

Newer editions, added in c498ba7da at the PM's word:
- 3000-3-D70-60, TP1/NET/TCP/IP (07-70), PDF 30003D7060/A03D7060.PDF, TCPI0001 to TCPI0219; April 2026, beside -50.
- 3000-3-D54-B0, C reference, PDF 30003D54B0/A03D54B0.PDF. Pages PRGC0001 to PRGC0260 compared with A0: PRGC0002, 0003, 0014, 0092, 0256 differ; the pages T0589 cites (0125, 0135, 0153) do not. Pages after 0260 not compared.
- 404 on 2026-12-26: D51-B0, D50-E0, D55-C0 (PDF and first HTML page).

システム定義, added in 1fa8c7f6b: 3000-3-D52-C0 (July 2023) and -D0 (April 2024), both 07-60.
- DEFI0133: the same text in both. DEFI0138: the same but for thousands separators in four numbers (1024 / 1,024 and so on). Their figures are identical.
- 3000-3-D52-E0 (January 2026, 07-70) is on the site too (PDF 30003D52E0/A03D52E0.PDF), not added. The `atomic_update` entries of DEFI0133 (default Y) and DEFI0138 are the same there. Elsewhere DEFI0133 leaves out the defaults of nine operands, and DEFI0138 lists more characters that the name of a UAP shared library must not have.

## Notes for others

- T0589: DEFI0133 and DEFI0138 can both be cited from one edition, D52-D0: `atomic_update` is the same in C0, D0 and E0.
- PM: say if 3000-3-D52-E0 should go into reference/ as well.
- T0589, T0607, T0609, T0610, T0611: no difference in D55-B0 on your pages; nothing to change. Citing D55-B0 beside D55-A0 is safe.
- T0608: no difference in D55-B0 (PCBL0074-0105). In the TCP/IP manual D70-60 against the D70-50 you rest on, of TCPI0068-0086 only TCPI0072 (CBLDCMCF RESEND) differs: a heading "データ名6" is corrected to "データ名M6"; no rule changes.
- T0615 (DML): TCPI0090, SEND, the bit of データ名B that asks for the event of a completed send. D70-50: bit 2^4 on AIX and HP-UX, bit 2^12 on Linux and Windows (figures ZU040900, ZU040950). D70-60: bit 2^4 only, no OS named, although its products still include Linux and Windows. The change is deliberate: its change list (TCPI0003) says 「データ名Bの説明を変更した。」 for this SEND, without a reason. The later edition wins, so 2^4 on every OS.
- PM: docs/using/input/README.md and docs/dialects/compatibility/README.md (en/zh/ja) name D55-A0 as the edition; T0589 is changing them, so not edited here. docs/evidence of T0589 may say "all 216 pages compared, T0618" instead of the 12 pages.
- 2026-12-26 02:05 pm: checked 46ab8c7c7 + c498ba7da (README rows, 6 checksums OK); no code, no separate review. ready-to-merge.
- 2026-12-26 02:06 pm: T0589 now cites 3000-3-D52-C0 and -D0 too; sent back to add them.
- 2026-12-26 02:08 pm: 1fa8c7f6b checked; ready-to-merge. D52-E0 not added: nothing cites it yet (note in T0607).
- 2026-12-26 02:40 pm: merged in batch 277 (main c89bf5c76).
