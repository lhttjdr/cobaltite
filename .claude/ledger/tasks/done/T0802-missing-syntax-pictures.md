---
id: T0802
title: Micro Focus - fetch the syntax pictures which pages of older editions name but reference/ lacks (7,634 in 40 editions, 1,449 names)
state: merged
priority: medium
owner: manual-researcher
size: M
estimate_h: 1.5
progress: 100
actual_min: 24
finished: 2026-12-27 08:18
started: 2026-12-27 04:35
depends: [T0763]
claims: [reference/README.md, reference/SHA256SUMS]
commits: [def1bc373]
---

## Brief

List: `C:/Users/lhttjdr/.cobaltite/missing-pictures.tsv` (edition, picture, one page which names it), made from the pages by script. 7,422 of them have a picture of the same name in another edition, which may differ. Fetch each from the place where its edition came from (README of reference/), then other mirrors and archives; file, checksums, S3. Then a table per edition: found, not to be had (404), same bytes as another edition. A picture which differs from what the specs hold is a finding.

## Time

- 2026-12-27 04:35 → 04:41 (usage limit) manual-researcher (6 min)
- 2026-12-27 08:01 → 08:18 manual-researcher (17 min)
- 2026-12-27 09:55 → 09:56 runtime-engineer (1 min)

## Log

- 2026-12-27 04:35 pm: created; asked by the user (are the syntax diagrams all saved).

- 2026-12-27 08:18 manual-researcher: CDX of all folders listed, amc and Rocket fetched, 1,501 pictures filed, byte and ink comparison, 17 pairs read by eye.
- 2026-12-27 10:28 runtime-engineer: committed; conflicts in SHA256SUMS solved by path, all new lines checked against the files after T0799 (three sources.tsv have the state of T0799).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

7,634 named, 1,501 found, 6,133 not to be had. Patch `C:/Users/lhttjdr/.cobaltite/patches/T0802.patch` (README, SHA256SUMS; on top of T0791.patch); all its checksums verified; S3 synced. No cargo test run.

"Same bytes" = of those found, how many have the bytes of a picture in another edition here (pictures found today included).

| Edition | Named | Found now | Not to be had | Same bytes |
| --- | --- | --- | --- | --- |
| mainframe-express-3.0 | 830 | 0 | 830 | - |
| net-express-3.0 | 525 | 0 | 525 | - |
| net-express-5.1-wp1 | 475 | 474 | 1 | 473 |
| server-express-5.1-wp2 | 475 | 473 | 2 | 473 |
| net-express-5.0 | 466 | 0 | 466 | - |
| server-express-5.0 | 458 | 0 | 458 | - |
| object-cobol-developer-suite-4.1.40 | 385 | 0 | 385 | - |
| net-express-4.0 | 375 | 0 | 375 | - |
| server-express-2.2-sp1 | 365 | 0 | 365 | - |
| server-express-1.0 | 340 | 0 | 340 | - |
| net-express-3.1 | 316 | 0 | 316 | - |
| object-cobol-4.1.20-unix | 314 | 0 | 314 | - |
| object-cobol-4.1 | 310 | 0 | 310 | - |
| server-express-2.0 | 299 | 0 | 299 | - |
| enterprise-developer-2.1-en | 282 | 281 | 1 | 280 |
| mainframe-express-2.5-sp1 | 275 | 0 | 275 | - |
| server-express-2.0.11-sp1 | 253 | 0 | 253 | - |
| server-express-4.0-sp2 | 195 | 186 | 9 | 185 |
| server-express-4.0 | 126 | 0 | 126 | - |
| studio-enterprise-edition-6.0-unix | 113 | 0 | 113 | - |
| object-cobol-developer-suite-4.2 | 93 | 0 | 93 | - |
| net-express-6.0 | 79 | 0 | 79 | - |
| net-express-5.0-ws3 | 68 | 0 | 68 | - |
| server-express-5.1 | 48 | 0 | 48 | - |
| studio-enterprise-edition-6.0-sp1-unix | 21 | 0 | 21 | - |
| enterprise-developer-11.0-ja | 19 | 19 | 0 | 0 |
| enterprise-developer-8.0-en | 12 | 12 | 0 | 12 |
| visual-cobol-9.0-en-unix | 12 | 0 | 12 | - |
| enterprise-developer-7.0-en | 9 | 9 | 0 | 9 |
| server-express-4.0-sp1-ja | 9 | 0 | 9 | - |
| visual-cobol-8.0-en | 9 | 9 | 0 | 9 |
| enterprise-developer-2.2-u2-ja | 8 | 6 | 2 | 6 |
| enterprise-developer-2.3-ja | 8 | 7 | 1 | 7 |
| server-express-5.0-ja | 8 | 0 | 8 | - |
| server-express-5.1-ja | 8 | 0 | 8 | - |
| enterprise-developer-2.2-ja | 7 | 1 | 6 | 1 |
| enterprise-developer-2.2-u1-ja | 7 | 7 | 0 | 7 |
| visual-cobol-7.0-en | 7 | 7 | 0 | 7 |
| enterprise-developer-5.0-ja | 6 | 0 | 6 | - |
| visual-cobol-6.0-en | 6 | 0 | 6 | - |
| t0172 | 5 | 5 | 0 | 0 |
| reuze-developer-6.0d | 2 | 0 | 2 | - |
| t0346 | 2 | 2 | 0 | 1 |
| enterprise-developer-2.1-ja | 1 | 1 | 0 | 1 |
| studio-enterprise-edition-6.0-win | 1 | 0 | 1 | - |
| visual-cobol-11.0-ja | 1 | 1 | 0 | 0 |
| visual-cobol-2.3-ja | 1 | 1 | 0 | 1 |

