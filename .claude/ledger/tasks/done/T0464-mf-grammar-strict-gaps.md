---
id: T0464
title: "MF grammar gaps vs diagrams 3.0-8.0, BASIS, strict-mode gaps 3.0-12.0, ED 2.1-2.3 sub-items, SE 4.0 SP1 / OO COBOL 4.1 diagrams (split before dispatch)"
owner: grammar-engineer
priority: high
size: XL
estimate_h: 8
actual_min: 2
progress: 0
state: dropped
worktree:
branch:
depends: 
claims:
---

## Brief

From docs/todo.md (item group 16 in tasks/T0451-todo-cleanup.md Result). MF grammar gaps vs diagrams 3.0-8.0, BASIS, strict-mode gaps 3.0-12.0, ED 2.1-2.3 sub-items, SE 4.0 SP1 / OO COBOL 4.1 diagrams (split before dispatch). Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 11:45 → 11:49 planner (2 min; session shared with the other split task)

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

- 2026-12-25 11:49 planner: split proposed in Result (counts from specs and the NE reading TSVs at main dc2062e68); no code, state stays planned.

## Result

### Proposed split (planner, 2026-12-25, from main dc2062e68; no code)

Measured from the specs (`grep known:` in tests/diagrams/mf): coverage gaps (`known: … accepted`, the level refuses syntax its page has) are only 15 at 3.0/4.0 (GUID-7FC564F6 ×5, GUID-F9CE37EA ×10, managed pages), 2 at 5.0-7.0 (HRLHLHPDF330IMG@5.0-7.0) and 1 at level 16 (GUID-08D4E27F EXIT ITERATOR). Strict gaps (`known: … flagged`, the level takes syntax its versions lack) are 65 checks at 16-18, 232 at 19-22, 9 at MF. A strict gap does not refuse valid code; it misses a diagnostic at that level. So by "blocks real MF programs": BASIS (refused in every mode) and the coverage gaps first, then level 16-18 (the downstream COBOL Server 2.3J is level 18), then 19-22, then the old books.

Shared files, so sequential: Cobol.kg (a2, c, d, e, g, h), diagrams.rs (c, d, e, f, g, h; also T0441), mf specs (c-h). Only a1/a2 and i can run beside them. Every subtask that touches Cobol.kg or preprocessing: `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden`, `-p cobaltite-semantics -p cobaltite-interp`, NIST samples; all of c-h also `-p cobaltite-parser --test diagrams` and `-p cobaltite-rules --test manual_pages`, and the overview rewrite (`COBALTITE_WRITE_OVERVIEW=1`) when a spec changes.

