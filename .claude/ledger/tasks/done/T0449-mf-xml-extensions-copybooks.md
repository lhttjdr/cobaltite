---
id: T0449
title: "MF XML Extensions (GUID-94C902E2): find the text of lixmlall.cpy, lixmlrpl.cpy and siblings"
owner: manual-researcher
priority: medium
size: S
estimate_h: 1.0
actual_min: 21
progress: 100
started: 2026-12-25 08:08
finished: 2026-12-25 08:30
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0449-mf-xml-extensions
branch: t0449-mf-xml-extensions
depends: []
claims: [docs/evidence/README.md (own section), reference/, docs/{,zh/,ja/}dialects/compatibility/execution.md (XML Extensions bullet)]
evidence: [GUID-4119B965, GUID-AAA1CAEE, GUID-5C5BE432, GUID-A1EA9089, GUID-889B3758, GUID-2F057417, RM/COBOL XML Extensions 12.20 pp. 87 and 99-102]
commits: [4d8aa5c40, eae212b6d, 1760adfe1]
updated: 2026-12-25 08:30
---

## Brief

From docs/todo.md (section Syntax of Micro Focus). Research only: amc, Wayback, browser (Yahoo! JAPAN); download what is found into reference/ with README row and SHA256SUMS line.

## Time

- 2026-12-25 08:08 → 08:25 manual-researcher (17 min)
- 2026-12-25 08:25 → 08:27 manual-researcher (2 min)
- 2026-12-25 08:28 → 08:30 manual-researcher (2 min)

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).
- 2026-12-25 08:12 manual-researcher: reference/: RM 12.20 guide pp. 99-102 and VC 11.0 ja GUID-4119B965, GUID-AAA1CAEE give the full text of lixmltrm.cpy and lixmldsp.cpy (missed by the 12-23 record); lixmlrpl.cpy text absent.
- 2026-12-25 08:16 manual-researcher: web: Yahoo JP 13 queries, Bing 2, WebSearch 3 -> only manual pages; Google/DDG captcha, grep.app Vercel checkpoint (not passed); docplayer DNS fails; microfocus.com PDFs -> opentext 404.
- 2026-12-25 08:20 manual-researcher: Wayback VC 2.2 XML Extensions guide (capture 20240718, two byte ranges) -> same text as 11.0; kept as reference/micro-focus/visual-cobol-2.2-xml-extensions.pdf. Progress 100% (all brief steps: reference, amc, Wayback, browser, record).
- 2026-12-25 08:24 manual-researcher: commit 4d8aa5c40 (evidence en/zh/ja, reference README row, SHA256SUMS line).

- 2026-12-25 08:26 manual-researcher: PM request: execution.md (en/zh/ja) XML Extensions bullet gets the lixmltrm/lixmldsp facts (GUID-4119B965, GUID-AAA1CAEE); comment of xml_of_micro_focus_is_refused (micro_focus.rs:3071, no other task claims it) names both pages for manual_pages; commit eae212b6d. manual_pages not run (EC2 not up).

- 2026-12-25 08:30 manual-researcher: review point 1: en/zh bullet now names Display-Status for the second PERFORM (ja already did); commit 1760adfe1. Point 2 left as is (PM: acceptable).

## Result

Conclusion: the text of lixmlrpl.cpy (the REPLACE operands, hence what each XML statement expands to and the CALL arguments) is in no manual or web page found; it ships only with the product (sample/xmlext). The refusal at the copybook stays; the todo item stays open.

Newly established from the books (VC 11.0 ja book GUID-94C902E2; the same in the VC 2.2 guide and the RM/COBOL 12.20 guide):
- lixmltrm.cpy full text (GUID-4119B965; RM 12.20 p. 102); lixmldsp.cpy full text, paragraph Display-Status (GUID-AAA1CAEE; RM p. 101).
- lixmlall.cpy = REPLACE whose operands are COPY "lixmlrpl.cpy", then COPY "lixmldef.cpy" (GUID-5C5BE432, GUID-A1EA9089; RM pp. 99-100).
- lixmldef.cpy: the MF layout of XML-data-group (GUID-889B3758; differs from RM's); constant names without values except the trace flags 0/1/3 (GUID-2F057417).
- xmlif entry points only via trace output: XMLImportFile (GUID-2F057417), XMLTrace, XMLSetVersion, XMLInitialize, XMLExportFile, XMLTerminate (RM 12.20 p. 87); XML INITIALIZE calls XMLSetVersion first.

Tests: none new needed; the refusal is already pinned in crates/cobaltite-interp/tests/micro_focus.rs:3082 (names GUID-94C902E2, GUID-889B3758).
Docs: docs/{,zh/,ja/}evidence/README.md (own section at the end); reference/README.md row and SHA256SUMS line. Licence: no copybook text copied into code.

## Notes for others

- PM: done in eae212b6d at your request. To run: cargo test -p cobaltite-rules --test manual_pages (cited_pages_are_tested) at the batch.
- 2026-12-25 08:25 pm: verified 4d8aa5c40 (PDF not committed, SHA line only). lixmlrpl.cpy text not found; refusal stays. Author asked to add the execution.md bullet; then docs review.
- 2026-12-25 08:30 pm: docs review returned (see review report relayed by PM); fixes sent to author.
- 2026-12-25 08:41 pm: review passed; ready-to-merge.
- 2026-12-25 10:00 pm: merged in batch 252 (main c5c3ee058).
