---
id: T0865
title: Micro Focus - LEVEL78-PREC (new in 11.0), precedence of operators in level 78 values
short: LEVEL78-PREC
state: review
worktree: ../koopa-rs-t0854-copydir-level78
branch: t0854-copydir-level78
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.7
actual_min: 77
progress: 100
depends: [T0853]
commits: [7fb148669, 6c8323a8c, 78e76fee5, 0e7e128d8]
---

## Brief

Page chq1747658133654 (11.0 and 12.0, in reference/): with LEVEL78-PREC the VALUE of a level 78 item follows normal precedence; the default NOLEVEL78-PREC evaluates strictly left to right. MF.toml has no entry, so a program that sets it is refused.

First check that the default is carried out as the page says at every level (an expression with + and *): if not, that is a wrong result and comes first. Then the directive from 11.0 on, reported before; run, compiled, Java. Together with T0854 (COPYDIR), as both change MF.toml and the options.

## Cases

Pages: chq = chq1747658133654 (LEVEL78-PREC, 11.0 and 12.0), val = x8Z6XLzodKj7q_Fs5M9XZQ of 11.0 / HRLHLHPDF40R (VALUE), arith = HRLHLPDF603U007 / 3vJulV6IiNNG6rwOOvyK~w of 11.0 (order in arithmetic expressions). L = left to right, P = LEVEL78-PREC.

| # | Input | Expected | Page |
| --- | --- | --- | --- |
| 1 | default, `1 + 2 * 3`, `10 - 2 * 3 + 1`, at 2.1, 10.0, 11.0, 12.0, no version | 9; 25: L at every level, as today | chq, val |
| 2 | P: the same | 7; 5 | chq, arith |
| 3 | P: `10 - (2 + 1 * 3)`, `(1 + 2) * 3` | 5; 9: parentheses first, inside them P too | chq, arith |
| 4 | P: `20 / 2 * 5`, `10 - 3 - 2`, `7 / 2 * 2` | 50; 5; 6: one rank left to right, integers | arith; chq "changes the precedence" only |
| 5 | `2 + 3 ** 2`, `2 ** 3 ** 2` from 11.0 on | L 25, 64; P 11, 64 | val (operator list), arith |
| 6 | `6 B-AND 3 + 1`, `1 B-OR 6 B-AND 3`, `B-XOR` | L 3, 3; P 4, 3; `4 B-OR 6 B-XOR 2` L 4, P 4 | val, arith ranks 5 to 7 |
| 7 | AND, OR, EXCLUSIVE OR, NOT alone with P: `6 AND 3 AND 2` | as L | val |
| 8 | P: AND, OR, EXCLUSIVE OR or NOT beside another operator | refused where the constant is used (DISPLAY, PICTURE, OCCURS, VALUE), new point UDT059, no value; in parentheses taken | no page ranks them: searched |
| 9 | L: the same mixes | L, as today | val |
| 10 | an intermediate result below zero that only one order has: `2 - 5 * 1 + 9`, `3 * 2 - 7 + 9` | refused in both where it occurs | val |
| 11 | signed literal `10 -2 * 3`, `10 + -2 * 3` | P 4; P refused (-6) | val, arith |
| 12 | a level 78 which uses another; LENGTH OF, SIZE OF, START OF, NEXT, DATE-COMPILED in P | value of the other first; LENGTH OF A + 2 * 3 by P | val |
| 13 | used in PICTURE, OCCURS, VALUE, a reference modification, a statement | same value everywhere | val |
| 14 | `$IF` with a level 78 | does not apply: `$IF` reads constants of the directive CONSTANT and `>>DEFINE`, before the program is parsed | - |
| 15 | `$SET LEVEL78-PREC` before the program; between two level 78 entries; NO form later; in a copybook | from that line on, each entry by its own setting | chq "$SET: Any", HHBUCHCOMP08 |
| 16 | two programs in one source; a nested program | the setting stays for the next program; the nested one by its own lines | as SPZERO |
| 17 | command line, `cobol.dir`, project `directives`, without hyphens (LEVEL78PREC) | same | HRCDRHCDIR0X; cr3SCeRhPDPy3KgIJ8~e8Q |
| 18 | `LEVEL78-PREC"1"`, `()`, `""` | refused, no such form | chq "Parameters: None" |
| 19 | 10.0, 2.1, level 23: both forms | reported as no directive of that release | chq absent there |
| 20 | GnuCOBOL, ACU, RM, IBM | unchanged | - |
| 21 | run, compiled, Java | same output, same refusal | - |
| 22 | options dump | new rows; old ones unchanged but for the list of settings | - |
| 23 | 128 bits of 11.0, 64 before, 32 with RM | does not apply: more than 63 bits is refused today as before | val |

## Time

- 2026-12-29 00:41 → 2026-12-29 02:20 runtime-engineer (one session for T0865 and T0854, 99 min together, 49 counted here)
- 2026-12-29 02:37 → 2026-12-29 02:43 and 03:10 → 2026-12-29 04:01 runtime-engineer (return, one session for T0854, T0865 and T0875; 28 counted here)

## Log

- 2026-12-29 02:20 runtime-engineer: committed 7fb148669; main merged (8c95da32f); precheck.sh f00c13e53: every step ok at 6c8323a8c without the tests; the tests of the changed crates at 8c95da32f (one line of the inventory less): 713 passed, 0 failed, 7 ignored. Golden full 3 of 3, parser and semantics all passed, before the merge of main.
- 2026-12-29 02:43 runtime-engineer: return, point 1 written, not built, not committed: an operator after the operand of NOT is UDT059 too (`is_untold`), L78-017, guide and docs in three languages.
- 2026-12-29 04:01 runtime-engineer: return, point 1 in 78e76fee5 (LVP-017); the ids of the table are LVP-001 and on, as a prefix has no digits.

## Result

- The default is what the page says at every level: strictly from left to right. No wrong result there.
- `LEVEL78-PREC` / `NOLEVEL78-PREC` from 11.0 on, reported before: rule data in MF.toml, order in `constant_expressions.rs`. Run, compiled and Java have the same values.
- Point `UDT059`: AND, OR, EXCLUSIVE OR, NOT beside another operator with the directive. Refused at every level of the policy.
- `**`, B-AND, B-OR, B-XOR in a level 78 from 11.0 on (rule `types.constant-powers-and-bits`). `(6 AND 3) + 1` was not understood by the grammar: corrected.
- Cases: `design/cases/mf-level-78.tsv` (16). Search record: `docs/evidence/micro-focus.md#mf-level78-prec`.

## Notes for others

- B-NOT between two operands, as the picture of 11.0 draws it, is refused: not yet. More than 63 bits in a constant is refused (11.0 says 128).
- NEXT in a level 78 which stands after another level 78 stays refused, as before.
- The Java test `close_puts_changes_beside_a_file_into_it_…` fails now and then on a loaded machine (`there.cobaltite-writes` left by Rust): see the Result of T0854.

## Review 1 (RETURN)

Point 1 (and 7) of "Review 1" in the T0854 file.
