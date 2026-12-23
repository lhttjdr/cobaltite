---
id: T0035
title: "MF XML syntax: limits of HRLHLHXMLS16; XML Extensions"
owner: grammar-engineer
state: merged
priority: medium
size: S
estimate_h: 1.5
actual_min: 21
progress: 100
started: 2026-12-23 13:50
finished: 2026-12-23 14:16
worktree: ../koopa-rs-t0035-mf-xml-limits
branch: t0035-mf-xml-limits
depends: []
claims:
  - crates/cobaltite-grammars/**
  - crates/cobaltite-semantics/**
evidence: [HRLHLHXMLS16, GUID-889B3758]
commits: [c9517edab, d9a2919b6]
updated: 2026-12-23
---

## Brief

todo.md "Syntax of Micro Focus": enforce the other limits of HRLHLHXMLS16 (no level 78 in an XD, no AT END or INVALID KEY, names beginning PREXML--). XML Extensions (GUID-94C902E2) wait for lixmlall/lixmlrpl/lixmldef.cpy or another manual (manual-researcher).

## Time

- 2026-12-23 13:50 → 14:05 (15 min) grammar-engineer
- 2026-12-23 14:10 → 14:16 (6 min) grammar-engineer (review round)

## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-23 13:52 grammar-engineer: HRLHLHXMLS16 read (ED 2.1 en, VC 8.0 ja; same in 2.1-11.0): the level-78 rule is "a 78 used in an XD is described in that XD; one of an XD only in that XD and the procedure division", not "no 78 in an XD" as todo said.
- 2026-12-23 13:56 code: new crates/cobaltite-semantics/src/xml_syntax.rs (after resolve), ids check.data.xd-constant, check.files.xml-phrase, check.names.prexml (docs/json.md en/zh/ja); NOT AT END / NOT INVALID KEY refused (page silent). build.rs: an XD is now a file description, so its records belong to its file (were attached to the FD before it).
- 2026-12-23 13:58 tests: 3 new in cobaltite-interp/tests/micro_focus.rs, 6/6 xml tests pass on EC2.
- 2026-12-23 14:01 XML Extensions searched again (reference/: only GUID-889B3758 gives XML-data-group of lixmldef.cpy; web: Bing nothing, GitHub needs login); recorded in docs/evidence.md en/zh/ja; refusal stays. todo.md: limits part removed. Progress 70 (code+docs done; full related tests running).
- 2026-12-23 14:04 EC2: check --workspace --tests 0 warnings; -p cobaltite-semantics -p cobaltite-interp all binaries ok (micro_focus 167 passed, 4 ignored); cli --test json 20/20; rules --test manual_pages 3/3. Committed c9517edab. Also touched outside claims, as the brief asked: crates/cobaltite-interp/tests/micro_focus.rs (tests), docs/ (json, compatibility, evidence en/zh/ja; todo).

- 2026-12-23 14:15 review round: (1) level 78 names in values of other 78s scanned in xml_syntax.rs (resolver skips constantEntry), both directions tested; a name described further on is taken as the resolver does in clauses; (2) Settings.prexml added in crates/cobaltite-rules/src/options.rs (outside claims; not claimed by a running task), set by PREPROCESS(PREXML), reset by NOPREPROCESS; checks run with it and no XML file, tested; (3) compatibility.md en/zh/ja: AT END on other files is a reading, not words of the page. EC2: check 0 warnings; interp micro_focus 167 passed 4 ignored; semantics + rules all ok (24 binaries). Commit d9a2919b6.
## Result
Review round: d9a2919b6 adds the level 78 check in values of other 78s, PREPROCESS(PREXML) without an XML file (Settings.prexml), and marks the AT END reading in the docs.

c9517edab on t0035-mf-xml-limits. New crates/cobaltite-semantics/src/xml_syntax.rs checks HRLHLHXMLS16 in a source with an XD or ORGANIZATION IS XML: level 78 scope of an XD (check.data.xd-constant; the page does not forbid 78 in an XD, todo misquoted it), AT END / INVALID KEY of READ/WRITE of an XML file (check.files.xml-phrase; NOT forms refused as the page is silent), PREXML-- names in the data division (check.names.prexml). build.rs: XD records now belong to the XD file (before: to the preceding FD). Tests: level_78_of_an_xd_stays_in_it, xml_files_have_no_at_end_or_invalid_key, prexml_names_are_kept_for_the_preprocessor (interp micro_focus.rs). XML Extensions: still no copybook text (only GUID-889B3758, XML-data-group); search in docs/evidence.md#mf-xml-extensions; refusal stays, todo keeps that item. No grammar change, so golden/NIST left to the batch.

## Notes for others
- 2026-12-23 13:48 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
- 2026-12-23 14:06 pm: verified c9517edab (trailer, clean tree); sent to rules-reviewer.
- 2026-12-23 14:09 pm: review pass with finding 1 (78 used in the VALUE of another 78 not seen: resolve.rs skips constantEntry) and doubt 1 (PREPROCESS(PREXML) without an XML file gets no PREXML-- check); both sent back to the author; doubt 2 docs: mark the LINE SEQUENTIAL reading as a reading.
- 2026-12-23 14:17 pm: d9a2919b6 verified (trailer, clean); review points fixed (targeted round, no second review); Settings.prexml in rules/options.rs accepted; ready-to-merge.
- 2026-12-23 15:00 pm: merged in batch 228 (main 1f379949a, 3015/0, oracle 44+10+4).
