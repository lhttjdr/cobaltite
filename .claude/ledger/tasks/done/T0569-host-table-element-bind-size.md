---
id: T0569
title: "Host-table elements in a PL/SQL block still bound as VARCHAR2(8000): an element over 8000 characters can hit the unclear DPI-1019"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 12
progress: 100
state: merged
worktree: ../koopa-rs-t0526-plsql-binds
branch: t0526-plsql-binds
depends: T0551 T0571
claims: crates/cobaltite-description/src/sql/oracle.rs (TABLE_TEXT), Java Jdbc table binds
started: 2026-12-26 10:51
updated: 2026-12-26 16:12
commits: e91c17a99
---

## Brief

From T0551 (tasks/T0551-size-text-bind-to-value.md, Result "Open"). TABLE_TEXT (measured in T0535) binds every element as VARCHAR2(8000); size it like T0551 does for scalar text binds, or refuse at the place with a clear message where the manual is silent. Tests naming the manual page; Oracle runs with COBALTITE_ORACLE_KEEP=1 in the task slot; Java equal to run or refusing "not yet" before running; docs en/zh/ja.

## Time

- 2026-12-26 10:51 → 2026-12-26 10:59 procobol-engineer (9 min)

- 2026-12-26 11:10 → 2026-12-26 11:15 reviewer (2 min of a review of four tasks)

- 2026-12-26 11:40 → 2026-12-26 11:43 reviewer (1 min of a re-review of five tasks)

## Log

- 2026-12-25 pm: created from the T0551 report.
- 2026-12-26 10:51 procobol-engineer: start; reading T0551, T0535, execute_block, tableHex
- 2026-12-26 10:59 procobol-engineer: written: table_size/long_element (run), tableChars/tableSizes/driverElement and the second table of hexadecimal characters (Java), tests, docs in 3 languages; not compiled
- 2026-12-26 11:28 procobol-engineer: review: OVR pinned as a refusal, in T0526-review.patch
- 2026-12-26 11:39 procobol-engineer: review fixes are in T0526-review.patch; nothing compiled, needs EC2
- 2026-12-26 16:12 procobol-engineer: EC2 round done, all related tests green (Oracle AL32UTF8 and JA16SJIS too), committed e91c17a99; behaviour changes since the review in Result, to be reviewed again

## Result

Written, not compiled, uncommitted: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0569.patch` (on T0626.patch).

- run: the elements of a host table in a block are sized to the longest of them and their declared length (`table_size`, oracle.rs): 8000 characters of NLS_LANG (2000 for CHAR), else the most within 32767 bytes. A longer element, or a CHARF over 32767, is refused before the block (`long_element`); ODPI-C has no dynamic buffer for an array. DPI-1019 is no longer reached.
- USQ056 for an element looks at the bind it really had.
- Java the same numbers and message (`tableChars`, `longElement`). At JA16SJIS (hexadecimal route) the bytes after the first 16383 go and come in a second table, so the old refusal of Java above 16383 bytes is gone (blocktable-long.java.out deleted). Java alone refuses an element of exactly 32767 bytes in US7ASCII ("not yet").
- No point of the policy: a limit of the client, like T0533. Not in it: the PL/SQL interpreter keeps 8000 (T0570).

What only Oracle can tell:
| Answer | Then |
| --- | --- |
| `an_element_of_a_host_table_sized_to_it_t0569` passes | done; pin the printed line of OVR |
| run: ORA-06502, DPI-1037 or a cut value for 32766 (US7ASCII) or 32764 (JA16SJIS) at AL32UTF8 | PL/SQL has less room than the bind: refuse before the block |
| Java: ORA-06502, ORA-17xxx or a cut value where run is right | the driver counts characters: `driverElement` gives `tabled[i]` without `widest()` |
| OVR (PIC X(10) given 9000 bytes) differs in Java | `driverElement` always the bytes of run |
| `the_elements_of_a_plsql_table_of_the_jdbc_driver_t0569` prints 32767 as good (needs --nocapture) | DRIVER_ELEMENT 32767, the refusal of Java alone goes |

EC2 (needs EC2):
1. `ec2.sh t0526-plsql-binds 'cargo test --locked --no-fail-fast -p cobaltite-description --features oracle --lib t0569'`
2. `ec2.sh t0526-plsql-binds 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql'`
3. `ec2.sh t0526-plsql-binds 'export COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start; tools/oracle-test.sh t0569'`, then all of it once with T0626 and T0526 (oracle_sjis has blocktable-long)
After the review, in T0526-review.patch: OVR is pinned as a refusal of run and Java, at the default and with `unguaranteed` (sql.rs `cut_refused`; run does not cut). If Java shows fewer than 9000 bytes in the message, `driverElement` needs the bytes of run. This replaces both rows on OVR above.
### EC2 round of batch 281 (2026-12-26)

