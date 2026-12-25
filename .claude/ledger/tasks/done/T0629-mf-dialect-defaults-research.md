---
id: T0629
title: "DIALECT\"MF\": does it reset earlier COPYSEARCH, TRUNCINC, INC-FORMAT, NOPANVALET-INCLUDES-IN-COMMENTS (not named in its list)"
owner: manual-researcher
priority: high
size: S
estimate_h: 0.4
actual_min: 13
progress: 100
state: merged
worktree:
branch:
depends: T0606
claims: docs/evidence (search record only)
started: 2026-12-26 03:35
finished: 2026-12-26 03:48
commits: []
updated: 2026-12-26 03:48
---

## Brief

Seen in T0606: in cobaltite DIALECT"MF" drops an earlier setting of these four directives, which our MF list does not name. HRCDRHCDIR2P says the MF dialect sets directives to their defaults. Find for each version (2.3U2 first: downstream is COBOL Server 2.3J) what DIALECT"MF" sets, whether "to their defaults" covers directives outside the list, and what the page of each of the four says. A copybook taken from the wrong place would be a wrong result, so high. Conclusion with page IDs in the Result; the code fix, if any, is a new task.

## Time

- 2026-12-26 03:35 → 03:48 manual-researcher (13 min)

## Log

- 2026-12-26 03:35 pm: created from the T0606 report.
- 2026-12-26 03:48 manual-researcher: read lists, key and DIALECT pages of 2.1 to 12.0 and Server Express; the pages settle it (list only). Result and search record written; state review.

## Result

**Conclusion.** `DIALECT"MF"` (`"ROCKET"` since 11.0) sets the directives its page lists, and no others. None of the four is in that list in any version read, so an earlier setting of them stays. Cobaltite drops them: a defect in every version from 2.1 to 12.0. No page says in so many words "a directive outside the list is left alone"; this is a reading of the pages below, which agree with each other. No point of unspecified behaviour is needed.

Evidence:

- **The list.** HRCDRHCDIRB7: "If you set DIALECT"MF" the following Compiler directives are set", then the list. Read in Enterprise Developer 2.1 to 11.0 and Visual COBOL 2.3 to 11.0 (Japanese), Enterprise Developer 7.0 (English), Visual COBOL 12.0 (njl1742953110771_1, ROCKET), and rhcdirb7 of Server Express 4.0, 4.0 SP2, 5.0, 5.1, Net Express 5.0 and REUZE 6.0d. None names COPYSEARCH, TRUNCINC, INC-FORMAT or PANVALET-INCLUDES-IN-COMMENTS. All name `NOPANVALET`, `NOLIBRARIAN`, `NOTRUNCCOPY`, `COPYEXT`.
- **"some other directives".** HRCDRHCDIR0X (Key to Compiler Directives; 2.1, 2.3 Update 2, 7.0; 12.0 elu1742952258678; rhcdir0x of Server Express 4.0 SP2): "If you set the DIALECT directive to a particular value, some other directives are set to a value that overrides either the default, or any value to which you have the directives. Directives that are set by DIALECT are indicated by ( DIALECT )." The Default entry of none of the four has that mark. (The marks alone prove little: listed directives such as PANVALET and TRUNCCOPY lack it too.)
- **"to their defaults".** HRCDRHCDIR2P: "ALIGN"2 OPT" DIALECT"MF" This also sets ALIGN to ALIGN"8 OPT", since the MF dialect sets the directives to their default values" (7.0; 12.0 exs1742952208005_1). It explains ALIGN, which is in the list. The sentence is there from 2.3 Update 1 on; the pages of 2.1 to 2.3 and of Server Express do not have it. It is not literal either: the list has `DBCS"3"` where HRCDRHCDIR2I of 2.1 to 4.0 gives the default NODBCS.
- **DIALECT was a file of directives.** cyadir of Server Express 1.0, 2.0, 2.0.11 SP1 and 2.2 SP1, DIALECT: "DIALECT(dialect) is equivalent to USE(WB dialect.dir) in other Micro Focus COBOL systems". A USE file acts "as if they replace the USE or DIRECTIVES directive" (12.0 pjv1742952353084), so it changes only what it names.
- **COPYSEARCH names its dialect.** GUID-FBE3DF53, Dependencies: "DIALECT"RM" sets COPYSEARCH"RM" immediately" (seen in 5.0, 6.0, 7.0, 11.0; 12.0 qrl1742952256912_1). By HRCDRHCDIR0X this entry tells which other directives affect it; MF is not named.

What the code should do (`dialects.rs`, the `"MF" | "ROCKET"` branch, which builds on `WordDirectives::NONE`):

