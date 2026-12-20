# AI loop rehearsal: Harbor Books

Run of 2026-12-20 16:00:04 with `/home/ubuntu/standard-85/w/ai-loop/target/debug/cobaltite` on `ip-172-31-37-18`.

Project: 24 programs, 9 copybooks, 3 test suites, 5 SQL programs.

## Times (seconds)

| Phase | check | lint | format | run + coverage | test (3 suites) | analyze | analyze --base | phase |
|---|---|---|---|---|---|---|---|---|
| initial | 1.979 | 1.977 | 1.492 | 0.763 | 1.756 | 0.654 | - | 26.935 |
| change-program | 1.97 | 1.925 | 0.73 | 0.752 | 1.757 | 0.673 | 0.607 | 25.043 |
| change-copybook | 2.012 | 1.973 | 0.716 | 0.751 | 1.743 | 0.648 | 0.623 | 27.121 |
| delete-program | 1.912 | 1.859 | 0.718 | 0.766 | 1.751 | 0.641 | 0.599 | 27.371 |
| add-program | 2.044 | 1.708 | 1.443 | 0.761 | 1.772 | 0.658 | 0.607 | 32.676 |
| mistake-in-copybook | 1.73 | 1.738 | 0.719 | 0.752 | 1.741 | 0.79 | 0.75 | 24.188 |
| fixed | 2.076 | 1.768 | 0.736 | 0.757 | 1.756 | 0.641 | 0.605 | 26.744 |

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
| initial | 0 (2.045 s) | 0 (0.007 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-program | 0 (2.029 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| change-copybook | 0 (2.042 s) | 0 (0.008 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| delete-program | 0 (1.953 s) | 0 (0.007 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| add-program | 0 (1.984 s) | 0 (0.046 s) | True | MATH:0 FMT:0 ORD:0 | 0 |
| mistake-in-copybook | 1 (0.743 s) | - | - | MATH:0 FMT:0 ORD:36 | 0 |
| fixed | 0 (1.985 s) | 0 (0.007 s) | True | MATH:0 FMT:0 ORD:0 | 0 |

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

