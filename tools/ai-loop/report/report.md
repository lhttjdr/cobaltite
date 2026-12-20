# AI loop rehearsal: Harbor Books

Run of 2026-12-20 17:27:05 with `/home/ubuntu/standard-85/w/ai-loop/target/debug/cobaltite` on `ip-172-31-37-18`.

Project: 24 programs, 9 copybooks, 3 test suites, 5 SQL programs.

## Times (seconds)

| Phase | check | lint | format | run + coverage | test (3 suites) | analyze | analyze --base | phase |
|---|---|---|---|---|---|---|---|---|
| initial | 1.961 | 1.985 | 1.487 | 0.757 | 1.77 | 0.596 | - | 26.902 |
| change-program | 1.888 | 2.0 | 0.745 | 0.768 | 1.774 | 0.603 | 0.599 | 24.871 |
| change-copybook | 2.027 | 1.962 | 0.74 | 0.766 | 1.763 | 0.628 | 0.615 | 27.338 |
| delete-program | 1.877 | 1.909 | 0.743 | 0.77 | 1.762 | 0.611 | 0.599 | 25.313 |
| add-program | 1.968 | 1.972 | 1.5 | 0.774 | 1.767 | 0.617 | 0.621 | 27.24 |
| mistake-in-copybook | 1.925 | 1.959 | 0.744 | 0.765 | 1.773 | 0.623 | 0.618 | 22.373 |
| fixed | 1.969 | 2.0 | 0.747 | 0.781 | 1.796 | 0.601 | 0.601 | 26.778 |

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
| initial | 0 (1.998 s) | 0 (0.009 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-program | 0 (1.97 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-copybook | 0 (1.994 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| delete-program | 0 (1.902 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| add-program | 0 (1.933 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| mistake-in-copybook | 1 (0.763 s) | - | - | MATH:0 FMT:0 ORD:36 | 0 |
| fixed | 0 (1.963 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |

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

