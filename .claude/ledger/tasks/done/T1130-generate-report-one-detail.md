---
id: T1130
title: GENERATE of a report with one DETAIL leaves out SUM UPON and the USE procedure of that DETAIL
short: GENERATE 报表名时漏加 SUM 合计
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1130-generate-report
branch: t1130-generate-report
depends: []
claims: []
progress: 100
batch: 296
---

## Brief

HRLHLHRWRI11 rules 11a and 11b: GENERATE report-name (summary) with exactly one DETAIL also does the SUM ... UPON of that DETAIL and its USE BEFORE REPORTING. By reading we leave both out, so totals are wrong without a message. Prove it first with the built program (run, compiled, Java), then correct all three ways; rows and cases, guide with old and new. Compare with GnuCOBOL 3.2 only for GC dialects.

## Cases

design/cases/reports.tsv, REPORT-001 to REPORT-028, programs in apps/cobaltite-cli/tests/table_cases.txt (run, compiled, Java, check, graph).

## Log

- 2026-12-29: proved with the built program of main: SUM A UPON D1 with GENERATE R1 gives 0 in run (MF, IBM, GC) and in compiled and Java (MF); expected 21 and 300. The USE is not performed. UPON D1 D1 adds once. cobc 3.2 gives 21 and 300, also with two DETAILs.
- 14:57 code, cases, rows, design/reports.md and guide written. Not compiled: no machine.
- Patch: ~/.cobaltite/patches/batch296/t1130-generate-report-one-detail.patch

- 14:57-15:11 on i-001a82d76178da5dc: first run green; review point 1 done as rule reports = "ibm" (GC26-3857-3 p. 277), 2 measured (cobc: syntax error, now refused for GC), 3 in the guide. cf5ac4956: precheck ok, table_cases, file_cases, interp and java reports, cobaltite-rules whole, NIST RW101A-RW104A for GC, IBM, ISO1985 (4/4, 40 passed each).

- 15:11 on: second commit, order of the PM (IBM p. 274; tests-for.py). SC26-4301-03 found at spc-systems.com and put into reference/: it is later than GC26-3857-3 and decides. It corrects cf5ac4956 for IBM: without a DETAIL the SUM is added, and an item which is no SOURCE is added once by GENERATE of a report with several DETAILs. Not compiled. Patch: ~/.cobaltite/patches/batch296/t1130-2.patch
- 2026-12-29 16:06 main 71a5ff7b3 taken in, uncommitted, **not compiled, not run**. cf5ac4956 and b4f5a7d1d. table_cases.txt and docs/evidence/README.md conflicted: both sides. Patch: ~/.cobaltite/patches/batch296/t1130-on-main.patch, tests: ~/.cobaltite/patches/batch296/t1130-on-main-tests.txt, and hashes.tsv, NIST RW101A to RW104A.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 14:49-15:11 (22 min)

## Result

cf5ac4956 in t1130-generate-report. See the log and design/reports.md.

## Notes for others

- After T0881 a report with USE BEFORE REPORTING tells `use-reporting` in the graph: REPORT-002 and REPORT-013 then need `graph unknown` in table_cases.txt and in reports.tsv.
- Not checked: GENERATE of a report without CONTROL or without a body group (syntax rule of HRLHLHRWRI11); such a program runs.
- First run: tests-for.py 2c9673b1c, and the RW programs of NIST (a report with several DETAILs and GENERATE of the report would now be refused).

## Review 1 (RETURN)

T1130 3422e01e9: **RETURN, for one point (the refusal for IBM); MF and ISO:1985 are right.** By reading only. The commit is marked not compiled and not tested, so a PASS needs the first run's counts too. I ran nothing, no files written.
1. reports.rs:1016, IBM: `generate r1` with two DETAILs is refused on X3.23-1985 XIII-56 and 66 alone, but IBM's own page allows it and gives the result. OS/VS COBOL GC26-3857-3, p. 277: "If more than one TYPE DETAIL report group is specified, all SUM counters are algebraically incremented as if successive GENERATE statements were issued for each", with one control break test. The Enterprise COBOL 6.4 LR gives the standard's module through the Report Writer Precompiler, and the 6.4 Migration Guide (pp. 38, 53) keeps OS/VS report code. So code that is valid by an IBM page stops, and message and guide say it "has to" name one. Either do p. 277 for IBM, or record the conflict (evidence, design, guide) and say why COBOL 85 wins. The same page also says that without a DETAIL the sums are never incremented, against REPORT-005 and XIII-58, so decide both together. C5 M2 R2 G1 U4
Right by the pages:
- Order: control break, sums, USE, no lines (HRLHLHRWRI11 11a, 11b, 11d; HRLHLHRWRI10 "after any control break processing but before processing of the DETAIL"). First GENERATE: headings first (HRLHLHRWRI17). TERMINATE is not changed, rightly.
- MF refusal: HRLHLHRWRI11 and HRLHLHRWRI17 say "no more than one" DETAIL, without the "not enforced" remark which other rules there have. It is only for GENERATE of the report; GENERATE of a DETAIL still runs. `UPON D1 D1` twice: HRLHLHRWRI10, literally.
- Guide: en, zh and ja agree, with old, new and remedy; its test runs both examples and checks the message.
Notes: (a) `UPON D1 D1` now adds twice for GC too, and the guide says so for all dialects, but no cobc measurement or case is named; by the code GC with two DETAILs and GENERATE of the report adds it once. Measure it. C3 M1 R1 G1 U3. (b) Guide row 3 should say that totals without `UPON` were added before, so such programs stop although those totals did not change. C2 M1 R2 G1 U2. (c) First run: NIST RW101A to RW104A for IBM and ISO1985 as well; I did not find their sources here, so whether the refusal hits one is open.