Changed since the review, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/EC2-round.patch` (tree 6208c7a4 to the commit). In `crates/cobaltite-java/src/CobolDatabase.java`:
- `driverElement` (1376): the bytes of the bind of run for tables of short elements too; 9000 bytes given to PIC X(10) are refused as in run, not SQLCODE -6502.
- `wrapped` (3957, 3998), JA16SJIS: local tables of bytes (16000 or 32766 BYTE), not of characters (8000 or 16383 CHAR): more than 8000 or 16383 characters of one byte were ORA-06502 in Java, not in run (blocktable-long; new case JA16SJIS 10000).
- A whole table as an IN OUT argument with NLS_LANG US7ASCII at AL32UTF8 and elements of exactly the bytes of the bind is USQ056 in run and Java; the test pins it.

Tests on EC2: `cargo check --locked --workspace --tests` clean; Oracle suite at AL32UTF8 and JA16SJIS 93/93, 13/13, 53/53, 8/8; without a database java 5/5 and 294/294, description 73/73, plsql 18/18, interp 263, 66, 12, manual_pages 3/3, compile 1/1. Not run: golden, NIST, workspace.

## Notes for others
- 2026-12-26 10:34 pm: dispatched from main 70a5b4c28 in t0526-plsql-binds, code first without the box (batch 281).
- 2026-12-26 11:10 pm: written; sent to review.

## Review

- 2026-12-26 11:15 reviewer (read-only, not compiled): **PASS**.
- Checked: table_size and tableChars give the same numbers for sets of 1, 2, 3 and 4 bytes; refusal before the block and before any host variable; USQ056 uses the bind which was made; slots and text of the second hexadecimal table in the same order; NULL elements; UTL_RAW.CONCAT and SUBSTR up to 32767 (GUID-D193E419, GUID-B10F57A2).
- Fix the comment on OVR (apps/cobaltite-cli/tests/oracle.rs, `an_element_of_a_host_table_sized_to_it_t0569`): run does not cut the 9000 bytes to the PIC X(10), `cut_refused` (sql.rs:5317) refuses them after the block, with the whole value in the message. So OVR can be pinned now as a refusal of run, and a Java driver which cuts at 8000 shows as another message.
- Noted for pinning after the first run: OVR and the lines with 32767 of the JDBC probe (--nocapture).
- 2026-12-26 11:16 pm: review: T0626, T0569 PASS; T0653, T0526 MUST-FIX; sent back together. Bind size 32767 or the item's: probe now, decided in T0659.
- 2026-12-26 11:39 pm: written (fixes, T0656); sent to re-review.
- 2026-12-26 11:43 reviewer, re-review (read, not compiled): **PASS**. OVR is pinned as a refusal in run and Java. T0656 moves the text of long elements into `hexTable`; by reading, the text and the slots for T0569 are unchanged.
- 2026-12-26 11:44 pm: re-review PASS; ready for the EC2 round (batch 281).
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 16:12 pm: committed e91c17a99, green on EC2; the late Java changes are reviewed again while the full test runs.
- 2026-12-26 16:15 pm: re-review of e91c17a99: nothing against this task; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
