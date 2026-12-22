---
id: T0238
title: "Downstream uses Micro Focus COBOL 3.2J: what Cobaltite knows of 3.2 (MFLEVEL 10), what manuals exist, what is missing"
owner: manual-researcher
priority: high (user 2026-12-23: 下游用的mf 3.2j)
size: M
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0238-mf-3-2j-research
branch: t0238-mf-3-2j-research
depends: []
claims: [docs/evidence.md (MF 3.2 section), docs/dialect-versions.md (3.2 rows), reference/micro-focus/ (new 3.2 pages)]
evidence: [docs/dialect-versions.md lines 83, 175, 266 (COBOL 3.2 = MFLEVEL 10; reserved words via COBOL for UNIX HP MPE/iX 5.0 Appendix D); reference/micro-focus/cobol-for-unix-hp-mpeix-5.0, cobol-4.0.5-dgux, object-cobol-4.1*]
commits: []
updated: 2026-12-23 01:53
---

## Brief

The user's downstream indexer works on code for Micro Focus COBOL 3.2J (Japanese edition). Establish: (1) which product 3.2J is (platform, year, Japanese distributor, relation to COBOL 3.2 / MFLEVEL 10 / COBOL for UNIX), (2) which manuals of 3.2 or 3.2J exist in reference/ or can be found online (amc.rocketsoftware.co.jp, Wayback, bitsavers, Japanese sources; Japanese search terms), (3) how Cobaltite treats 3.2 today (dialect/version settings, MFLEVEL"10", reserved words, directive defaults, DBCS/NCHAR/Japanese features such as PIC N and the JAPANESE directive), and (4) the gaps that matter for reading, analysing (CFG/DFD) and running 3.2J programs, ranked. Download what is found into reference/ (README row, SHA256SUMS line), record every search in docs/evidence.md. Output: a short gap list in the Result with proposed follow-up tasks and sizes; docs changes en/zh/ja where facts are established. No code.

## Time
- 2026-12-23 01:53 → (open) manual-researcher

## Log

- 2026-12-23 pm: created from the user's note; dispatched.

## Result

## Notes for others
- 2026-12-23 pm: user: platform is UNIX, Solaris; relayed to the researcher (byte order, EUC-JP vs Shift_JIS).
