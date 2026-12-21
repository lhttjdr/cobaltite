# AI loop rehearsal: Harbor Books

Run of 2026-12-20 22:28:06 with `/home/ubuntu/standard-85/w/ai-loop/target/debug/cobaltite` on `ip-172-31-37-18`.

Project: 24 programs, 9 copybooks, 3 test suites, 5 SQL programs.

## Times (seconds)

| Phase | check | lint | format | run + coverage | test (3 suites) | analyze | analyze --base | phase |
|---|---|---|---|---|---|---|---|---|
| initial | 1.883 | 1.889 | 1.317 | 0.688 | 1.57 | 0.559 | - | 34.316 |
| change-program | 1.907 | 1.622 | 0.661 | 0.702 | 1.554 | 0.553 | 0.543 | 32.021 |
| change-copybook | 1.565 | 1.597 | 0.662 | 0.687 | 1.563 | 0.551 | 0.553 | 33.658 |
| delete-program | 1.544 | 1.574 | 0.651 | 0.694 | 1.551 | 0.548 | 0.536 | 31.813 |
| add-program | 1.562 | 1.605 | 1.305 | 0.694 | 1.547 | 0.541 | 0.541 | 33.667 |
| mistake-in-copybook | 1.595 | 1.577 | 0.652 | 0.683 | 1.543 | 0.545 | 0.543 | 24.135 |
| fixed | 1.582 | 1.575 | 0.654 | 0.692 | 1.531 | 0.551 | 0.549 | 33.49 |

## Exits and JSON

| Phase | check | lint | format | run | end | tests | analyze |
|---|---|---|---|---|---|---|---|
| initial | 0 | 0 | 1/0 | 0 | returned | MATH:0 FMT:0 ORD:0 | 0 |
| change-program | 0 | 0 | 0/- | 0 | returned | MATH:0 FMT:0 ORD:0 | 0 |
| change-copybook | 0 | 0 | 0/- | 0 | returned | MATH:0 FMT:0 ORD:0 | 0 |
| delete-program | 0 | 0 | 0/- | 0 | returned | MATH:0 FMT:0 ORD:0 | 0 |
| add-program | 0 | 0 | 1/0 | 0 | returned | MATH:0 FMT:0 ORD:0 | 0 |
| mistake-in-copybook | 1 | 1 | 0/- | 1 | not-run | MATH:0 FMT:0 ORD:36 | 0 |
| fixed | 0 | 0 | 0/- | 0 | returned | MATH:0 FMT:0 ORD:0 | 0 |

## Compiled and Java coverage