| # | Title | Covers | Claims | Order | Size |
| --- | --- | --- | --- | --- | --- |
| T0464-a1 | BASIS: how a text-name finds its file (research) | todo "BASIS mechanism" open point; HRLHLHCOMP0C-0F, VXx5lDb2L5_aJr7hhpO9UQ (VC 12.0), other MF versions (SE/NE, 2.x J), web per evidence.md | docs/evidence/README.md, reference/micro-focus/** (+README, SHA256SUMS) | first, parallel to anything | S, 1.5 h |
| T0464-a2 | BASIS: implement PREPROCESS(BASIS) with INSERT/DELETE by sequence number, keep each line's file/line for messages | todo BASIS item; refusal at copy_include.rs:321; LIBRARIAN/PANVALET row | crates/cobaltite-parser/src/preprocessing/copy_include.rs (+ new basis module), crates/cobaltite-rules/src/options.rs, crates/cobaltite-semantics/src/options.rs, crates/cobaltite-grammars/src/dialects.rs, parser tests, docs/dialects/compatibility/README.md ×3, docs/todo.md | after a1; if a1 finds no rule: keep the refusal, message names the search, size drops to S | M, 2.5 h; golden full (preprocessing) |
| T0464-c | Coverage gaps 3.0-8.0 and level 16 | STRING without DELIMITED, REWRITE FROM literal at MF:19 (GUID-F9CE37EA, GUID-7FC564F6: by note 4 "the level takes what either page has", so let level 19 take them); WS entry without division/section header at 20-21 (GUID-CDE1F36E, HRLHLHPDF330IMG@5.0-7.0); EXIT ITERATOR at 16 (GUID-08D4E27F: template or mark); search the missing 8.0 image | Cobol.kg, the four specs, diagrams.rs (MF_COVERAGE), compatibility README note 7 + cells 3.0-8.0 ×3, docs/todo.md | first grammar subtask | M, 2 h |
| T0464-d | ED 2.1 English images: fetch the 19 not captured (ENUMID2010IMG, OPERATORIDEXT2010IMG, HRLHLHPDF323IMG, HRLHLHDEBU04IMG, HRLHLHOOXT01IMG, HRLHLHPDFC49IMG, 13 more) from the Wayback Machine, compare bytes with 3.0, name 2.1-2.3 where same, drop `@2.1…` specs and the MF<16..18 marks they justify (ENUM-ID PARTIAL/FINAL/ABSTRACT/CUSTOM-ATTRIBUTE, OPERATOR-ID B-NOT/B-LEFT/B-RIGHT, UNBOUNDED) | todo "ED 2.1 to 2.3" first sub-item; strict mode at MF:16-18 currently reports these as later syntax (valid 2.x code flagged at the downstream level) | reference/micro-focus/enterprise-developer-2.1-en/** (+README, SHA256SUMS), mf specs ENUMID*/OPERATORID*/…, Cobol.kg, docs/dialects/compatibility-notes/strict-mode.md ×3, docs/evidence/README.md, docs/todo.md | after c | M, 2.5 h (if the archive lacks captures: log and stop at fetch, 1 h) |
| T0464-e | Strict gaps at levels 16-18 (65 checks) | POSITION after AT (HRLHLHPDF804/805/821/822IMG), NOT before >=/<=/EQUALS/EXCEEDS (HRLHLHPDF605IMG, GUID-5654E958; START relop apart from the relation condition), decide the `before: accepted` of GUID-DE5C25AD, HRLHLHPDF607IMG, GUID-79A3B97F, GUID-0A827FF0; PERFORM USING at 16-17 (GUID-4FAFD785), SET CONTENT … TO (x) (GUID-924AD690), boolean COMPUTE EQUAL (GUID-DAF10DD2), READ phrase order at 18 (HRLHLHPDFB06/B09/B10IMG), METHOD-ID modifiers (GUID-E8D2C1D1, GUID-12D6F9E9), IMPLEMENTS period at 16-18 (HRLHLHPDZ114IMG@12.0), RM screen phrases (GUID-279929B9 ×19, HRLHLHDRMF07IMG ×10) | Cobol.kg, those specs, strict-mode.md ×3, docs/todo.md | after d. If more than 3 h: e1 = relational/START/POSITION/COMPUTE/SET/READ, e2 = METHOD-ID/IMPLEMENTS/PERFORM USING/RM screen phrases | L, 3 h |
| T0464-f | Drop 2.1-2.3U2 from `partial` (PARTIAL_OPEN is empty since T0103): own known: lines where carry_known stopped, pin MF_STRICT/MF_COVERAGE rows for 16-18, compatibility cells 2.1-2.3U2 ×3 | todo "partial can drop 2.1 to 2.3" | diagrams.rs, mf specs (known: lines), compatibility README ×3, strict-mode.md ×3, docs/todo.md | after e; before T0441-c (both edit `partial`/VERSIONS) | M, 1.5 h; no grammar change: no golden |
| T0464-g | Strict gaps 19-22, native statements (~110 checks) | ADD without TO at 20-22/MF (HRLHLHPDF807IMG@3.0-4.0 ×36), INSPECT BEFORE x OR y at 19-20 (HRLHLHPDF917-920IMG; specs GUID-47BAA2A3, GUID-EF684172, GUID-3E11AFEC, GUID-542ED781), COMPUTE EQUALS / size-error order (HRLHLHPDF816IMG), EXHIBIT (lrpdf907, HRLHLHPDF12907IMG), boolean EVALUATE subject (HRLHLHPDF903IMG), ENTRY mnemonic (HRLHLHPDF901IMG), GOBACK GIVING ADDRESS (HRLHLHPDF912IMG), SUPPRESS without WHEN (HRLHLHPDFC49IMG@12.0), FD STATIC/VOLATILE (HRLHLHPDF301IMG) | Cobol.kg, those specs, diagrams.rs (MF_STRICT), compatibility README note 4 ×3, docs/todo.md | after f | L, 3 h |
| T0464-h | Strict gaps 19-22, managed (JVM 12.0/9.0) syntax (~120 checks) | level-78/property entries, TYPE TO, NULLABLE, ITERATOR-ID, AS IF, SIZE expression, headers with AS, attribute clause, BY OUTPUT (GUID-133F7EF0, 718D1097, C37C8AC1, CCCCC604, 9DC35258, 0B8BD1F7, 39FA2022, E8D2C1D1@12.0, A39F9673, BAE7479C), PERFORM UNTIL EXIT / USING (GUID-1C3D56C7, 77BEC52C, 4FAFD785@12.0), IMPLEMENTS period at 19-22, XML GENERATE CONTENT (GUID-117DEEB2) | Cobol.kg, those specs, diagrams.rs (MF_STRICT), note 4 ×3, docs/todo.md | after g; search for a level page first (each found page makes a line `flagged (sourced)`) | L, 3 h |
| T0464-i | Server Express 4.0 SP1 (EN, level 12) picture census by bytes, then Object COBOL 4.1 | todo "Next after them": reference/micro-focus/server-express-4.0-sp1 (449 GIFs, 395 pages) and -ja (432 GIFs); hash-compare with the 3.0/2.x images; reading table like T0438 for what differs | tests/diagrams/mf-sx40sp1-reading.tsv (new, read by no test), docs/evidence/micro-focus.md ×3 | parallel; feeds T0441 (level 12 = NE 4.0 = SX 4.0); Object COBOL 4.1 (268 GIFs) as a later separate task | M, 2.5 h (SX); OO 4.1 M, 2 h later |

Total about 21 h (raw), 9 sessions. Priority note for the PM: only a1/a2, c and d touch valid code refused (d only in strict mode at 16-18); e-h are missing diagnostics at older levels and i is reading; the user's rule 2026-12-25 may put e-i at medium.

## Notes for others
- 2026-12-25 11:43 pm: priority -> high (user rule 2026-12-25: bugs and valid MF/Pro*COBOL code refused are high).
- 2026-12-25 11:50 pm: split into T0483-T0491 (a1,a2,c,d high: BASIS refused everywhere, valid syntax refused, valid 2.x flagged at level 18; e-i medium: missing diagnostics/reading). Umbrella closed.
