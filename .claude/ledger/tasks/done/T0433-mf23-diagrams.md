---
id: T0433
title: "MF 2.3, 2.3U1, 2.3U2 syntax diagrams: finish the transcription"
owner: grammar-engineer
priority: high
size: L
estimate_h: 3.0
actual_min: 28
progress: 100
state: merged
started: 2026-12-25 04:55
finished: 2026-12-25 06:27
commits: [186112238, 62d9e88b6]
updated: 2026-12-25 06:34
worktree: ../koopa-rs-t0433-mf23-diagrams
branch: t0433-mf23-diagrams
depends: []
claims: [crates/cobaltite-parser/tests/diagrams/mf/**, crates/cobaltite-parser/tests/diagrams/mf-ja-editions-differs.tsv, crates/cobaltite-parser/tests/diagrams.rs, docs/dialects/syntax-diagrams*, docs/*/dialects/syntax-diagrams*, docs/dialects/compatibility-notes/diagrams.md]
---

## Brief

Goal: finish the syntax diagrams of Micro Focus 2.3, 2.3 Update 1 and 2.3 Update 2, whose Japanese Language References are complete in reference/micro-focus/ (enterprise-developer-2.3-ja, -2.3-u1-ja, -2.3-u2-ja, visual-cobol-2.3-u2-ja) but which the overview shows "transcribed in part" (2.3U2: 577 of 677 families; 2.3/2.3U1: 571/575; 2.2U2: 564; 2.2U1: 558; 2.1/2.2: 547).

For each of the 677 families that does not yet name the version: read the picture of that version's page and either add the version to the spec (same syntax), add an @version spec file (different syntax), or mark the version as not having the diagram (the existing before:/versions mechanism). Also settle that version's rows in tests/diagrams/mf-ja-editions-differs.tsv (kinds: bytes, unshown, image-missing, format, english-only).

Start from:
- crates/cobaltite-parser/tests/diagrams.rs: lines 171 (2.x checks), 1940 (PARTIAL_OPEN), 2174 (the "in part" count).
- crates/cobaltite-parser/tests/diagrams/README.md (spec format), mf-ja-editions-differs.tsv header.
- docs/dialects/compatibility-notes/diagrams.md#micro-focus-diagrams (which books are here).
- Prior work: tasks/done/T0392-mf-23-updates-diagram-versions.md, tasks/done/T0103-mf-2x-partial-open.md.

Rules: the manual page is the evidence; a picture that cannot be read (missing image, GIF only) is recorded as such, not guessed. A family the version does not have needs strict mode to report it at that level (PARTIAL_OPEN) or a known: line with the page. If the grammar must change, the change is a separate commit and needs golden full.

Done: every family names the version or says why not; the version's differs rows settled or explained; overview regenerated (COBALTITE_WRITE_OVERVIEW=1, docs en/zh/ja copied back); compatibility README cell for these versions updated in en/zh/ja if they become complete; diagrams test and manual_pages green on EC2; 0 warnings; committed with the trailer. Box: write code first; record "waiting for box" in the Log when only tests are left (each box start needs the user's approval through the PM).

## Time
- 2026-12-25 04:55 → 05:14 grammar-engineer (19 min)
- 2026-12-25 06:19 → 06:27 grammar-engineer (8 min)
- 2026-12-25 06:33 → 06:34 grammar-engineer (1 min)

## Log