Why not to be had: Wayback editions, no capture (CDX of each folder; the 16 of Object COBOL 4.1 it lists are web pages); amc, Rocket, REUZE, 404 (those of SE 4.0 SP1, 5.0, 5.1 ja, ED 5.0 ja and REUZE known from the README, not asked again); Studio 6.0 SP1 UNIX, beyond the cut of the CHM.

Candidates (read by eye beside the picture of 3.0 ja or SE 4.0 SP1, not beside the text of the spec). NE51 = net-express-5.1-wp1 and server-express-5.1-wp2, same bytes, level 12.

Other syntax:
- lhpdf810 (page lhpdf804, NE51), spec GUID-53ED6D97@3.0: CALL without arithmetic-expression in BY CONTENT and BY VALUE; BY VALUE integer-1 [SIZE IS integer-2], not literal-5.
- lhpdf413 (lhpdf40q, NE51), GUID-2A637728@3.0: USAGE with CHARACTER, class-name, CONDITION-VALUE, DECIMAL, OBJECT, STRING, EVENT, marked .NET; SE 4.0 SP1 has none of them.
- lhpdfb18 (lhpdfb01, NE51), GUID-4FAFD785@3.0: PERFORM VARYING identifier-8 THROUGH identifier-9 only; no THRU, KEY, VALUE, USING, AS.
- lhpdfc50 to lhpdfc53 (lhpdfc03, NE51), GUID-C49355E8, 924AD690, 7E83ECBD, CAD90412 @3.0: SET with TO only, no "="; c51 literals only; c53 one receiving identifier.
- lhpdfx03 (lhpdfx03, NE51), CLASSIDID2010IMG@3.0-4.0: CLASS-ID without STATIC, PUBLIC, INTERNAL, IMPLEMENTS; with CUSTOM-ATTRIBUTE IS (.NET).
- lhxmls01 (lhxmls01, SE 4.0 SP2), HRLHLHXMLS01IMG: no [NOT] LINE ADVANCING, no CHECK VALIDITY.
- lhpdf830 (NE 5.1 WP1 only): DISPLAY SUBWINDOW / WINDOW, no spec of this number.

Same syntax, other boxes or redrawn: lhpdf111 and lhpdf201 (.NET only, no JVM), lhpdf114, lhpdf116, lhpdfb17 (RAISE, .NET), lhpdfc10 (VSC2 only), HRLHLHPDF907IMG of the English 2.1. lhpdfc55 (NE 5.1 WP1) has the bytes of the English 2.1.

Same bytes as the SE 4.0 SP1 pictures which T0491 lists as differing: lhpdf204, 607, 903 in NE51; lhpdf204, 309, 413 in SE 4.0 SP2 (607 in ED 2.1 to 2.2 U1 ja too).

## Notes for others

- docs/evidence is outside the claims: the search record is the last new row of reference/README.md ("no file: pictures of the older editions"). mf-old-manuals-download in docs/evidence/micro-focus.md can link it.
- Mainframe Express 3.1 (www.microfocus.com/documentation/MainframeExpress/mx31/) is an edition reference/ lacks; 96 pages or files are captured, 4 of them pages lh*, and pictures lhclan03, lhclan37, lhrwri05.
- SHA256SUMS: 16 existing lines of sources.tsv files are replaced; another patch which touches them conflicts there.
- 2026-12-27 08:04 pm: please file the page "Manipulating Bits" too (Visual COBOL 11.0, uyr1742952957772; HHPTCHPTIP05).
