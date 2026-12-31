---
id: T1270
title: "GnuCOBOL: SUBTRACT, ADD, SET DOWN BY and SUBTRACT CORRESPONDING on an unsigned COMP-5 item which goes below zero"
short: "GnuCOBOL：无符号 COMP-5 减到负数时结果错"
batch: 307
state: merged
priority: medium
branch: t1256-usage
size: S
estimate_h: 3
sprint: 306
from_sprint: 304
depends: []
claims: []
progress: 100
actual_min: 391
updated: 2026-12-31 21:00
kind: code
phases: [study, design, code, unit]
---

## Brief

PIC 9(4) COMP-5, N = 0, SUBTRACT 1 FROM N: cobc 3.2 gives 65535, run and Java 1. ADD -3 to 1: 65534, ours 2; SET N DOWN BY 1: 65535, ours 1; SUBTRACT CORRESPONDING 65533, ours 3. COMPUTE and GIVING agree with cobc. Measured values: ~/.cobaltite/scratch-moved/T1253-review/negative.log. Measure too: other sizes, signed items, COMP-X, COMP, INDEX, ON SIZE ERROR, binary-truncate no, other -std. GC dialects alone: Micro Focus follows its page. Before T1253.

## Time
- 2026-12-31 07:01 → 2026-12-31 08:30 runtime-engineer (89 min)
- 2026-12-30 20:57 → 2026-12-30 21:15 feasibility-checker (18 min)
- 2026-12-30 20:11 → 2026-12-30 20:44 feasibility-checker (33 min)
- 2026-12-30 19:18 → 2026-12-30 20:00 feasibility-checker (42 min)

## Log