- 2026-12-25 04:54 pm: created at the user's request (priority high).
- 2026-12-25 05:05 grammar-engineer (time corrected; this line first said 05:33 by mistake): page scan done (scratchpad t0433/{fam,gap,look,pg,cov,named,miss}.js). Families not naming 2.3/2.3U1/2.3U2: 106/102/100, all with a later first version and before:; no hole (a family naming a version before and after v but not v) in any 2.x version. Their pages in ED23U2/VC23U2 are absent (65), show the bytes of 3.0 (20), or are the JVM expressions page of 2.x (17, already the reason of their before:). Every LR picture shown in ED23U2/VC23U2 has the bytes of a spec naming 2.3U2, except redraws on English one-page chapters (atamso01-12, atadgi01-03 of HRLHLHDMSO01/DDGI01; lrpdf605/607 of HRLHLHDPF608), not-syntax figures (lrclan02-12) and a screenshot (GUID-E74C936D). 2.3U1/2.3 add lrpdf307/308 (HRLHLHPDF402), lrpdfc01 (flowchart), lhglos01 (a check mark) and the English PERFORM page GUID-FF194F09 with the 4.0 pictures (C3B69CFA, D82F2E72, 4FAFD785; ED23 serves only 4FAFD785). Differs: the XMLS rows of every 2.x are lhxmlsNN.gif with the bytes of HRLHLHXMLSnnIMG. Counts 577/575/571 are final; the label "in part" is wrong. progress 40 (scan done; # lines, test, docs left)
- 2026-12-25 05:12 grammar-engineer: edits (worktree, uncommitted): 43 specs get a `#` line (XMLS01/02/09/13, DMSO01-12, DDGI01-03, PDF605, PDF605@2.1-2.3, PDF607, PDF308, BAE7479C, PERFORM 1C3D56C7@4.0-5.0, 77BEC52C@4.0-5.0, 4FAFD785, 4FAFD785@3.0, the 17 JVM expression families); no versions changed. Read by eye against the specs: atamso01-12 same syntax except atamso04 (整数 for identifier), atadgi01-03 same except atadgi03 (no ellipsis after USING), lrpdf607 = the 3.0 picture of HRLHLHPDF607IMG, lrpdf605 = the syntax of HRLHLHPDF605IMG@2.1-2.3, lrpdf308 = HRLHLHPDF308IMG, lrpdf307 an older composite format 1. diagrams.rs: the print "transcribed in part" becomes "N of 677 families drawn, the other M later (`before:`)", and check() fails on a family that names a version before a partial version but not it (0 today; scratchpad hole.js). mf-ja-editions-differs.tsv: 24 XMLS rows noted, one header line. Docs: compatibility/README.md en/zh/ja (2.3U1, 2.3U2 "manual ⁷", note 7, the paragraph on versions before 3.0), compatibility-notes/diagrams.md en/zh/ja, tests/diagrams/README.md (partial bullet).
- 2026-12-25 05:14 grammar-engineer: waiting for box (stopped; a start needs approval). To run: ec2.sh t0433-mf23-diagrams "cargo check --locked -p cobaltite-parser --tests; cargo test --locked --no-fail-fast -p cobaltite-parser --test diagrams; cargo test --locked -p cobaltite-rules --test manual_pages". The overview should not change (no versions or lists changed); if syntax_diagram_overview_is_current fails, rerun with COBALTITE_WRITE_OVERVIEW=1 and copy the docs back. Then commit. No grammar change, so no golden or NIST. progress 85 (all edits done; tests and commit left)
- 2026-12-25 06:26 grammar-engineer: EC2 (debug, CARGO_INCREMENTAL=0): check -p cobaltite-parser --tests 0 warnings; diagrams 10/10 (overview unchanged; prints 547/547/558/564/571/575/577 drawn, 130/130/119/113/106/102/100 later); manual_pages first run 2/3: cited_pages_are_tested, HRLHLHDPF608 stale in manual_pages_exempt.tsv (the specs now name it) -> row removed; then manual_pages 3/3, docs_contents 3/3, diagrams 10/10. Evidence section appended to docs/{,zh/,ja/}evidence/micro-focus.md. target/tmp removed, ec2 line removed. Committed 186112238 (57 files). progress 100
- 2026-12-25 06:33 reviewer: review of 186112238 (read-only, 06:28-06:33, 5 min): verdict must-fix (1 small). Checked OK: new check in diagrams.rs check() is correct (positions by VERSIONS order; drawn = names v by versions/image, later = all named after v, else failure; failures asserted at the end; by_level=true makes "later (`before:`)" honest); nothing else weakened, no fn inserted, no #[test] moved; # notes cite pages present in reference/micro-focus (HRLHLHDMSO01/U908, HRLHLHDDGI01/U914, HRLHLHDPF608, HRLHLHPDF402, HRLHLHPDFB01, HRLHLHPDF60B, GUID-FF194F09, GUID-CF8F85BD, HRLHLHXMLS01-13); lhxmls01/02/09/13 = HRLHLHXMLSnnIMG by SHA-256; HRLHLHPDF60B of ED23U1/U2/VC23U2 shows HRLHLHPDF605IMG with 3.0 bytes; no unnoted 2.3* TSV row; "manual 7" backed (specs naming 2.3U1/U2 run "MF:18 accepted" checks that fail on any gap without known:, plus the new hole check); en/zh/ja changed, CJK spacing clean, evidence sections appended at file end only. MUST-FIX: docs/dialects/compatibility-notes/diagrams.md:15 (zh/ja :17) still says of all LRs before 3.0 "none is transcribed into specifications yet", contradicting the new paragraph below it; reword for 2.1-2.3U2 in en/zh/ja. Doubt (not blocking): HRLHLHPDF607IMG.ebnf # line says "no page HRLHLHPDF60F in ED21 to ED23U2", but reference/micro-focus/enterprise-developer-2.1-en/HRLHLHPDF60F.html exists (image HRLHLHPDF607IMG not downloaded); say "the Japanese ED21".
- 2026-12-25 06:34 grammar-engineer: review fix 62d9e88b6: lead sentence of the pre-3.0 list in compatibility-notes/diagrams.md (en/zh/ja) reworded (2.1 to 2.3U2 partial versions, 2.3 series read); HRLHLHPDF607IMG # line says the Japanese ED21 (the English ED21 has HRLHLHPDF60F). No page ID added, no rerun.

## Result

Commit 186112238 on t0433-mf23-diagrams (57 files). Tests on EC2: parser check 0 warnings, diagrams 10/10, rules manual_pages 3/3, docs_contents 3/3. 2.3, 2.3U1 and 2.3U2 are settled family by family: the counts 571/575/577 of 677 are final (no family to add), the other 106/102/100 begin later and have before:. Details: Log 05:05 and 05:12.

## Notes for others
- 2026-12-25 05:14 grammar-engineer → PM: (1) the search record (folders scanned, pictures read) belongs in docs/evidence/micro-focus.md, which T0435 claims; relay it, or I add it after T0435. The record is in this Log. (2) Decision wanted: ED23 and ED23U1 serve an English GUID-FF194F09 that draws the PERFORM pictures of 4.0 (GUID-C3B69CFA, GUID-D82F2E72 with 4.0 bytes; ED23 serves only GUID-4FAFD785). I followed the precedent of 2.2U2 (known: lines of GUID-4FAFD785): the 2.x specs follow the Japanese HRLHLHPDFB01 (lrpdfb13-18). Naming 2.3U1 in the @4.0-5.0 specs would add MF:18 accepted checks and drop the MF:18 before: checks; say if you want that. (3) strict-mode.md (outside claims) says "the test prints these counts": still true, only the wording of the print changed. (4) Also touched outside the listed claims, no other task claims them: docs/dialects/compatibility/README.md (brief allows), zh/ja compatibility-notes/diagrams.md, tests/diagrams/README.md.
- 2026-12-25 05:15 pm: report checked (uncommitted, 362 files). Decisions: PERFORM stays on the Japanese page HRLHLHPDFB01 as for 2.2U2 (the English GUID-FF194F09 noted in # lines); the search record goes to docs/evidence/micro-focus.md in a separate commit after T0435 commits (claim). Waiting for box (~15 min).
- 2026-12-25 05:38 pm: evidence record may now go into docs/evidence/micro-focus.md in this commit (shared append-only).
- 2026-12-25 06:28 pm: 186112238 checked; review dispatched. T0434 can start after T0433 is ready-to-merge (same files): branch from its tip.
- 2026-12-25 06:33 pm: review must-fix (lead sentence of compatibility-notes/diagrams.md en/zh/ja) + ebnf note sent back; no re-review needed after (reviewer).
- 2026-12-25 06:34 pm: 62d9e88b6 checked (docs + spec comment only); ready-to-merge per reviewer.
- 2026-12-25 06:43 pm: merged in batch 248 (main f863807b4), moved to done.
