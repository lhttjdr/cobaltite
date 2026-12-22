---
id: T0173
title: "MF ++INCLUDE column conflict: fetch VC 12.0 pages; TRUNCINC first-line rule; pin BASIS in fixed format"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 0.4
actual_min: 22
progress: 100
state: running
worktree: ../koopa-rs-t0173-include-truncinc
branch: t0173-include-truncinc
depends: [T0167, T0122]
claims: [crates/cobaltite-rules options.rs TRUNCINC, MF include specs/tests, docs evidence.md#micro-focus-include-column]
evidence: [HETE0En8QamYlmViTKEfDA (VC 12.0, ++INCLUDE column 8), J4cMXaAKOg3eOwXUuYa1dg (VC 12.0 PANVALET, Area A or B), BRiMJM_KwBhc0QKOTiep9A (VC 12.0 TRUNCINC, $SET Initial), lEF4ca4sYyeWktZC6C4gow (VC 12.0 Key to Compiler Directives), HRCDRHCDIRCC (VC 11.0 ja), SE 4.0 SP2 cyadir.htm + classic/lrcomp.htm 18.4.2]
commits: []
updated: 2026-12-22 07:06
---

## Brief

From the T0167 re-review (tasks/done/T0167-…md Log 05:58, after merge): (1) download the VC 12.0 PANVALET page J4cMXaAKOg3eOwXUuYa1dg and any 12.0 ++INCLUDE page, search the web/Wayback, record in evidence.md#micro-focus-include-column; if a later page settles area A/B vs column 8, hand an edit to grammar-engineer. (2) TRUNCINC may only be set on the first line (HRCDRHCDIRCC?) — not enforced; check the page, then a small rules/test change. (3) Optional: pin `BASIS "CB1.cpy"` and `000100 INSERT` in fixed format in crates/cobaltite-parser/tests/dialects.rs. Start after T0167 is merged.

PM 2026-12-22: research part only; no doc/code edits; downloads into reference/ of main checkout, uncommitted.

## Time
- 2026-12-22 06:44 → 07:06 manual-researcher (22 min)

## Log
- 2026-12-22 06:44 manual-researcher: started (research only, per PM brief).
- 06:50 VC 12.0 toc.tsv: PANVALET J4cMXaAKOg3eOwXUuYa1dg, LIBRARIAN aDdDKFRpe93Kz7gBpzY9Rg, PANVALET-INCLUDES-IN-COMMENTS V0IyTIgAqQoj6LDYUYb8ZQ, TRUNCINC BRiMJM_KwBhc0QKOTiep9A, INC-FORMAT _cYfNJazMvRQHFyg3MdgNg, Key to Compiler Directives lEF4ca4sYyeWktZC6C4gow; all fetched (HTTP 200) from the khub API, map kqSEc7PNreRDjTSXypD2pg. ++INCLUDE/-INC statement pages (HETE0En8…, E9Gub0…, Qyk0Lo…) were already local.
- 06:55 conflict persists in 12.0: HETE0En8 column 8, J4cMX Area A or Area B. Same in SE 4.0 SP2 (classic/lrcomp.htm 18.4.2 カラム8; cyadir.htm PANVALET 領域 A または領域 B).
- 06:58 TRUNCINC: 12.0 "$SET: Initial"; Key page defines Initial; VC 11.0 ja HRCDRHCDIRCC "$SET： 最初の行" is the translation of Initial; SE 4.0 SP2 has no TRUNCINC (TRUNCCOPY covered ++INCLUDE names, $SET 最初の行).
- 07:00 rules: options.rs:3278 gives TRUNCINC Effect::None, so a late $SET passes `does_same` (options.rs:1225) and is silently taken; range 8..255 already refused (options.rs:3277, test 3590).
- 07:02 Wayback: availability API returned a VC 6.0 snapshot of HRCDRHCDIR93, but the CDX API and the snapshot fetch answered 503 "Temporarily Offline". ED 12.0 MFA "About Panvalet/Librarian" pages (docs-be bundle enterprisedevelopereclwin_ug_120, lbg1742952302685_1, zhg1742952303201_1, ecq1742952302600_1) fetched: Mainframe Access installation, no column rule; not kept.
- 07:04 reference/: 6 pages copied into micro-focus/visual-cobol-12.0-en/, 6 lines in sources.tsv, 6 SHA256SUMS lines, 1 README row (after line 94). Not committed.
- 07:10 background scan of reference/micro-focus finished: the English "contiguous sequence of upper-case characters starting in Area A or Area B" wording appears only in the PANVALET directive pages (cyadir of OC 4.1, OCDS 4.1.40 and 4.2, SE 1.0, 2.0, 2.0.11 SP1, 2.2 SP1; VC 12.0 J4cMXaAKOg3eOwXUuYa1dg), never in a Language Reference. The conclusion is unchanged.

## Result

### Conclusions

1. **++INCLUDE column: still contradictory in the latest manual (12.0); no page resolves it.** Keep the current choice (column 8 taken, other columns refused with both page IDs), and update the cited IDs to 12.0.
   - Visual COBOL 12.0 for Eclipse (Windows), The ++INCLUDE Statement, HETE0En8QamYlmViTKEfDA: "++INCLUDE must begin in column 8, must be in upper case and must be followed by one or more spaces."
   - Visual COBOL 12.0 for Eclipse (Windows), PANVALET, J4cMXaAKOg3eOwXUuYa1dg: "The string ++INCLUDE must be written as a contiguous sequence of upper-case characters starting in Area A or Area B, followed by one or more spaces, and then, on the same line, by the name of a file containing COBOL source." ($SET: Any; default NOPANVALET.)
   - VC 12.0 PANVALET-INCLUDES-IN-COMMENTS, V0IyTIgAqQoj6LDYUYb8ZQ: "This directive controls whether ++INCLUDE statements in comments are actioned or not." No column. ($SET: Any; default PANVALET-INCLUDES-IN-COMMENTS.)
   - Server Express 4.0 SP2 (Japanese, local): classic/lrcomp.htm 18.4.2 "++INCLUDEはカラム8から書き始め"; cyadir.htm PANVALET "文字列 ++INCLUDE は、領域 A または領域 B から記述し". Same split as OC 4.1 and VC 11.0.
   - For comparison, -INC agrees on both pages: E9Gub0QV2IfurLXDqffFSw "-INC must begin in column 1"; LIBRARIAN aDdDKFRpe93Kz7gBpzY9Rg "starting in column 1".
2. **TRUNCINC may be set only in a $SET before the first line of COBOL code.**
   - VC 12.0 TRUNCINC, BRiMJM_KwBhc0QKOTiep9A: "$SET: Initial"; "Value between 8 and 255 inclusive"; default TRUNCINC"10".
   - VC 12.0 Key to Compiler Directives, lEF4ca4sYyeWktZC6C4gow: "\"Initial\" in this entry means it is only allowed on a $SET statement before the first line of COBOL code."
   - VC 11.0 (ja) HRCDRHCDIRCC: "$SET： 最初の行" (translation of Initial); SE 4.0 SP2 cyadir.htm key: "「最初の行」と記されている場合は、COBOL のコードの第 1 行目の前の $SET 文でのみ使用可能".
   - Current code: the range is already refused (options.rs:3277); a late `$SET TRUNCINC"12"` or `NOTRUNCINC` is accepted silently, because its Effect::None makes `does_same` true (options.rs:1225), while dialects.rs:468 still applies it to later ++INCLUDE lines. That is the defect.

### Edit list for grammar-engineer

- crates/cobaltite-rules/src/options.rs ~1218-1224: treat TRUNCINC/NOTRUNCINC like DIALECT (an "Initial" directive refused when `is_late`, even if it changes no setting). Message: `which is not before the first line of COBOL code (BRiMJM_KwBhc0QKOTiep9A; Initial: lEF4ca4sYyeWktZC6C4gow)`. (Generalising to a list of Initial-only directives with no Effect is optional.)
- options.rs tests (near 3590 or 4166): new test `truncinc_only_before_the_first_line_bri_mjm` (names BRiMJM_KwBhc0QKOTiep9A and lEF4ca4sYyeWktZC6C4gow): `TRUNCINC"12"` and `NOTRUNCINC` at Place::BetweenPrograms and Place::InProgram are refused with that message; at Place::BeforeAll, accepted.
- crates/cobaltite-parser/tests/dialects.rs (~840): a source with `$SET TRUNCINC"13"` after the IDENTIFICATION line reports the refusal and does not change the ++INCLUDE name cut (still 10).
- crates/cobaltite-grammars/src/dialects.rs:468: no silent fallback; the rules refusal stops it. Either leave it or make the filter `(8..=255)` to match. Comment cites BRiMJM_KwBhc0QKOTiep9A.
- copy_include.rs:265-268 and :287 and dialects.rs test :856: add the 12.0 IDs next to the old ones: "HRLHLHCOMP0I; HETE0En8QamYlmViTKEfDA of Visual COBOL 12.0" and "HRCDRHCDIR93; J4cMXaAKOg3eOwXUuYa1dg of Visual COBOL 12.0". No change in behaviour.
- Check, and add a test for, ++INCLUDE starting in area B (e.g. column 12) of a non-comment line under PANVALET. It should get the same refusal as the comment line (both page IDs), not a silent include or an unexplained parse error. Name the test after HETE0En8QamYlmViTKEfDA / J4cMXaAKOg3eOwXUuYa1dg.
- docs/evidence.md#micro-focus-include-column (+ zh, ja): replace the last bullet ("no later English page … not downloaded") with: VC 12.0 HETE0En8QamYlmViTKEfDA (column 8) and J4cMXaAKOg3eOwXUuYa1dg (Area A or B) keep the conflict; SE 4.0 SP2 lrcomp 18.4.2 / cyadir likewise; plus the search record below. Add a TRUNCINC paragraph (Initial; BRiMJM_KwBhc0QKOTiep9A, lEF4ca4sYyeWktZC6C4gow; HRCDRHCDIRCC). The compatibility.md LIBRARIAN/PANVALET/TRUNCINC rows (en/zh/ja) cite the 12.0 IDs. Afterwards run `cargo test -p cobaltite-rules --test manual_pages`. The new IDs need the tests above, or `cited_pages_are_tested` fails.
- reference/ (main checkout, uncommitted, commit together with the docs): micro-focus/visual-cobol-12.0-en/{J4cMXaAKOg3eOwXUuYa1dg,aDdDKFRpe93Kz7gBpzY9Rg,V0IyTIgAqQoj6LDYUYb8ZQ,BRiMJM_KwBhc0QKOTiep9A,_cYfNJazMvRQHFyg3MdgNg,lEF4ca4sYyeWktZC6C4gow}.html, sources.tsv (+6), SHA256SUMS (+6), README.md (+1 row after line 94).
- Item (3) of the brief (BASIS in fixed format) was not part of this research; it is still open for grammar-engineer.

### Search record (for docs/evidence.md, 2026-12-22)

- docs.rocketsoftware.com khub API, map kqSEc7PNreRDjTSXypD2pg (VC 12.0 Eclipse Windows): 6 pages above, HTTP 200, downloaded.
- reference/micro-focus/visual-cobol-12.0-en: ++INCLUDE HETE0En8QamYlmViTKEfDA, -INC E9Gub0QV2IfurLXDqffFSw, mechanisms Qyk0LoS2MjdG05XI3KNDXQ (already local).
- reference/micro-focus/server-express-4.0-sp2 (Japanese): cyadir.htm (PANVALET, LIBRARIAN, key; no TRUNCINC, TRUNCCOPY covers ++INCLUDE names), classic/lrcomp.htm 18.4.2.
- Local English sets: Mainframe Express 3.0 and Net Express 5.1 WP1 repeat "must begin in column 8". No local page in any version takes one side against the other.
- docs-be.rocketsoftware.com, bundle enterprisedevelopereclwin_ug_120: About Panvalet / About Librarian / Panvalet (MFA installation). No column rule.
- Wayback: availability API listed a 2025-10-06 snapshot of microfocus.com/documentation/visual-cobol/vc60/EclWin/HRCDRHCDIR93.html, but the CDX and the snapshot fetch answered 503 "Temporarily Offline". Retry later. It is not needed, because 12.0 already says the same.

## Notes for others
- PM: the edit list above goes to grammar-engineer (rules + parser tests + evidence/compatibility docs, three languages). The reference/ files in the main checkout are uncommitted and should go into that commit.
- 2026-12-22 PM: research done (Result). Implementation by grammar-engineer after T0122 merges (both edit cobaltite-rules options.rs). Registration saved as tasks/T0173-reference-registration.patch (main restored); apply in the branch. Include brief item (3) BASIS fixed-format pins.