- 2026-12-31 21:00 pushed with delivery 307 (main 29a360b0dc).
- 2026-12-30 20:00 feasibility-checker: study (studies/T1270.md) and design handed over: NUM-740 to 757, design/move-arithmetic.md. Found: level 66 as receiver (NUM-754, defect row); 9(2)V99 COMP-5 with two operands and -std=ibm gives 2.00, ours 6.00
- 2026-12-30 20:00 PM: it changes results, so it is no small task by the README: its study is checked by a second reviewer beside the review of the design, though the gate took "small:".
- 2026-12-30 20:44 feasibility-checker: study round 2 handed over; design 67fad53ba is ready with proof (NUM-740 to 764, T1270-rules.log) and is submitted when the study has passed: gate.py submit T1270 design feasibility-checker "67fad53ba". New: rule 3 (NOT ON SIZE ERROR alone with COMP-5 in every arithmetic statement), PERFORM VARYING with COMP which is cut. Findings: two operands with -std=ibm and mvs change nothing in an item with decimals; GC+MVS says binary = "bytes", bs2000 cuts
- 2026-12-30 20:47 PM: cut: rules 1, 1a, 2 here; NOT ON SIZE ERROR alone is T1283 (stays as today until then). P15: bs2000 gets its rule for COMP (cut to the picture) in the same commit, first; no right result changes there.
- 2026-12-30 21:01 PM: no new work is begun (user): after what runs now it waits.
- 2026-12-30 21:15 feasibility-checker: design handed over: 3a62b3363, NUM-740 to 768 without 760; rule 3 cut out for T1283, which is not begun (its text and rows: 67fad53ba, design/probes/gc-add-below-zero/not-alone.txt)
- 2026-12-31 07:06 runtime-engineer: took over the uncommitted code (41 files, no commit): 48 files with GC+BS2000 rule set, literals-of-add, rules 1/1a/2 in ir/runtime/llvm/java, docs en/zh/ja, cases NUM-740 to 768 without 760; fixed compile of tests/files.rs, probe NOT_MEASURED, hash regeneration, rules in Fujitsu/Hitachi/ISO; docs tests 11 green, rules tests green locally
- 2026-12-31 07:20 runtime-engineer: pool tests: gc_add_below_zero 93 cases with run/compiled/Java; found COMP-1/COMP-2 DISPLAY exponent differs from cobc 3.2 (ours E+08, cobc E+8): fixed Floating::display and Cobol.show, updated gnucobol.rs/floating tests, guide row in three languages; fixed NUM-758/751 expectations and Java refusal words, harness program class name and path; commit 4b2a94051 in t1256-usage
- 2026-12-31 07:44 runtime-engineer: pool green on 4b2a94051: gc_add_below_zero 2 passed (93 cases), runtime lib 301, interp gnucobol 80; Java runtime compilation on the pool JDK fails on a base warning of the tested branch (Cobol.java:307 Left.append from side-t1221, -Xlint:all -Werror), not T1270; being checked with a test-only javac wrapper
- 2026-12-31 08:25 runtime-engineer: code gate submitted (proof whole): commit 4b2a94051; green: gc_add_below_zero 2/2 (93 blocks), arithmetic_cases guide test, runtime lib 301, interp gnucobol 80, rules and docs tests locally; Java gnucobol test on the pool JDK is blocked by a base warning Cobol.java:307 (side-t1221 Left.append, -Xlint:all -Werror), not T1270. Session closed; code review and unit loop next.
- 2026-12-31 09:22 runtime-engineer: code review returned; fixes written: LLVM inline_compute bails STEPS signed cut Binary; Java floating rule 2 for embedded unsigned4 (SET/PERFORM VARYING); CobolMarkup.generated Native/Integer; IR figurative ZERO as literal 0 alone with ZERO bit (phrase rule), mixed packed/COMP-5 target split for P; Java showCut for scaled cut Binary; docs rows for DISPLAY cut binary and JSON/XML of binary, MF bullet corrected en/zh/ja; cases NUM-769 to 774, rows_match_cases sync, Java NUM-753 without SORT; selfcheck updated. Pool tests queued (pool busy with other tasks). Open: run tests gc_add/gc_comp5, precheck, commit, gate.
- 2026-12-31 11:15 runtime-engineer: review fixes committed 95d05533a and f1930cc84; code gate resubmitted: gc_add_below_zero 3 passed (17/104 selected incl NUM-769..774, 753, 754; rows_match_cases all 104), gc_comp5 5 passed, older NUM-753 Java now right; precheck commit/text/check/clippy/rules/results ok (tests lost spot twice); golden full 3 passed; types 30, probes 2, sql arithmetic 1; 331 Changed-results told in b784 commit (GC, GC+..., IBM, RM, HITACHI..., message list and guide rows). Open: code review; pre-existing branch failures debug lines/sql paths not ours.
- 2026-12-31 12:15 runtime-engineer: second-return fixes committed f41bbee43: mixed targets one Compute with ADDS_SMALL_PACKED (NUM-775, value evaluated once, order kept); ZERO reverted to literal 0 with phrase rule (NUM-772); design/docs rules for DISPLAY cut BINARY (GC readable only), JSON/XML Native/Integer (GC, IBM, ISO 1985 tested), ISO COMP-1/2 exponent, ZERO; probe outputs file; rows/probe/docs fixed; fixed pre-existing unit tests (when K PIC 99, JAVA_LANG names); local tests green (tests/unit/suites logs); precheck f1930cc84 on f41bbee43 ok (807 s, all steps; selfcheck logs precheck.log). Open: review.
## Result
Code complete for T1270; review 2 fixes done. Affected: docs/using/other-results rows (see guide) for counter below zero, loop upward, bs2000, DISPLAY cut binary, JSON/XML binary, COMP-1/2 exponent (incl ISO), 4-byte operand.
- 2026-12-31 12:37 runtime-engineer: return 3 fixes committed 7b094fcdc: ZERO removed from the Not one integer list (design/move-arithmetic.md, statements.rs comment); rows NUM-775/776 cite design/move-arithmetic.md and ISO 1985 source recorded in outputs.txt/row 694; selfcheck row counts/sources corrected (36 rows, 107 blocks, outputs.txt for NUM-771/774, NUM-772 design). Docs/design_cases tests 11 passed locally; precheck f1930cc84 on f41bbee43 ok (807 s). Open: review.
- 2026-12-31 13:05 runtime-engineer: return 3 fixes committed 7b094fcdc and 82fdaadc8 (T1253 round 3 in the same branch): ZERO removed from Not one integer list design:88/statements.rs:2558-2561; rows 775/776/ISO cite design; selfcheck 36 rows/107 blocks/outputs for 771/774; tabs and refusal sentence and GCX rows/blocks for T1253; precheck f1930cc84 on f41bbee43 ok 807 s all steps; 59 blocks + gc_add 20 selected + docs 11 green locally; gates resubmitted.
- 2026-12-31 14:22 runtime-engineer: T1270 unit loop on 7b094fcdc in pool: gc_add_below_zero 3 passed (107 blocks), gc_comp5_characters 6 passed, rows_match_cases included; golden full 3 (1/510/459), rules 46, docs 11, types 30, probes 2, gnucobol literals 1, sql arithmetic 1. Full precheck against main: commit/text/check/clippy/rules/results ok, tests FAILED only in 6 cobaltite-java targets on the base warning Cobol.java:307 (side-t1221 Left.append, unused try resource lock with -Werror), not T1270; log precheck-main.log. Logs tests.log/suites.log/unit.log/precheck.log in selfcheck/T1270-logs; unit gate submitted. Open: base Java warning/review decision.
- 2026-12-31 14:35 pm: T1270 unit PASSED (7b094fcdc); ready to merge into next after sprint 306 push (with T1253 on t1256-usage).
