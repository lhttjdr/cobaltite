---
id: T0038
title: "MF intrinsic functions of levels 13 to 15"
owner: manual-researcher
state: merged
priority: medium
size:
estimate_h:
actual_min: 50
progress: 100
started: 2026-12-25 18:14
finished: 2026-12-25 19:04
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-r0038-mf-functions
branch: r0038-mf-functions
depends: []
claims:
  - docs/evidence/micro-focus.md (+ zh, ja)
  - reference/README.md
  - reference/SHA256SUMS
evidence:
  - SX Remote Development Option help HRLHLHPDF795 (documentation.microfocus.com GUID-0E0191D8)
  - Studio EE 6.0 Windows HRLHLHPDF70Y
  - VC 2010 R4U1 release notes (R1-R3 features)
commits: [07e829269]
updated: 2026-12-25 19:04
---

## Brief

Blocked: no function list found for Net Express 5.1 WS2 to 6.0 SP1 / Visual COBOL R1 (evidence.md#mf-functions-13-15). Next lead: a complete copy of one of those CHMs or the Visual COBOL 1.0 Eclipse help jar. T0033 may bring it.

## Time
- 2026-12-25 18:14 → 2026-12-25 19:04 manual-researcher (50 min)
- 2026-12-25 19:06 → 19:09 reviewer (3 min; review of 07e829269)

## Log

- 2026-12-21 pm: entered from docs/todo.md; blocked: no function list found for Net Express 5.1 WS2 to 6.0 SP1 / Visual COBOL R1 (evidence.md#mf-functions-13-15). Next lead: a complete copy of one of those CHMs or the Visual COBOL 1.0 Eclipse help jar. T0033 may bring it.

- 2026-12-25 18:14 manual-researcher: started; read evidence/micro-focus.md#mf-functions-13-15; MCP browser shared with other sessions (another agent navigated it), so searches run in own headless Chromium 1255 (npx playwright)
- 2026-12-25 18:37 manual-researcher: Google 429, DDG captcha, Bing headless returns unrelated results; Yahoo! JAPAN works. AMC fixpacks: NX 5.1 J WP2-12 and SX 5.1 WS2-12 readmes list fixes only, no new functions; NX51Help.zip is NX 5.1 base (CHMs dated 2008). Wayback: supportline StudioServer60 CHMs (SEEUX60SP1, SEUX60SP1WS1, SEWin60SP1WS1, RS60SP1) cut at 1 MiB; VCEOSP2WS1.chm whole but product info only; Studio EE 6.0 SP2 WS2 release notes What's New: no COBOL functions; live microfocus.com doc paths redirect to opentext. progress 40 (leads walked: amc, rocket, wayback MF, engines partly)

- 2026-12-25 19:04 manual-researcher: found SX RDO help function table (56, = ED 2.1) and Studio EE 6.0 Win MOD page on Wayback documentation.microfocus.com; VC 2010 R4U1 release notes (R1-R3 features) and Studio EE 6.0 SP2 WS2 notes add no function; stored 9 files in reference/, rows + SHA256SUMS; evidence en/zh/ja; commit 07e829269. progress 100 (all leads of the brief walked)

- 2026-12-25 19:09 reviewer: review of 07e829269 (r0038): PASS. 9 SHA256SUMS lines verified (sha256sum -c) for the 5 README rows; all files are Wayback captures of documentation.microfocus.com, supportline.microfocus.com, www.microfocus.com, or oracle.com's own certification page (micro-focus/web/oracle-solaris11-applications.html, published by Oracle, not a mirror; the older files in web/ are not part of this commit). en/zh/ja parallel, conclusion first, lists. Only docs/evidence changed, so no page-ID test needed. Merge: docs clean with merge-1225q (batch 268); reference/SHA256SUMS conflicts only as end-of-file appends (keep both); no duplicate paths. Nit: todo.md T0038 item still says "searched again 2026-12-20".

## Result
Conclusion: still no list of the intrinsic functions of levels 13 to 15; the 56 of levels 12 and 16 stay (no change to code or rules). New support, all Wayback captures stored in reference/ of the main checkout:
- Server Express Remote Development Option help (documentation.microfocus.com "Micro Focus Developer", plugin GUID-0E0191D8-C39A-44D1-BA4C-D67107BAF784): HRLHLHPDF795 "Definitions of Functions" whole, 56 functions, same names as ED 2.1 HRLHLHPDF795. No version on its pages; Oracle Solaris 11 list names "Server Express Remote Development Option 1.0". Its HRCDRHCDIR4E has the Studio EE 6.0 SP1 wording (levels 1-12, default MF"12"); GUID-66FC2AD9-984E-43F6-BA62-79B09152AA41 mentions "the Server Enterprise Edition Documentation" -> Studio EE 6.0 generation; compiler level not stated. reference/micro-focus/server-express-rdo-1.0/.
- Studio EE 6.0 for Windows (level 14), studee60win HRLHLHPDF70Y "The MOD Function" under "Intrinsic Functions > Definitions of Functions" (same code as ED 2.1). reference/micro-focus/studio-enterprise-edition-6.0-win/.
- Release notes with no new intrinsic function: VC 2010 R4 Update 1 for VS ("Features Added in Visual COBOL 2010 R3/R2/R1"), Studio EE 6.0 SP2 WS2 "What's New"; amc Japanese readmes NX 5.1 WP2-12, SX 5.1 WS2-12 and their Eclipse AddPacks (fixes and IDE features only).
Tests to pin it: none new needed (no behaviour change). If the PM wants the RDO table pinned, a test in the MF function registry test naming "SX RDO HRLHLHPDF795 (GUID-0E0191D8)" could assert the level 13-15 set equals those 56 names; evidence docs are outside cited_pages_are_tested.
Docs: docs/evidence/micro-focus.md#mf-functions-13-15 (+ zh, ja); reference/README.md 5 rows; reference/SHA256SUMS 9 lines. Commit 07e829269 on r0038-mf-functions. No cargo run (docs only).
Searched without list: see the evidence section (engines: Google 429, Bing challenge, DDG captcha, Brave, Yahoo US failed; Yahoo! JAPAN answered; amc manuals/fixpacks/Eclipse51; Rocket Fluid Topics maps; Wayback documentation.microfocus.com sets, supportline StudioServer60/StudioEE CHMs cut at 1 MiB, locale paths; archive.org).

## Notes for others
- 2026-12-25 18:14 pm: re-searched with Playwright MCP (user 18:13), branch r0038-mf-functions.
- 2026-12-25 19:05 manual-researcher: claims updated to the real paths (docs/evidence.md is now docs/evidence/micro-focus.md + zh/ja; reference/README.md and SHA256SUMS as the brief allowed). docs/todo.md (not claimed) still names the old lead only; the PM may add the RDO table there. The Playwright MCP browser is shared between sessions: another agent navigated it mid-search, so this task used its own headless Chromium.
- 2026-12-25 19:07 pm: 07e829269 verified (5 files, +83); no list found, 56 stay. Review sent. todo line to be updated by T0555/docs.
- 2026-12-25 19:08 pm: review PASS; ready-to-merge at 07e829269 (SHA256SUMS append conflict: keep both). todo line 588 date nit left; item stays open (lead: a full CHM / VC 1.0 help jar).
- 2026-12-25 19:17 pm: in batch 269.
- 2026-12-25 19:41 pm: merged in batch 269 (main 88b4df16d).
