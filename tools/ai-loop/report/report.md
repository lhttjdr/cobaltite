# AI loop rehearsal: Harbor Books

Run of 2026-12-20 21:42:39 with `/home/ubuntu/standard-85/w/ai-loop/target/debug/cobaltite` on `ip-172-31-37-18`.

Project: 24 programs, 9 copybooks, 3 test suites, 5 SQL programs.

## Times (seconds)

| Phase | check | lint | format | run + coverage | test (3 suites) | analyze | analyze --base | phase |
|---|---|---|---|---|---|---|---|---|
| initial | 1.857 | 1.887 | 1.304 | 0.685 | 1.545 | 0.556 | - | 33.444 |
| change-program | 1.853 | 1.877 | 0.649 | 0.676 | 1.543 | 0.553 | 0.536 | 31.584 |
| change-copybook | 1.889 | 1.907 | 0.662 | 0.686 | 1.567 | 0.554 | 0.554 | 34.007 |
| delete-program | 1.826 | 1.822 | 0.648 | 0.68 | 1.539 | 0.551 | 0.534 | 31.506 |
| add-program | 1.837 | 1.927 | 1.316 | 0.697 | 1.543 | 0.548 | 0.558 | 33.78 |
| mistake-in-copybook | 1.89 | 1.902 | 0.65 | 0.682 | 1.549 | 0.559 | 0.556 | 24.205 |
| fixed | 1.931 | 1.577 | 0.656 | 0.691 | 1.555 | 0.552 | 0.551 | 32.82 |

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
| initial | 0 (1.916 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-program | 0 (1.919 s) | 0 (0.009 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-copybook | 0 (1.921 s) | 0 (0.009 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| delete-program | 0 (1.836 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| add-program | 0 (1.861 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| mistake-in-copybook | 1 (0.684 s) | - | - | MATH:0 FMT:0 ORD:36 | 0 |
| fixed | 0 (1.826 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |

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