| Directive (field) | Page; default; since | After DIALECT"MF" |
| --- | --- | --- |
| COPYSEARCH (`copy_search`) | GUID-FBE3DF53; "MF"; 2.1 (2.1 to 4.0 describe only "MF") | keep the earlier value |
| TRUNCINC (`inc_names`) | HRCDRHCDIRCC; "10"; Server Express 5.0 | keep |
| INC-FORMAT (`inc_format_mainframe`) | GUID-EDF17D22, 12.0 lur1742953085237_1; "PC"; 9.0 | keep |
| NOPANVALET-INCLUDES-IN-COMMENTS (`no_panvalet_in_comments`) | GUID-5E14B067, 12.0 nux1742953113591_1; on; 7.0 | keep |

- The list does have NOPANVALET and NOLIBRARIAN, so the last three show only if PANVALET or LIBRARIAN is given again after DIALECT"MF". COPYSEARCH shows at once: a copybook can be taken from another folder.
- DIALECT"MF" after DIALECT"RM" leaves COPYSEARCH"RM", by the same rule.

Tests for the fix (each names HRCDRHCDIRB7 and HRCDRHCDIR0X, and the page of its directive):

1. `COPYSEARCH"RM-EXPANDED" DIALECT"MF"` finds WORK-X, beside `parser/tests/issues.rs:785`; also from outside the source, and with "ROCKET".
2. `TRUNCINC"13" DIALECT"MF" PANVALET` keeps 13; beside `parser/tests/dialects.rs:2512`.
3. `INC-FORMAT"MAINFRAME" DIALECT"MF" LIBRARIAN` is still refused (GUID-EDF17D22).
4. `NOPANVALET-INCLUDES-IN-COMMENTS DIALECT"MF" PANVALET` does not include from a comment line.
5. `DIALECT"MF" COPYSEARCH"RM-EXPANDED"` still counts, and `PANVALET DIALECT"MF"` still turns ++INCLUDE off.

No commits, no code, no docs changed.

### Search record, ready for docs/evidence/README.md

## Micro Focus: what DIALECT"MF" leaves alone (T0629, 2026-12-26)

`DIALECT"MF"` sets only the directives of its list (HRCDRHCDIRB7). COPYSEARCH, TRUNCINC, INC-FORMAT and PANVALET-INCLUDES-IN-COMMENTS are in none of the lists, so an earlier setting stays. No page says this in so many words; it follows from HRCDRHCDIR0X, HRCDRHCDIR2P and the pages of the directives.

- Local: HRCDRHCDIR2P, HRCDRHCDIRB7 and HRCDRHCDIR0X of `enterprise-developer-*-ja` and `visual-cobol-*-ja`; `other-books/t0420` (rhcdir2p, rhcdirb7); `reuze-developer-6.0d/t0424`; cyadir of Server Express 1.0 to 2.2 SP1.
- The sentence "the MF dialect sets the directives to their default values" (HRCDRHCDIR2P) is there from 2.3 Update 1 on, not in 2.1 to 2.3, nor in rhcdir2p of Server Express 4.0 to 5.1.
- `https://www.amc.rocketsoftware.co.jp/manuals/<edition>/<page>.html`:
  - GUID-FBE3DF53 (COPYSEARCH): 200 for ED21, ED22, ED22U1, ED22U2, ED23, ED23U1 (`html`), ED23U2, VC23U2, ED30 to ED110 (`Eclipse`). Only "MF" is described up to 4.0; "RM" and "RM-EXPANDED", with the dependency on DIALECT"RM", in 5.0 and later.
  - GUID-5E14B067 (PANVALET-INCLUDES-IN-COMMENTS): 404 for 2.1 to 6.0, 200 for 7.0 to 11.0.
  - GUID-EDF17D22 (INC-FORMAT): 404 for 2.1 to 8.0, 200 for 9.0 to 11.0.
  - `mf-toc.html` in the folders `ED21/html`, `ED23/html`, `ED23U2/Eclipse` and `VC23U2/Eclipse`: 404.
  - rhcdircc (TRUNCINC): 404 for SE40SP2, 200 for SE50 and SE51.
- docs-be.rocketsoftware.com, `api/bundle/<bundle>/page/<page>`: `visualcobolvs_ug_120`, `enterprisedeveloper_dg4_70_html` and `visualcobol_dg2_70_html`.
- Not searched: search engines and knowledge bases, as the manuals agree.

## Notes for others
- 2026-12-26 03:48 manual-researcher: for the fix task. The same MF branch also drops the fields `window1`, `window1_color`, `prexml`, `basis` (PREPROCESS) and `mf_oo` (MF-OO). HRCDRHCDIRB7 has no PREPROCESS and no MF-OO, so by the same rule they should stay; their own pages were not read for this. Seen in the code, not run. T0606 has `dialects.rs` open with uncommitted work.
- 2026-12-26 03:49 pm: conclusion accepted; code and docs -> T0636.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
