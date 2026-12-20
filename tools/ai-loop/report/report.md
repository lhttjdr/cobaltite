# AI loop rehearsal: Harbor Books

Run of 2026-12-20 14:28:38 with `/home/ubuntu/standard-85/w/ai-loop/target/debug/cobaltite` on `ip-172-31-37-18`.

Project: 24 programs, 9 copybooks, 3 test suites, 5 SQL programs.

## Times (seconds)

| Phase | check | lint | format | run + coverage | test (3 suites) | analyze | analyze --base | phase |
|---|---|---|---|---|---|---|---|---|
| initial | 1.926 | 2.029 | 1.508 | 0.772 | 1.782 | 0.665 | - | 10.643 |
| change-program | 1.905 | 1.984 | 0.737 | 0.772 | 1.779 | 0.657 | 0.604 | 8.64 |
| change-copybook | 1.874 | 1.941 | 0.744 | 0.774 | 1.776 | 0.671 | 0.627 | 10.673 |
| delete-program | 1.851 | 1.946 | 0.725 | 0.762 | 1.749 | 0.65 | 0.607 | 11.373 |
| add-program | 1.949 | 1.708 | 1.473 | 0.774 | 1.779 | 0.644 | 0.612 | 12.436 |
| mistake-in-copybook | 1.693 | 1.686 | 0.731 | 0.762 | 1.773 | 0.633 | 0.613 | 10.247 |
| fixed | 1.681 | 1.667 | 0.732 | 0.771 | 1.75 | 0.646 | 0.605 | 10.347 |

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

