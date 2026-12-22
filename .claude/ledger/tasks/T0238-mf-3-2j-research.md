---
id: T0238
title: "Downstream uses Micro Focus COBOL 3.2J: what Cobaltite knows of 3.2 (MFLEVEL 10), what manuals exist, what is missing"
owner: manual-researcher
priority: high (user 2026-12-23: 下游用的mf 3.2j)
size: M
estimate_h: 1.0
actual_min: 18
progress: 100
started: 2026-12-23 01:53
finished: 2026-12-23 02:11
state: review
worktree: ../koopa-rs-t0238-mf-3-2j-research
branch: t0238-mf-3-2j-research
depends: []
claims: [docs/evidence.md (MF 3.2 section), docs/dialect-versions.md (3.2 rows), reference/micro-focus/ (new 3.2 pages)]
evidence: [docs/dialect-versions.md lines 83, 175, 266 (COBOL 3.2 = MFLEVEL 10; reserved words via COBOL for UNIX HP MPE/iX 5.0 Appendix D); reference/micro-focus/cobol-for-unix-hp-mpeix-5.0, cobol-4.0.5-dgux, object-cobol-4.1*]
commits: [848d97602]
updated: 2026-12-23 02:11
---

## Brief

The user's downstream indexer works on code for Micro Focus COBOL 3.2J (Japanese edition). Establish: (1) which product 3.2J is (platform, year, Japanese distributor, relation to COBOL 3.2 / MFLEVEL 10 / COBOL for UNIX), (2) which manuals of 3.2 or 3.2J exist in reference/ or can be found online (amc.rocketsoftware.co.jp, Wayback, bitsavers, Japanese sources; Japanese search terms), (3) how Cobaltite treats 3.2 today (dialect/version settings, MFLEVEL"10", reserved words, directive defaults, DBCS/NCHAR/Japanese features such as PIC N and the JAPANESE directive), and (4) the gaps that matter for reading, analysing (CFG/DFD) and running 3.2J programs, ranked. Download what is found into reference/ (README row, SHA256SUMS line), record every search in docs/evidence.md. Output: a short gap list in the Result with proposed follow-up tasks and sizes; docs changes en/zh/ja where facts are established. No code.

## Time
- 2026-12-23 01:53 → 02:11 manual-researcher (18 min)

## Log

- 2026-12-23 pm: created from the user's note; dispatched.
- 2026-12-23 02:07 manual-researcher: identified 3.2 = Micro Focus COBOL V3.2.20 for Solaris 2.3/SPARC (typewritten.org release notes, 1994); its Language Reference is Issue 14 Apr 1994 = HP MPE/iX reprint (3kranger BB243390047); downloaded whole HP LR (87 p.), Additional Topics (71 p., ch. 6 NCHAR = Japanese extension), UG (73), Getting Started (52), Compat Guide (106), Sun 3.2 and DG/UX 3.2.20 notes into worktree reference/. Kanji-EUC / Kanji-SHIFTJIS PTI in cobver (main.1). MF Japan catalogue 1998 (Wayback) uses VnJ names (V3.1J for UNIX). Gaps found: JAPANESE class test gated MF>=19 (Cobol.kg:9085), INITIALIZE REPLACING NCHAR/JAPANESE missing (Cobol.kg categoryName), no MF:3.2 version (level 10 = OC4.1 table), NCHAR"1" refused, byte-order little-endian assumed. Progress 60% = steps 1-3 of brief done, docs+commit left.
- 2026-12-23 02:07 manual-researcher: edited docs/{,zh/,ja/}compatibility.md row 53 (evidence cell only; outside claims, no task claims it) because manuals were added to reference/ (docs.md rule).

## Result

- 2026-12-23 02:11 manual-researcher: commit 848d97602 (branch t0238-mf-3-2j-research): docs/{,zh/,ja/}dialect-versions.md new section "COBOL 3.2 and 3.2J" (anchor cobol-32-and-32j), evidence.md section mf-cobol-32j, compatibility.md row 53 evidence cell, reference/README.md 3 rows, SHA256SUMS +402 lines. No code, nothing built. Docs cite HRCDRHCDIR4J, HRLHLHEDBC01, HRLHLHEDBC0W (already tested) only outside compatibility*.md, so manual_pages is not affected; PM may run it anyway.
- What 3.2J is: Micro Focus COBOL 3.2 (1994, level 10, UNIX; V3.2.20 for Solaris 2.3 SPARC) in the Japanese edition of Micro Focus Japan (VnJ naming, catalogue 1999 lists V3.1J for UNIX). No 3.2J manual found; the English 3.2 books are: HP reprint LR Issue 14 Apr 1994 (= 3.2 LR), Additional Topics (ch. 6 NCHAR = Japanese extension), UG, GS, CG; Sun and DG/UX release notes. COBOL System Reference of 3.2 (directive defaults) not found.
- Gaps, ranked (proposed follow-ups): (1) grammar: class condition JAPANESE gated MF>=19 (Cobol.kg:9085) though in the NCHAR extension since 3.2 (additional-topics-49.htm; NE 5.0 lhedbc0u) - S, grammar+golden full; (2) grammar/interp: INITIALIZE REPLACING NCHAR/JAPANESE missing from categoryName (Cobol.kg ~6400; additional-topics-49, HRLHLHEDBC0W) - S; (3) version MF:3.2 (table MPE5.0 + TYPEDEF per changes.1; decide COMP-6, MODIFIED, INVOKED ER) and 3.2 defaults (MF10, lock_mode 2) - S-M; (4) Solaris preset: rules byte-order big-endian + platform unix, documented and tested (user-guide-23: COMP-X MSB first, COMP-5/POINTER native) - S; (5) NCHAR"1" still refused; only documented difference x"2020" -> one DBCS space (OC4.1 cyadir, HRCDRHCDIR4J); decide accept or keep refusing - M; (6) user input: their cobol.dir /  lines and the PTI line of /cobver (Kanji-EUC or Kanji-SHIFTJIS) - question.
- Tests that should pin these: JAPANESE class test at MF:10 with NCHAR (name additional-topics-49 / lhedbc0u); INITIALIZE REPLACING NCHAR (HRLHLHEDBC0W); MF:3.2 reserves TYPEDEF/REPEATED, not MODIFIED (changes.1, MPE5.0 Appendix D); COMP-5 big-endian under the Solaris rules (user-guide-23).

## Notes for others
- 2026-12-23 pm: user: platform is UNIX, Solaris; relayed to the researcher (byte order, EUC-JP vs Shift_JIS).
- 2026-12-23 02:11 manual-researcher: the downloaded files are git-ignored and exist only in the worktree reference/micro-focus/{cobol-3.2-sun,cobol-3.2.20-dgux,cobol-for-unix-hp-mpeix-5.0} (402 files); copy them to the main checkout reference/ when merging. Edited docs/{,zh/,ja/}compatibility.md row 53 outside claims (no task claimed it) because manuals were added.
- 2026-12-23 pm: 848d97602 verified; reference files copied to the main checkout (git-ignored); follow-ups T0239 (gaps 1-2), T0240 (gap 3), T0241 (gap 4) dispatched; gap 5 (NCHAR"1") waits for the user's cobol.dir. Review dispatched.
