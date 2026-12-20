# AI loop rehearsal: Harbor Books

Run of 2026-12-20 19:30:21 with `/home/ubuntu/standard-85/w/ai-loop/target/debug/cobaltite` on `ip-172-31-37-18`.

Project: 24 programs, 9 copybooks, 3 test suites, 5 SQL programs.

## Times (seconds)

| Phase | check | lint | format | run + coverage | test (3 suites) | analyze | analyze --base | phase |
|---|---|---|---|---|---|---|---|---|
| initial | 1.875 | 1.902 | 1.493 | 0.766 | 1.768 | 0.6 | - | 33.604 |
| change-program | 1.955 | 2.007 | 0.743 | 0.768 | 1.756 | 0.613 | 0.61 | 32.684 |
| change-copybook | 2.226 | 1.997 | 0.799 | 0.765 | 1.764 | 0.625 | 0.629 | 35.825 |
| delete-program | 1.964 | 2.24 | 0.936 | 0.952 | 2.173 | 0.739 | 0.712 | 42.061 |
| add-program | 2.187 | 1.905 | 1.686 | 0.874 | 2.031 | 0.629 | 0.64 | 43.846 |
| mistake-in-copybook | 1.833 | 1.825 | 0.768 | 0.78 | 1.835 | 0.59 | 0.603 | 24.442 |
| fixed | 1.65 | 1.713 | 0.741 | 0.761 | 1.758 | 0.592 | 0.603 | 33.292 |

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
| initial | 0 (1.994 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-program | 0 (1.988 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-copybook | 0 (2.015 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| delete-program | 0 (2.311 s) | 0 (0.009 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| add-program | 0 (2.184 s) | 0 (0.009 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| mistake-in-copybook | 1 (0.765 s) | - | - | MATH:0 FMT:0 ORD:36 | 0 |
| fixed | 0 (1.933 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |

## Graph offsets and Java coverage mapped to COBOL

| Phase | layout matched/items (differ, missing) | Java batch translate | Java run same output | statements matched / differ / missed (code, no code) | procedures matched / differ / missed | branches matched / differ / missed (code, no code) |
|---|---|---|---|---|---|---|
| initial | 448/448 (0, 0) | 0 | true | 267 / 0 / 0 / 10 | 10 / 0 / 1 | 54 / 0 / 10 / 10 |
| change-program | 448/448 (0, 0) | 0 | true | 267 / 0 / 0 / 10 | 10 / 0 / 1 | 54 / 0 / 10 / 10 |
| change-copybook | 455/455 (0, 0) | 0 | true | 267 / 0 / 0 / 10 | 10 / 0 / 1 | 54 / 0 / 10 / 10 |
| delete-program | 444/444 (0, 0) | 0 | true | 261 / 0 / 0 / 9 | 10 / 0 / 1 | 51 / 0 / 9 / 10 |
| add-program | 458/458 (0, 0) | 0 | true | 265 / 0 / 0 / 10 | 10 / 0 / 1 | 52 / 0 / 10 / 10 |
| mistake-in-copybook | 452/452 (0, 0) | 1 | - | copy/ORDLINE.cpy:7:12: not understood: 10 LINE-PRICE PIC S9(5)V99 COMP-3 | | |
| fixed | 458/458 (0, 0) | 0 | true | 265 / 0 / 0 / 10 | 10 / 0 / 1 | 52 / 0 / 10 / 10 |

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

