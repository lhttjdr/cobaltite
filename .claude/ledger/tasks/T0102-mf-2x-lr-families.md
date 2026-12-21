---
id: T0102
title: "MF 2.1–2.3: 55 Language Reference families without 2.x versions; re-check 80 before: lines; read lrpdf605/307/607, lrfrnt01"
owner: grammar-engineer
state: ready-to-merge
priority: high
size: L
estimate_h: 7
actual_min: 149
progress: 100
started: 2026-12-22 03:28
finished: 2026-12-22 06:33
worktree: ../koopa-rs-t0102-mf-2x-lr-families
branch: t0102-mf-2x-lr-families
depends: [T0036, T0165, T0167]
claims: [crates/cobaltite-parser/tests/diagrams/mf specs of LR families, diagrams.rs lists, docs/{,zh/,ja/}compatibility-notes.md micro-focus-2x, evidence.md T0037 section, syntax-diagrams overview]
  - crates/cobaltite-parser/tests/diagrams/mf/** (LR families)
  - docs/{,zh/,ja/}compatibility-notes.md: micro-focus-2x section
  - docs/todo.md: MF strict section
evidence:
  - docs/evidence.md (T0037 section on ED 2.1–2.3 English and managed pictures)
commits: [258078433, 8e5d6cc9a, f5f0d68cf]
updated: 2026-12-22 07:12
---

## Brief

Split from T0037 (first half reviewed separately; see tasks/T0037-mf-2x-partial.md Result and Notes for the counts). 55 Language Reference families with no 2.x versions and no before:, the re-check of 80 before: lines at 2.1–2.3, and the pages lrpdf605, lrpdf307, lrpdf607, lrfrnt01. Also bring the micro-focus-2x section of compatibility-notes.md (en/zh/ja) up to date (T0037 note). Never commit red; grammar changes need golden full, semantics+interp, NIST, regenerated overview. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:28 → 03:50 grammar-engineer (22 min)
- 2026-12-22 04:43 → 05:35 grammar-engineer (research, 52 min)
- 2026-12-22 05:56 → 06:33 grammar-engineer (implementation, 37 min)
- 2026-12-22 06:46 → 07:12 grammar-engineer (fix round, 26 min)
- 2026-12-22 06:35 → 06:45 reviewer (review of 8e5d6cc9a + merge fix of 258078433, 10 min)
- 2026-12-22 07:12 → 07:15 reviewer (re-review of f5f0d68cf, 3 min)

## Log

- 2026-12-21 23:48 pm: created (split of the rest of T0037)
- 2026-12-22 03:28 grammar-engineer: started; worktree created from main
- 2026-12-22 03:45 grammar-engineer: inventory (node script over mf/*.ebnf): 55 families lacking 2.1 without before: (10 non-GUID: BKUI 3, DRMF 4, PDF605, PDFC48, ITERATOR-ID; 45 GUID LR families: RM/COBOL chapter, JVM COBOL sections of the LR, U* functions 2.2U2, collections, type specifiers ...); 80 before: lines confirmed. Re-check finds lines whose value differs at 16-18 (XML GENERATE SUPPRESS from 2.2U2, CONSTANT from 2.2U1 with grammar mark MF>=17, ACCEPT format 6 first in 4.0, SET SIZE OF format 18 from 4.0). before: is not checked at partial levels today (diagrams.rs skips them): plan = check it there, and add 'accepted from <version>'. Size: estimate 1.4 h is far too small; remaining about 6-8 h (55 page comparisons by amc SHA-256, 80 lines, diagrams.rs change, EC2 rounds, docs en/zh/ja). progress 10% (inventory step of 5)

- 2026-12-22 03:50 grammar-engineer: amc comparison (curl, SHA-256 of the image of each 2.x page vs VC30/Eclipse) of the 55 families done; results in Result. Uncommitted in the worktree: diagrams.rs before: checked at partial levels, 'before: accepted from <version>', PARTIAL_OPEN skip of flagged partial-level before checks (not built or tested; the by_level 'first = versions[0]' edit not applied). Round wrapped up by PM; no EC2 used, no commit. progress 25% (inventory + 55 comparisons of 5 steps; no spec written)

- 2026-12-22 05:35 grammar-engineer: research done (round 2, read-only, no cargo, no commit): 8 to-read pages + lrpdf605/307/607/lrfrnt01 read; dates from Cumulative Changes 12.0 (now in reference) and 10.0; 4 before: values checked (2 wrong, ACCEPT fmt 6 -> flagged, SET SIZE OF holds); corrections: F772A985, D782A2EF, 52989D8B exist in 2.1, ATTACH/DETACH served from 2.2U1, amc serves 3.0 picture files in 2.x bundles; 289 2.x files + CC12 PDF stored in reference/micro-focus (sources.tsv, SHA256SUMS +290, README +2 rows, uncommitted in the main checkout); edit list A-E in Result. progress 55% (research 100%: inventory, comparisons, reading, dates, edit list; left: apply ~60 spec edits, diagrams.rs review, EC2 tests, docs en/zh/ja); remaining estimate 3-4 h
- 2026-12-22 05:56 grammar-engineer: implementation part started (stash, merge main 321810759 + T0167 c82f5d768, registration patch, edits A-E)

- 2026-12-22 06:28 grammar-engineer: merged main 321810759 + T0167 c82f5d768 (conflict zh/ja/en evidence.md: both sections kept; merge left copy_include.rs:367 calling columns_for with 2 args after 3a9e7784a changed its signature: fixed with self.dialect, amended into the merge); registration patch applied (+3 ED23 RM pages fetched, sources.tsv hashes of the five 2.x dirs refreshed); edits A-E applied with deviations (see Result); diagrams MF green locally pending full run. progress 80% (specs+docs done; tests/overview/commit left)

- 2026-12-22 06:33 grammar-engineer: tests green (below), overview regenerated (mf + index in en/zh/ja, rest LF/CRLF only), committed 8e5d6cc9a; EC2 line removed. progress 100% (all steps of the brief)

- 2026-12-22 06:45 reviewer: review of 8e5d6cc9a and the copy_include.rs part of 258078433: PASS, no blocking defect. Checked: merge fix columns_for(..., self.dialect) = line 572 pattern; diagrams.rs before:/accepted from/by_level from 2.1/PARTIAL_OPEN +20 (list = comment); MF_STRICT arithmetic (296+200+87=583 etc., passes unchanged, +44 = 34 sourced + 10 gaps, no ✔ added, 2.x stays ◐); 18 new specs = overview 842->860; cited SHA prefixes of all A/B items match the files in reference/micro-focus/enterprise-developer-2.x-ja; ED23 pages U908/U909/U915/U916/B364669E/C343BC7C/728852C4 reference the pictures named; PM decisions followed (A16-19 from 2.1 text, $REGION/DBCS flagged with 2.3U1 reason); SHA256SUMS sorted, no duplicate paths, 5 sources.tsv + CC12 hashes present; zh/ja parallel, no CJK spacing faults in added lines. Minor fixes (optional, can ride the next touch): (1) GUID-EB68BB01.ebnf and GUID-FCE41781.ebnf `#` 2.3 lines give no SHA prefix (3e420d02, 91dd115d); (2) "bytes of 3.0" in A1-A9, BKUIUIWNSY01-03, EB68BB01, E8D2C1D1@2.3 (bf1342c9) is not backed by a stored 3.0 copy (reference/ has 4.0+ only for those; 3.0 copies exist for FCE41781, 5D2A7FDC, 63DF25DD and the RM pictures): store them or say "of 4.0 to 11.0"; (3) parse_spec does not assert that `accepted from <v>` lies before the spec's first version. Doubts for the PM: RM 2.0 specs read the brace literally (10 gaps the specs themselves call drawing artefacts; DRMF07@2.2U2 transcribes an admitted slip) while B2/B3 chose the 3.0 reading; 5654E958@2.1-2.3 writes identifier-1 where the 3.0 spec writes alphanumeric-identifier, so its 27 sourced exceptions per level are naming artefacts (source GUID-63DF25DD is valid); the 16-18 flagged claims of C858519F, 30277FCB, 8DFE6307, B06EF9E6, 19C46888 are unpinned (PARTIAL_OPEN, disclosed); A1-15 still rest on page reference + amc-served bytes, which the PM rule does not cover but the same overwrite risk would.

- 2026-12-22 07:11 grammar-engineer: fix round (PM 06:46) done, committed f5f0d68cf. (1) SHA prefixes 3e420d02 (EB68BB01) and 91dd115d (FCE41781) checked by hashing ED23 and added. (2) 85 pictures named by 2.x specs fetched from amc ED30 and stored in reference/micro-focus/enterprise-developer-3.0-ja (sources.tsv +85, SHA256SUMS +86 -1, sorted, no duplicate paths); the 83 that ED23 also has match its bytes; 8A2449BE (E8D2C1D1@2.3) also matches VC30; 404 only HRLHLHDRMF04IMG (2.0 RM only). (3) parse_spec asserts accepted-from < first version; test before_accepted_from_must_precede_the_spec (should_panic). (4) RM 2.0 ACCEPT/DISPLAY: 3.0 reading, 3.0 operand names (first try kept 2.0 names: 279 failures "not in GUID-279929B9", i.e. naming), DRMF07@2.2U2 ellipsis restored, POS kept for 2.1-2.2U1; known regenerated (fix.js): only DIALECT"RM" refused lines remain, the 10 gaps are gone. (5) 5654E958/PDF605 @2.1-2.3: 2.1 text (HRLHLHPDF60C "Comparison of Nonnumeric Operands", 60B "operands whose class is numeric") means the 3.0 items, so 3.0 names; all their known lines gone (31 sourced/level). (6) A1-15 text check (ED21 pages): 11 agree, 4 partial (0740A5E1 literal/NO ADVANCING, 331BF2A9 CYCLE, 2D5E9319 constraints-paragraph, CC6330AE sending literal), a # line in each of the 15. MF_STRICT now 542/169/77, 389/100/73, 350/140/45, 296/152/37, 106/71/9 = before T0102 +3 sourced per level (FCE41781 INHERITS, E8D2C1D1 FOR, 120E9C49 SEPARATE), gaps as before T0102. Tests: parser diagrams 10/10, dialects 121/121, rules manual_pages 2/2, check workspace --tests 0 warnings + forced parser check 0; overview regenerated (mf.md en/zh/ja). target/tmp removed. progress 100%.

- 2026-12-22 07:14 reviewer: re-review of f5f0d68cf: PASS. SHA256SUMS +86 -1: the -1 is the old hash of enterprise-developer-3.0-ja/sources.tsv, replaced by its new line (85 pictures + sources.tsv); sorted, no duplicate paths. EB68BB01/FCE41781 prefixes present. parse_spec asserts from < first; test before_accepted_from_must_precede_the_spec (should_panic with the message, names GUID-117DEEB2). RM 2.0 specs (279929B9@ x2, DRMF07@ x2) use the 3.0 reading, reason in each note, DRMF07@2.2U2 ellipsis restored; 10 gaps and the todo item gone. 5654E958/PDF605 @2.1-2.3 use the 3.0 names, no known lines left (-31 sourced/level). A1-15: 4 `# ... partial` lines with the amc caveat, 11 with text agreement. MF_STRICT 542/169/77 ... 106/71/9 = before T0102 +3 checks/+3 sourced, passes 296/216/165/107/26 and gaps unchanged; note 4 tables en/zh/ja agree; no CJK spacing faults. Cosmetic only: DRMF07@2.2U2 reuses identifier-6 and literal-2 for two phrases (copied from the 3.0 spec, harmless).

## Result

### Implementation (2026-12-22 06:33, state review)

Commits in branch t0102-mf-2x-lr-families:
- 258078433: merge of main 321810759 and T0167 c82f5d768. Conflicts: docs/{,zh/,ja/}evidence.md (two new sections, both kept). The merge did not compile: T0167's copy_include.rs:367 called `columns_for` with 2 arguments, main 3a9e7784a added the dialect; fixed with `self.dialect` as line 572 does (amended into the merge). cli copybooks 5/5 after it.
- 8e5d6cc9a: the work.

What changed:
- diagrams.rs: `before:` checked at the partial levels (16-18) too; `before: accepted from <version>`; the "not in the first version" check counts from 2.1 (`book.versions[0]`), so every family names 2.1, has a 2.x spec or says `before:` (130/130 by level). PARTIAL_OPEN 27 -> 47 (+4 managed expression families whose `before: flagged` the grammar cannot tell at 16-18; +16 families listed in its comment: before: flagged of 2.3/2.3U1/4.0 syntax, and families whose 2.x picture draws less than 3.0). MF_STRICT: every level +44 checks, +34 sourced exceptions, +10 gaps (2.x-only sentences checked at 19+: 27+4 comparisons drawn by 60B/60C with the 60D picture -> sourced by GUID-63DF25DD; INHERITS several, FOR interface-name, NUMERIC SIGN ... SEPARATE -> sourced; 10 gaps = RM v2.0 ACCEPT/DISPLAY sentences without identifier-1 which only the brace drawing makes and the grammar takes). MF_COVERAGE unchanged.
- Edit list applied: A1-15, A20 as listed; B1, B4-B14 as listed; C1-C11; D1-D4.
- Deviations from the edit list:
  - A16-19 per PM decision: no bytes-by-file-name; specs GUID-BA83AAC3@2.1-2.3, GUID-451A097C@2.1-2.3, ITERATORID2010IMG@2.1-2.2U1 (text of the Japanese HRLHLHPDFX14 of 2.1-2.2U1), HRLHLHPDFC48IMG@2.1-2.3 from the 2.1 text; notes say what the text does not settle.
  - B2, B3 (9E6464A9, CC1F738A): no @ spec; the 2.x pictures (viewed) draw the same lines with the written brackets inside the brackets of the notation, which is how the 3.0 spec reads its picture; main versions 2.1-8.0 10.0-12.0 with a `#` line. The literal reading made bare DICTIONARY/LIST and an empty type specifier.
  - B6/B7 (E8D2C1D1@): member-name written method-name, generic-using-phrase written USING parameter-name-1 ..., as in the 3.0 spec, so the sentences compare (note in the spec).
  - C2-C6: versions 2.3-12.0 only after fetching the ED23 pages which reference the pictures (GUID-B364669E, C343BC7C, 728852C4 stored, + HRLHLHDRMF01U909/U916 already there); picture bytes alone not used.
  - No `image:` lines for 2.x versions (the image names are not in lists/; named in `#` lines like the other 2.x specs).
  - RM 2.0 specs (DRMF07@, 279929B9@, BEFE7D3F@): `flag: none` (the RM chapter draws no icons); sentences the grammar refuses are `refused` with the reason of the 3.0 spec (DIALECT"RM" refused).
- New fixes found by checking before: at 16-18: GUID-F5B0C316 before: accepted -> flagged (the 2.1 pages show INSTANCE OF on an identifier only; the sentences test an expression, which the grammar takes from 19); GUID-08D4E27F known MF:16 accepted (the template's YIELDING came with 2.2U1; EXIT ITERATOR is in 2.1 HRLHLHPDF907); GUID-39FA2022 known for the empty signature at MF:16 (sourced).
- Reference: tasks/T0102-reference-registration.patch applied (290 lines, 2 README rows); + 3 ED23 pages and the refreshed sources.tsv hashes of the five 2.x folders (they had changed in the research round): SHA256SUMS +298 -5. The 292 files stay untracked in the main checkout's reference/ (gitignored).
- Docs (en/zh/ja): compatibility-notes micro-focus-2x (counts 547/547/558/564/571, carried 1306, by_level from 2.1, accepted from, PARTIAL_OPEN 47, text-transcribed families, managed reference checked); compatibility.md note 4 table + one bullet; evidence.md T0037 section + T0102 search record; todo.md (gap counts, RM 2.0 gap item, done items removed). No version-table cell changes (2.x stays ◐).

Tests (EC2, worktree):
- cargo test -p cobaltite-parser --test diagrams --test dialects: diagrams 9/9 (after overview regeneration), dialects 121/121.
- cargo test -p cobaltite-rules --test manual_pages: 2/2.
- cargo test -p cobaltite-cli --test copybooks: 5/5 (merge fix).
- cargo check --locked --workspace --tests: 0 warnings (parser rechecked after a forced touch).
- Not run: golden full, semantics/interp, NIST: no grammar (*.kg) or core change in this branch beyond the one-line merge fix; the batch merge test covers them.

Open:
- PARTIAL_OPEN 47 families wait for grammar marks by level (T0103).
- 10 new strict gaps at each level (RM v2.0 drawing artifacts) are honest gaps; they go when DIALECT"RM" or a grammar rule rejects ACCEPT/DISPLAY without an operand.
- HRLHLHPDFX14IMG and HRLHLHPDF212IMG name 2.1 by English 2.1 images with 5.0 bytes (pre-existing, T0037); those files are in the English 2.1 download itself, not amc bundles, so the PM decision does not seem to hit them; reviewer may confirm.

### Research (2026-12-22 05:35)

Research handed back 2026-12-22 05:35 (research 100%, task 55%). No commit. The worktree still has the uncommitted, unbuilt diagrams.rs change of 03:50 (before: checked at partial levels, `before: accepted from <version>`); the edit list below relies on it. Review it before applying.

Abbreviations: CC12 = "Cumulative Changes from Server Express to Visual COBOL for Eclipse (UNIX) 12.0" (now `reference/micro-focus/visual-cobol-12.0-eclux-en/visual_cobol_cumulative_changes_sx_to_vc_eclipse_vvc120.pdf`; sections: 2.3U1 p. 73-76, 2.3 p. 76-82, 2.2U2 p. 82-84, 2.2U1 p. 84-88, 2.2 p. 88-93, 2.0 p. 97-102). CC10 = Cumulative Changes NX to VC for VS 10.0 (`visual-cobol-10.0-en/`). EDxx = `https://www.amc.rocketsoftware.co.jp/manuals/EDxx/html/<file>`; all files below are stored in `reference/micro-focus/enterprise-developer-{2.1,2.2,2.2-u1,2.2-u2,2.3}-ja/` (sources.tsv rows; 290 SHA256SUMS lines; 2 README rows). Hashes are the first 8 hex digits of SHA-256. Levels: 2.1/2.2 = 16, 2.2U1 = 17, 2.2U2/2.3 = 18 (HRCDRHCDIR4E), 3.0 = 19.

### Corrections to the Result of 03:50

- `GUID-F772A985` (DECLARE), `GUID-D782A2EF` (CREATE collection), `GUID-52989D8B` (RESET collection) are not "only 2.3": ED21 pages `GUID-0B5DAAAF` (DECLARE), `GUID-03EEDEF5` (CREATE Collection 文), `GUID-48D6E825` (RESET Collection 文) reference them, and ED21-ED23 serve the 3.0 bytes (9d6b3fee, b25c0549, b6b7429c). The earlier search looked only for the 3.0 page IDs.
- `GUID-75666983` ATTACH / `GUID-DB8D444E` DETACH: no page found in 2.x, but ED22U1-ED23 serve the 3.0 bytes (730b8b77, 0875c5a3); CC12 p. 92 (2.2): "The ATTACH and DETACH statements".
- The amc 2.x sites serve image files of the 3.0 names even where the Japanese page draws an older picture. Where the English 2.1 page (`reference/micro-focus/enterprise-developer-2.1-en`) references that file name, the bytes give the English 2.1 picture: `GUID-BA83AAC3` (36f68896), `GUID-451A097C` (2d0b1fdd), `ITERATORID2010IMG` (4f5c72bd), `HRLHLHPDFC48IMG-low.png` (bd16778a), `HRLHLHPDF607IMG-low.gif` (8d143fe1), all = VC 3.0. Orphans with no referencing page (facts only, not used): `GUID-19C46888` and `GUID-BEFE7D3F` in ED22U1-ED23 (3.0 bytes); `GUID-DAF10DD2` in ED22U2 (1bdc81f7, draws `COMPUTE {identifier-2}... {<MF:{EQUAL|EQUALS}>|=} boolean-expression [END-COMPUTE]`, box ISO2002 MF).
- The "4 wrong before: values": 2 are wrong (XML GENERATE SUPPRESS, CONSTANT), ACCEPT format 6 needs `flagged`, and SET SIZE OF is right (only its reason text needs widening).

### Edit list (per spec file under crates/cobaltite-parser/tests/diagrams/mf)

A. Change `versions:` only (2.x bytes = VC 3.0 bytes in all five editions); add a `#` line "2.1 to 2.3: <page> of ED21-ED23 references <file> with the bytes of 3.0 (<hash>), 2026-12-22".
1. GUID-0740A5E1-E861-4B1D-B305-254535DBBA7B.ebnf 3.0-12.0 → 2.1-12.0 (1ea58e3d)
2. GUID-195508FF-C1B8-4D12-BE95-FCEF9C31F694.ebnf 3.0-12.0 → 2.1-12.0 (9859b67e)
3. GUID-2D5E9319-6B7D-4304-8AF6-06B65E10C592.ebnf 3.0-12.0 → 2.1-12.0 (c3d96890; page GUID-09EFFEEC)
4. GUID-331BF2A9-A570-432E-B453-3035AF75A24D.ebnf 3.0-12.0 → 2.1-12.0 (8db69a78)
5. GUID-3D15DAE2-EFFC-4D22-9775-FDC8B65255C6.ebnf 3.0-12.0 → 2.1-12.0 (9a603984)
6. GUID-4E4ADEB5-EEAE-4FA8-9FAE-FC059BD11B76.ebnf 3.0-12.0 → 2.1-12.0 (4930adb4)
7. GUID-AF08148C-F045-41BF-8D30-64C2188BDDBA.ebnf 3.0-12.0 → 2.1-12.0 (88120ad4)
8. GUID-C37C8AC1-3FA2-4752-9E87-A443D9680B14.ebnf 3.0-8.0 10.0-11.0 → 2.1-8.0 10.0-11.0 (f3051637)
9. GUID-CC6330AE-FE2C-4017-AFD1-33F722483202.ebnf 3.0-12.0 → 2.1-12.0 (7e07ec15)
10. HRLHLHDRMF01IMG.ebnf 3.0-12.0 → 2.1-12.0 (524535bc, page HRLHLHDRMF01U903 in all five)
11. HRLHLHDRMF02IMG.ebnf 3.0-12.0 → 2.1-12.0 (a3744b4a, HRLHLHDRMF01U904)
12. HRLHLHDRMF08IMG.ebnf 3.0-12.0 → 2.1-12.0 (c5cc2790, HRLHLHDRMF01U922)
13. GUID-F772A985-2BEE-4F53-9B90-5384D821CE4B.ebnf 3.0-11.0 → 2.1-11.0 (9d6b3fee; 2.1-2.2U2 on page GUID-0B5DAAAF, 2.3 on GUID-E7356F19)
14. GUID-D782A2EF-7CAE-40A4-A060-3E5BF4FADCB1.ebnf 3.0-11.0 → 2.1-11.0 (b25c0549; 2.1 page GUID-03EEDEF5)
15. GUID-52989D8B-864E-4CD5-A406-5C462373A226.ebnf 3.0-12.0 → 2.1-12.0 (b6b7429c; 2.1 page GUID-48D6E825)
16. GUID-BA83AAC3-DE3A-4842-B38E-939A19BDB8B7.ebnf (STOP ITERATOR) 3.0-12.0 → 2.1-12.0; `#` English 2.1 HRLHLHPDFC06 references it ("STOP ITERATOR may only be specified in the context of an Iterator"), ED21-ED23 serve 36f68896 = 3.0; the Japanese 2.x page draws only lrpdfc19/c20 (formats 1, 2)
17. GUID-451A097C-17EC-4933-8A14-D1DA2F8E20B7.ebnf (INSPECT format 5) 3.0-12.0 → 2.1-12.0; `#` English 2.1 HRLHLHPDF90C references it ("General Rules for Format 5: TRAILING is an MF extension"), ED21-ED23 serve 2d0b1fdd = 3.0; Japanese pages draw lrpdf917-920 only
18. ITERATORID2010IMG.ebnf 2.2U2-12.0 → 2.1-12.0; `#` English 2.1 HRLHLHPDFX14 references it, ED21-ED22U1 serve 4f5c72bd = 3.0; the Japanese pages of 2.1-2.2U1 give it as text "Iterator-ID. Iterator-name-1 [AS literal-1]." (lags, as the convention of HRLHLHPDFX14IMG). If the reviewer rejects bytes-by-file-name, alternative: ITERATORID2010IMG@2.1-2.2U1.ebnf with `ITERATOR-ID iterator-name-1 [ AS literal-1 ]` + PARTIAL_OPEN.
19. HRLHLHPDFC48IMG.ebnf (XML PARSE) 3.0-11.0 → 2.1-11.0; `#` English 2.1 HRLHLHPDFC0F references HRLHLHPDFC48IMG-low.png and has the syntax rules of codepage (ENCODING), identifier-2/xml-schema-name-1 (VALIDATING) and RETURNING NATIONAL; ED21-ED23 serve bd16778a = VC 3.0. lrpdfc48.ebnf (2.1-4.0) stays.
20. BKUIUIWNSY01IMG/02IMG/03IMG.ebnf 3.0-11.0 → 2.2U1-11.0 (06684070, 965de36d, da99b8e1; page BKUIUIWNSYS003F003 of ED22U1-ED23) and add `before: accepted | 2.2 (level 16, as 2.1) has the page BKUIUIWNSYS003F003 with the same three picture names and syntax rules (ED22; the pictures answer 404); 2.1 has no page; ACUCOBOL-GT syntax extensions by the ACU directive since 2010 R4 (CC12 p. 103)`.

B. New specs `@2.1-2.2U2` (copy the header of the 3.0 spec; `versions: 2.1-2.2U2`; `#` with page + hash; the 3.0 spec stays 3.0-…, its 2.3 is added: change 3.0-x → 2.3-x since ED23 = 3.0 bytes).
1. GUID-5D2A7FDC-…@2.1-2.2U2.ebnf (e7f1081d; 2.3 = 1708f308 = 3.0 → main spec 2.3-12.0). Body: `class-header [ constraints-paragraph ] [ static-or-instance-field ... ] [ static-or-instance-member ... ] [ type-specification ... ] END CLASS "."` (no assembly-attributes-paragraph; ASSEMBLY-ATTRIBUTES is 2.1 by HRLHLHPDF212 of the English 2.1 → known: line or PARTIAL_OPEN).
2. GUID-9E6464A9-…@2.1-2.2U2.ebnf (c3c80301; main → 2.3-8.0 10.0-12.0). Body as 3.0 but `DICTIONARY [ "[" type-specifier-1 type-specifier-2 "]" ]` and `LIST [ "[" type-specifier "]" ]` (drawn in brackets, note "square brackets [] are required").
3. GUID-CC1F738A-…@2.1-2.2U2.ebnf (f3eb8a83; main → 2.3-8.0 10.0-12.0). Body: `[ predefined-type-specifier ] [ TYPE type-name ] [ "[" type-specifier ... "]" ]` (three stacked optional lines; note "square brackets [] are required for a generic type"; the drawing allows nothing at all, note it).
4. GUID-EB68BB01-…@2.1-2.2U2.ebnf (dd6706ea; main → 2.3-12.0). Body: as 3.0 with `TO` only, no `"="` (4 alternatives: SIZE OF … TO {identifier|integer}…, CONTENT OF … TO {literal}…, {identifier|condition}… TO {identifier|condition|TRUE|FALSE}, identifier TO {identifier|literal|arithmetic-expression}…).
5. GUID-FCE41781-…@2.1-2.2U2.ebnf (c065c15c; main → 2.3-12.0). Body: `CLASS-ID type-name [ { ABSTRACT | FINAL } ] [ STATIC ] [ PARTIAL ] [ SHARING PARENT ] [ access-modifier ] [ INHERITS type-specifier ... ] [ IMPLEMENTS type-specifier ... ] [ attribute-clause ] ... [ generic-using-phrase ] "."` (no SERIALIZABLE; INHERITS takes several).
6. GUID-E8D2C1D1-…@2.1-2.2U2.ebnf, `image: <v> | GUID-8A2449BE-D2C3-43B7-BFAA-1857DEFCD1AD` (462f09e6, page GUID-09EFFEEC of ED21-ED22U2). Body: `METHOD-ID member-name [ SYNC ] [ { STATIC | EXTENSION | { ABSTRACT | FINAL } { OVERRIDE | REDEFINE } } ] [ access-modifier ] [ attribute-clause ] [ generic-using-phrase ] "."`. Method signature: known: lines (came with 2.2U1, CC12 p. 87-88 / CC10 p. 79).
7. GUID-E8D2C1D1-…@2.3.ebnf, image GUID-8A2449BE (bf1342c9 = the VC 3.0 file of that name, page GUID-09EFFEEC of ED23). Body: `METHOD-ID member-name [ method-signature ] [ SYNC ] [ { STATIC | EXTENSION | { ABSTRACT | FINAL } { OVERRIDE | REDEFINE } } ] [ access-modifier ] [ FOR interface-name ] [ attribute-clause ] ... [ generic-using-phrase ] "."`. Main E8D2C1D1 stays 3.0-11.0.
8. HRLHLHDRMF07IMG@2.1-2.2U1.ebnf (593d6268 gif, HRLHLHDRMF01U916; RM/COBOL V2.0 chapter). Body: `DISPLAY { { identifier-1 | literal-1 } [ UNIT { identifier-2 | literal-2 } ] | [ LINE { identifier-3 | literal-3 } ] [ { POSITION | POS } { identifier-4 | literal-4 } ] | [ SIZE { identifier-5 | literal-5 } ] | [ ERASE [ { EOL | EOS } ] ] [ BEEP ] | [ { HIGH | LOW } ] [ BLINK ] [ REVERSE ] } ...` and HRLHLHDRMF07IMG@2.2U2.ebnf (png 5d3fae.., stored as dl 2.2U2) the same without POS (and without the ellipsis, likely a slip: note it). Main → 2.3-12.0 (4fb83786). PARTIAL_OPEN (the grammar takes the RM v12 phrases at any level).
9. GUID-279929B9-…@2.1-2.2U1.ebnf, image HRLHLHDRMF06IMG-low.gif (148138f5, HRLHLHDRMF01U915): `ACCEPT { identifier-1 [ UNIT { identifier-2 | literal-1 } ] | [ LINE { identifier-3 | literal-2 } ] [ { POSITION | POS } { identifier-4 | literal-3 } ] | [ SIZE { identifier-5 | literal-4 } ] | [ PROMPT [ literal-5 ] | UPDATE ] | [ ECHO ] [ CONVERT ] [ TAB ] [ ERASE [ { EOL | EOS } ] ] | [ NO BEEP ] [ OFF ] [ { HIGH | LOW } ] [ BLINK ] | [ REVERSE ] } ... [ ON EXCEPTION identifier-6 imperative-statement-1 ]`; @2.2U2.ebnf image HRLHLHDRMF06IMG-low.png (66673e8a) the same without POS. Main 279929B9 → 2.3-12.0 (3176993c). PARTIAL_OPEN.
10. GUID-120E9C49-…@2.1-2.2U2.ebnf, image HRLHLHDRMF04IMG-low.gif (6ccfd8e4, HRLHLHDRMF01U908): `NUMERIC SIGN IS TRAILING SEPARATE`. Main → 2.3-12.0 (0ee1db92).
11. GUID-BEFE7D3F-…@2.1-2.2U2.ebnf, image HRLHLHDRMF05IMG-low.gif (4c25d8e8, HRLHLHDRMF01U909): `[ USAGE [ IS ] ] { COMPUTATIONAL-1 | COMP-1 | COMPUTATIONAL-6 | COMP-6 | COMPUTATIONAL | COMP }`. Main → 2.3-12.0 (c82d1b03).
12. GUID-63DF25DD-…: no new spec; versions 3.0-12.0 → 2.1-12.0 with `image: 2.1 | lhpdf605`, `2.2 | lhpdf605`, `2.2U1 | lhpdf605`, `2.2U2 | HRLHLHPDF605IMG`, `2.3 | HRLHLHPDF605IMG` (all d399a093 = 3.0; pages HRLHLHPDF60B/60C/60D of ED21-ED23 all draw it).
13. HRLHLHPDF605IMG@2.1-2.3.ebnf and GUID-5654E958-…@2.1-2.3.ebnf: body of GUID-63DF25DD (operands identifier/literal/arithmetic-expression/index-name; no NOT before >=, EQUALS, EXCEEDS), images as in 12 (page HRLHLHPDF60B resp. 60C). Both families into PARTIAL_OPEN (the grammar does not mark NOT EQUALS/EXCEEDS/>= by level).
14. GUID-DAF10DD2-…@2.1-2.3.ebnf (COMPUTE format 2), from the text of English 2.1 HRLHLHPDF809: `COMPUTE { identifier-2 } ... "=" boolean-expression [ END-COMPUTE ]` (no image; Japanese 2.x draws only lrpdf816, format 1). PARTIAL_OPEN (its known: lines already say FLAG cannot tell format 2 from format 1). Note the ED22U2 orphan picture with EQUAL/EQUALS.

C. New `before:` lines (requires the uncommitted `accepted from` key where used).
1. GUID-089C6A29 (ULENGTH), 479B0384 (UVALID), 820A7196 (UWIDTH), C4662DEF (UPOS), D2247C4E (USUPPLEMENTARY), D7B34C6C (USUBSTR): `before: flagged | the functions came with 2.2 Update 2, level 18 (CC12 p. 84; CC10 p. 75); ED21 to ED22U1 have no page <GUID> nor the picture (404, 2026-12-22)`.
2. GUID-4D853FB7 (CODE-SET, RM): `before: accepted | CODE-SET [IS] alphabet-name is the clause of the file description entry of 2.1 (HRLHLHPDF401/406 of ED21); the RM chapter of 2.1 to 2.2U2 (RM/COBOL version 2.0, HRLHLHDRMF01U903-U924) has no page of it`. Versions stay 3.0-12.0 → 2.3-12.0 (77f1db1f in ED23).
3. GUID-B06EF9E6 (RECORD DELIMITER LINE-SEQUENTIAL|BINARY-SEQUENTIAL, RM) → versions 2.3-12.0 (7afb3de3), `before: flagged | the RM chapter of 2.1 to 2.2U2 (RM/COBOL version 2.0, HRLHLHDRMF01U903-U924 of ED21-ED22U2) has no RECORD DELIMITER; the chapter for RM/COBOL version 12 came with 2.3 (HRLHLHDRMF01 of ED23); in the file control entry of 2.1 RECORD DELIMITER is documentary (HRLHLHPDF209)`.
4. GUID-EE1CD0E2 (CONTROL clause, RM) → 2.3-12.0 (9a3d794d), `before: flagged | same as B06EF9E6; no page of 2.1-2.2U2 names WINDOW-CREATE`.
5. GUID-19C46888 (BINARY(n), RM) → 2.3-12.0 (60648efd), `before: flagged | the USAGE page of the RM chapter of 2.1-2.2U2 (HRLHLHDRMF01U909, HRLHLHDRMF05IMG) has no BINARY(n)`.
6. GUID-1CDEB574 (DISPLAY UPON/NO ADVANCING, RM) → 2.3-12.0 (c2a18a1c), `before: accepted | format 1 of DISPLAY of the Language Reference of 2.1 (HRLHLHPDF80D) has UPON, WITH NO ADVANCING and END-DISPLAY; low-volume-I-O-name is a name which no level tells apart`.
7. GUID-75666983 ATTACH, GUID-DB8D444E DETACH: versions 3.0-12.0 → 2.2U1-12.0? No page found, so keep 3.0-12.0 and add `before: accepted | ATTACH and DETACH came with 2.2, level 16 as 2.1 (CC12 p. 92; CC10 p. 84); ED22U1 to ED23 serve GUID-75666983/DB8D444E with the bytes of 3.0`.
8. GUID-501EA7C4 ALLOCATE, GUID-AA225442 FREE, GUID-AB420206 JSON GENERATE: `before: flagged | no page nor picture in ED21-ED23 (404, 2026-12-22); the reserved words table of 3.0 (HRLHLHARES01U005, VC30) marks ALLOCATE, FREE, JSON and END-JSON MF19, where that of 2.1 and 2.3 has ALLOCATE and FREE for ISO2002 only and no JSON`.
9. GUID-C858519F $REGION: `before: flagged | $REGION came with 2.3 Update 1 (CC12 p. 75; CC10 p. 65), after 2.3; ED21-ED23 have no page GUID-9D3EA245 (404); ED23 serves the picture GUID-C858519F (627c07cb = 3.0) with no page naming it`. Open point for review: 2.3 Update 1 is level 18 by LANGLEVEL, so level 18 is mixed; flagged follows the 2.3 page.
10. GUID-30277FCB (IS [NOT] DBCS|KANJI|JAPANESE): `before: flagged | HRLHLHDBCS0ZU903 of ED21-ED23 and of the English 2.1: "The class tests for DBCS items are DBCS and KANJI." [MF] "DBCS and KANJI class tests are not supported."; they came with 2.3 Update 1 (CC12 p. 76: "New and updated class condition tests are available for DBCS, KANJI, and JAPANESE"; CC10 p. 66)`. Same level-18 caveat as 9.
11. GUID-CEC56D88 (DECLARE … = value-expression): `before: accepted | DECLARE came with 2.0 (CC12 p. 101); GUID-F772A985 of 2.1-2.3 (page GUID-0B5DAAAF of ED21, 9d6b3fee) draws [ AS type-specifier ] [ = value-expression ], which makes this sentence`.

D. Changed `before:` lines (the re-check of the 80).
1. GUID-117DEEB2-AAB7-409D-8372-F2F62A8A1A1E.ebnf and GUID-846684AB-89AE-4ECA-81E4-73C651A98581.ebnf: `before: accepted` → `before: accepted from 2.2U2 | NAME, TYPE and SUPPRESS were added to XML GENERATE in 2.2 Update 2, level 18 (CC12 p. 84: "The following phrases have been added to the XML GENERATE statement: NAME, TYPE, SUPPRESS"; CC10 p. 75); HRLHLHPDFC49IMG of 2.3 draws SUPPRESS`.
2. GUID-E062B05B-9519-41F6-831A-C9E046F97962.ebnf: `before: accepted` → `before: accepted from 2.2U1 | CONSTANT on a field came with 2.2 Update 1, level 17 (CC12 p. 88: "Use the CONSTANT keyword on a field to protect it from being altered."; CC10 p. 79), for managed code; 6.0 brought it to native data (CC12 p. 51), which a level does not tell apart`. The grammar mark MF>=17 already matches.
3. GUID-8DFE6307-C6BF-464D-8A0C-20A528E38BE4.ebnf (ACCEPT … FROM ENVIRONMENT, format 6): `before: accepted` → `before: flagged | format 6 of HRLHLHPDF801 is first drawn in 4.0; 2.1 to 3.0 draw formats 1 to 5 (lrpdf801-805, same bytes in ED21-ED23 and ED30), and the English 2.1 allows the EXCEPTION phrase "only if FROM is specified with either ENVIRONMENT-NAME or ARGUMENT-VALUE, or with the mnemonic-names associated with them"; CC12 and CC10 give no date; level 19 is taken by 4.0`. Check that the grammar flags it at 16-18; if not, PARTIAL_OPEN.
4. set-size-of-dynamic_guid-ca163582-1519-4a3a-af.ebnf: value stays `accepted`; reason: "format 18 of the Japanese pages of 4.0 to 12.0" → "format 18 of SET of 2.1 to 12.0 (lrpdfc50 of 2.1 to 3.0, e4d652fb in ED21-ED23 and ED30; GUID-C49355E8 from 4.0)".
5. Hold at 16-18 (no edit; checked): the four PERFORM lines (lrpdfb13-16 same bytes 2.1-3.0: 841a9023, 83134002, 66284ff5, a953b853; collections and iteration from 2.0, CC12 p. 101), GUID-B76959B4 (NEXT/START in HRLHLHPDF40R of ED21-ED23 and English 2.1), HRLHLHPDFC55IMG (lrpdfc10 afa52764 same 2.1-3.0), method_definition_format_2 (HRLHLHPDZ116IMG already 2.1; lrpdf116 2a96049b same 2.1-3.0), move-format-3 (lrpdfa02 70056af5 same 2.1-3.0), HRLHLHPDF607IMG (lrpdf607 of 2.x and the English HRLHLHPDF607IMG 8d143fe1 draw EQUALS without NOT, like 3.0; operator table Lrpdf616-623 same bytes 2.1-3.0).
6. lrpdf307 (data description format 1, HRLHLHPDF402): covered by GUID-BAE7479C (already 2.1-11.0). lrfrnt01 (87x68, HRLHLHNOTN): the notation sample "boxed bracket = required in ANS74, now optional", no syntax. Nothing to do.

E. PARTIAL_OPEN additions: HRLHLHPDF605IMG, GUID-5654E958, GUID-DAF10DD2, GUID-279929B9, HRLHLHDRMF07IMG, and (if B18 alternative) ITERATORID2010IMG; GUID-5D2A7FDC / GUID-E8D2C1D1 only if their known: lines do not cover ASSEMBLY-ATTRIBUTES / method signature. compatibility-notes.md micro-focus-2x: count changes accordingly (27 + n).

Tests that pin this: the diagrams test of each spec above (`cargo test -p cobaltite-parser --test diagrams`), each spec naming its page ID in `page:`/`#`/`before:`; `cargo test -p cobaltite-rules --test manual_pages` after the docs cite them.

### Searched (for docs/evidence.md, T0037 section; dates 2026-12-22)

- amc ED21-ED23 html pages: HRLHLHDBCS0ZU903, HRLHLHPDFC06, HRLHLHPDF809, HRLHLHPDF90C, HRLHLHPDFX14, HRLHLHPDFC0F, HRLHLHPDF60B/60C/60D, HRLHLHDRMF01 and HRLHLHDRMF01U901-U935 (U901, 902, 905, 910, 925-935 answer 404 in all; U906/U907 404 in ED23 only), GUID-09EFFEEC, GUID-4ED9B3DC (statement list: no ATTACH/DETACH entry in ED21-ED22U2), BKUIUIWNSYS003F003 (ED21 404), GUID-E7356F19 (404 before ED23), GUID-FF194F09 (404 before ED22U2).
- amc picture files probed by name in ED21-ED23 (none = 404): see corrections above; GUID-501EA7C4, AA225442, AB420206, CEC56D88, 30277FCB, E8D2C1D1, 63DF25DD (by GUID name), 5654E958: none in any 2.x; C858519F, 4D853FB7, B06EF9E6, EE1CD0E2, 120E9C49, 1CDEB574, 279929B9: ED23 only.
- docs-be.rocketsoftware.com `api/bundle/visualcobol_rn12_120_pdf/toc` → the PDF at `bundle/visualcobol_rn12_120_pdf/raw/resource/enus/…vvc120.pdf` (the `api/…/resource/` URL answers JSON metadata).
- CC12 and CC10 searched for INSPECT/TRAILING, boolean COMPUTE, STOP ITERATOR, XML PARSE phrases, ACCEPT FROM ENVIRONMENT, ALLOCATE/FREE/JSON GENERATE, RM CODE-SET/RECORD DELIMITER/CONTROL: no date given.

### Fix round (2026-12-22 07:12, state review)

Commit f5f0d68cf in t0102-mf-2x-lr-families, on top of 8e5d6cc9a.
- SHA prefixes in the 2.3 lines of GUID-EB68BB01 (3e420d02) and GUID-FCE41781 (91dd115d).
- "Bytes of 3.0" now rests on stored copies: 85 ED30 pictures in reference/micro-focus/enterprise-developer-3.0-ja (registered); the 83 that ED23 also has have its bytes. E8D2C1D1@2.3 now says "of Enterprise Developer and Visual COBOL 3.0".
- parse_spec: `accepted from <v>` must lie before the spec's first version; test before_accepted_from_must_precede_the_spec.
- RM 2.0 brace: 279929B9@2.1-2.2U1, @2.2U2, HRLHLHDRMF07IMG@2.1-2.2U1, @2.2U2 read as 3.0 (phrases after identifier-1, 3.0 operand names); DRMF07@2.2U2 ellipsis restored, POS left out as in 3.0; reason in each note. The 10 gaps are gone.
- 5654E958@2.1-2.3 and HRLHLHPDF605IMG@2.1-2.3: 3.0 operand names (2.1 text means the same items); their 31 sourced exceptions per level are gone.
- A1-15: changed to partial with the amc caveat: GUID-0740A5E1 (DISPLAY: literal, WITH NO ADVANCING), GUID-331BF2A9 (EXIT: CYCLE), GUID-2D5E9319 (method: constraints-paragraph), GUID-CC6330AE (MOVE: sending literal). The other 11 (195508FF, 3D15DAE2, 4E4ADEB5, AF08148C, C37C8AC1, F772A985, D782A2EF, 52989D8B, HRLHLHDRMF01/02/08IMG) agree with the 2.1 text; each spec has a # line saying which.
- MF_STRICT moves: 583/200/87 -> 542/169/77 (MF:19), 430/131/83 -> 389/100/73, 391/171/55 -> 350/140/45, 337/183/47 -> 296/152/37, 147/102/19 -> 106/71/9: -10 gaps (RM brace), -31 sourced (naming of 5654E958 27 + PDF605 4). Net against before T0102: +3 sourced per level, gaps unchanged.
- Docs: compatibility.md note 4 (table, bullet) en/zh/ja; compatibility-notes.md 2.x bullet en/zh/ja; evidence.md T0102 bullets en/zh/ja; todo.md gaps 77/73/45/37/9, RM 2.0 item removed; syntax-diagrams/mf.md en/zh/ja.
- Tests: parser diagrams 10/10, dialects 121/121, rules manual_pages 2/2, cargo check --workspace --tests 0 warnings. Golden full, semantics/interp, NIST not run (no .kg or core change).

## Notes for others

- 2026-12-22 03:05 pm: note from T0101: compatibility-notes.md micro-focus-2x (en/zh/ja ~line 717) PARTIAL_OPEN count is now 27, not 21 (fbdabe4e5).
- 2026-12-22 PM: handed back at round wrap-up, 25%. Re-estimated 7 h (1.4 was far too small: 55 families, 80 before: lines). Blocked on T0036 (both edit crates/cobaltite-parser/tests/diagrams/**); resume after T0036 merges, starting from the uncommitted diagrams.rs change in the worktree (review it first). Store the fetched 2.x images in reference/ next round (curl; node fetch fails on amc cert chain). Known wrong before: values: XML GENERATE SUPPRESS (2.2U2), CONSTANT (2.2U1), ACCEPT format 6, SET SIZE OF.

- From T0036 re-review (tasks/T0036-mf-syntax-coverage-cells.md Log 04:38): the PASSWORD reason text (HRLHLHPDF206IMG@4.0-5.0.ebnf:8 and 28 more) says only OSVS/DOSVS/VSC2 reserve it, but words/MF-VSC2.txt lacks PASSWORD while MF-ENTCOBOL/MVS/OS390 have it; fix the reason text when touching those specs.
- 2026-12-22 PM: research part dispatched in parallel to manual-researcher (no diagrams.rs/spec edits); spec edits stay after T0165/T0167.

- From T0165 (tasks/T0165-mf-strict-coverage.md Notes): Book gained a strict field; any spec change that alters flagged outcomes must update MF_STRICT and note 4 (en/zh/ja); 242 strict gaps listed in todo.md need a grammar mark by level or a page.

## PM decisions 2026-12-22 (after research hand-back)

- Images dated only by the English 2.1 file name plus the bytes amc serves: **not accepted**. amc is shown to serve 3.0 files inside 2.x bundles, so the bytes cannot date a 2.1 drawing. Use the fallback: transcribe the spec from the 2.1 text (ITERATORID2010IMG, BA83AAC3, 451A097C, HRLHLHPDFC48IMG); where the text does not settle a detail, keep the line partial (◐) with that reason.
- Features that came with 2.3 Update 1 ($REGION, DBCS/KANJI/JAPANESE class tests) at level 18: **`before: flagged`**, citing the 2.3 base pages ("DBCS and KANJI class tests are not supported"); say in the reason that they came with 2.3 U1.
- The reference registration (290 SHA256SUMS lines, 2 README rows) is saved as `tasks/T0102-reference-registration.patch` (diff against main 0e9fa8ad0); the main checkout was restored. Apply it in the T0102 branch and commit it with the spec edits. The 289 downloaded files stay where they are in the main checkout's reference/ (untracked).
- Spec edits start after T0167 is merged (both edit MF specs and diagrams.rs MF_COVERAGE).
- 2026-12-22 PM: images from the English 2.1 download itself (HRLHLHPDFX14IMG, HRLHLHPDF212IMG) are unaffected by the bytes-by-file-name decision, which covers only amc-served bundle files.