| Phase | compile | compiled run | same counts as run | Java suites | JaCoCo files of COBOL |
|---|---|---|---|---|---|
| initial | 0 (1.924 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-program | 0 (1.912 s) | 0 (0.009 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-copybook | 0 (1.913 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| delete-program | 0 (1.839 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| add-program | 0 (1.828 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| mistake-in-copybook | 1 (0.682 s) | - | - | MATH:0 FMT:0 ORD:36 | 0 |
| fixed | 0 (1.828 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |

## Graph offsets and Java coverage mapped to COBOL

| Phase | layout matched/items (differ, missing) | Java batch translate | Java run same output | statements matched / differ / missed (code, no code) | procedures matched / differ / missed | branches matched / differ / missed (code, no code) |
|---|---|---|---|---|---|---|
| initial | 448/448: 0 differ, 0 missing | 0 | True | 268 / 0 / 0/10 | 11 / 0 / 0 | 55 / 0 / 10/9 |
| change-program | 448/448: 0 differ, 0 missing | 0 | True | 268 / 0 / 0/10 | 11 / 0 / 0 | 55 / 0 / 10/9 |
| change-copybook | 455/455: 0 differ, 0 missing | 0 | True | 268 / 0 / 0/10 | 11 / 0 / 0 | 55 / 0 / 10/9 |
| delete-program | 444/444: 0 differ, 0 missing | 0 | True | 262 / 0 / 0/9 | 11 / 0 / 0 | 52 / 0 / 9/9 |
| add-program | 458/458: 0 differ, 0 missing | 0 | True | 266 / 0 / 0/10 | 11 / 0 / 0 | 53 / 0 / 10/9 |
| mistake-in-copybook | 452/452: 0 differ, 0 missing | 1 | - | - | | |
| fixed | 458/458: 0 differ, 0 missing | 0 | True | 266 / 0 / 0/10 | 11 / 0 / 0 | 53 / 0 / 10/9 |

## Graph levels and literal dynamic SQL

| Phase | format | full lines | control lines | full without REACHES = control | summary lines | summary = full filtered | literal EXECUTE IMMEDIATE edges | issues |
|---|---|---|---|---|---|---|---|---|
| initial | 9 | 3499 | 3013 | True | 234 | True | statement:SQL005//#6: READS column:AUDIT_LOG.SEQ_NO WRITES table:AUDIT_LOG | none |
| change-program | 9 | 3499 | 3013 | True | 234 | True | statement:SQL005//#6: READS column:AUDIT_LOG.SEQ_NO WRITES table:AUDIT_LOG | none |
| change-copybook | 9 | 3513 | 3027 | True | 234 | True | statement:SQL005//#6: READS column:AUDIT_LOG.SEQ_NO WRITES table:AUDIT_LOG | none |
| delete-program | 9 | 3434 | 2957 | True | 229 | True | statement:SQL005//#6: READS column:AUDIT_LOG.SEQ_NO WRITES table:AUDIT_LOG | none |
| add-program | 9 | 3529 | 3017 | True | 234 | True | statement:SQL005//#6: READS column:AUDIT_LOG.SEQ_NO WRITES table:AUDIT_LOG | none |
| mistake-in-copybook | 9 | 3494 | 2996 | True | 234 | True | statement:SQL005//#6: READS column:AUDIT_LOG.SEQ_NO WRITES table:AUDIT_LOG | none |
| fixed | 9 | 3529 | 3017 | True | 234 | True | statement:SQL005//#6: READS column:AUDIT_LOG.SEQ_NO WRITES table:AUDIT_LOG | none |

## JSON documents: bytes and fields

| Phase | check bytes | lint bytes | run bytes | test suites (bytes) | fields checked | problems |
|---|---|---|---|---|---|---|
| initial | 670 | 669 | 1327 | MATH:1002, FMT:888, ORD:910 | 6/6 parsed | 0 |
| change-program | 670 | 669 | 1327 | MATH:1002, FMT:888, ORD:910 | 6/6 parsed | 0 |
| change-copybook | 670 | 669 | 1327 | MATH:1002, FMT:888, ORD:910 | 6/6 parsed | 0 |
| delete-program | 647 | 646 | 1304 | MATH:1002, FMT:888, ORD:887 | 6/6 parsed | 0 |
| add-program | 670 | 669 | 1327 | MATH:1002, FMT:888, ORD:887 | 6/6 parsed | 0 |
| mistake-in-copybook | 4630 | 4629 | 15521 | MATH:1002, FMT:888, ORD:8867 | 6/6 parsed | 0 |
| fixed | 670 | 669 | 1327 | MATH:1002, FMT:888, ORD:887 | 6/6 parsed | 0 |

## Graph drill-down: analyze --program

| Phase | program | unit lines | shared | links | lines | manifest | issues |
|---|---|---|---|---|---|---|---|
| initial | ORD001 | 654 | 8 | 0 | 662 | ORD001/full/1 unit | none |
| initial | TESTMATH | 162 | 1 | 4 | 168 | TESTMATH/full/1 unit | none |
| change-program | ORD001 | 654 | 8 | 0 | 662 | ORD001/full/1 unit | none |
| change-program | TESTMATH | 162 | 1 | 4 | 168 | TESTMATH/full/1 unit | none |
| change-copybook | ORD001 | 656 | 8 | 0 | 664 | ORD001/full/1 unit | none |
| change-copybook | TESTMATH | 162 | 1 | 4 | 168 | TESTMATH/full/1 unit | none |
| delete-program | ORD001 | 656 | 8 | 0 | 664 | ORD001/full/1 unit | none |
| delete-program | TESTMATH | 162 | 1 | 4 | 168 | TESTMATH/full/1 unit | none |
| add-program | ORD001 | 699 | 8 | 0 | 707 | ORD001/full/1 unit | none |
| add-program | TESTMATH | 162 | 1 | 4 | 168 | TESTMATH/full/1 unit | none |
| mistake-in-copybook | ORD001 | 687 | 8 | 0 | 695 | ORD001/full/1 unit | none |
| mistake-in-copybook | TESTMATH | 162 | 1 | 4 | 168 | TESTMATH/full/1 unit | none |
| fixed | ORD001 | 699 | 8 | 0 | 707 | ORD001/full/1 unit | none |
| fixed | TESTMATH | 162 | 1 | 4 | 168 | TESTMATH/full/1 unit | none |

## Diagnostics

| Phase | check total (copybook/with chain) | lint total | issues |
|---|---|---|---|
| initial | 0 (0/0) | 0 | none |
| change-program | 0 (0/0) | 0 | none |
| change-copybook | 0 (0/0) | 0 | none |
| delete-program | 0 (0/0) | 0 | none |
| add-program | 0 (0/0) | 0 | none |
| mistake-in-copybook | 15 (12/12) | 15 | none |
| fixed | 0 (0/0) | 0 | none |

