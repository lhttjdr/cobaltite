# T1256 and T1253 review points: USAGE with a number of bytes; PIC X(n) COMP-5 of GnuCOBOL

Rule: the number behind the word gives only the bytes (HRLHLHPDF40Q); with the bytes it has anyway, an item is the same as without it. From studies/T1256.md and selfcheck/T1256-matrix.tsv, by the author of the study, before design and code; the checker completes them.

- P1 Each line of the matrix which is not "right today" has a row; those which are right today have at least one control row for each statement.
- P2 Forms: BINARY, COMP, COMPUTATIONAL, COMP-4, COMPUTATIONAL-4, COMP-5, COMPUTATIONAL-5, each with n; with and without USAGE, IS and the blank before `(`; at the item, from its group, from a group of the group, by TYPEDEF, level 66.
- P3 A text, alphabetic, alphanumeric-edited and numeric-edited item in a group with each word and size is DISPLAY and runs; a number beside it keeps the n bytes; `X(4) COMP (4)` at the item itself is refused, as `X(4) COMP` is, and as a "problem".
- P4 Two descriptions, prototype, header, EXTERNAL and call prototype: another spelling is the same usage; another number of bytes is not (BY REFERENCE), and by PROTOTYPE"RELAXED" it is converted BY VALUE and after RETURNING. `COMP` against `COMP (4)` of four bytes: decided, with its page.
- P5 What the root would break: COMP5=YES of Pro*COBOL with `COMP (4)` stays refused with its own words; UDT046 (fewer bytes than the 9s need) stays in run, compiled and Java; UDT051 (SYNC with IBMCOMP) stays; implicit items `BINARY(4)` and COMP-1 `COMP-4(2)` of RM/COBOL run as before.
- P6 IBMCOMP: `COMP (3)` has 4 bytes, and its description is compared by these.
- P7 No message shows a word of Rust (`Other("COMP (4)")`); a message shows the usage as the program has it, or the equivalent word, always the same.
- P8 check and lint: DAT001, DAT003 to DAT006, PRT001, CAL002, HRLHLHPDFA02 and the numbers for routines come for `COMP (n)` and `COMP-5 (n)` as without n. Is each right where n is greater or smaller than the 9s need? The guide says that check can now end with 1.
- P9 COBSQL and SQLADR: refused with COMP (n), BINARY (n), COMP-4 (n), also in a group and in a copybook; COMP-5 (n) runs. `docs/using/other-results.md` in en, zh and ja names who is stopped and what to write; the remedy was tried.
- P10 COMP"DISPLAY", "PACKED", "UNPACKED", MS, DIALECT"RM" (which sets UNPACKED) with `COMP (n)`, and with BINARY (n), COMP-4 (n), which they do not touch. The web search is recorded before a point is registered.
- P11 Graph: `usage` is no longer "other" for BINARY (n), COMP (n), COMP-5 (n); is the number of bytes to be seen; are the ids of methods stable, and does docs/ai/graph-export say it?
- P12 `COMP (S)` with S a constant of level 78, and 0, 17, a negative number.
- P13 GEN-SQLCA: SQLCODE with 4 bytes is taken, with `COMP-5 (8)` or `(2)` it is not.
- P14 The pair test: the programs of the templates with and without n give the same in run, compiled, Java, check and lint; it fails when a new place asks for the usage without the size. No list of exceptions without a reason.
- P15 Another variant of `Usage` or another field: each `match` and `==` on `Usage` was read (search in the self-check), Java's `data.rs` too; no `_` arm hides a sized item.
- P16 The slice with level 66: the usage of the item renamed is asked in one place; `RENAMES A THRU B` stays a group. BINARY-LONG and COMP-6 in the findings of P8 and in the graph.
- P17 RM group rule: `BINARY (4)` of a group for items without a USAGE; an item or group with its own USAGE and no n has the configured bytes, in RM and in MF with DIALECT"RM"; without DIALECT"RM" the rule of 40Q stays.
- P18 T1253: `PIC X(n) COMP-5`, n = 1, 2, 3, 4, 5, 8, 9, in GC, GC+MF, GC+IBM, GC+ACU: bytes, order and digits shown by cobc 3.2.0; MOVE from and to numbers, text, figurative constants, arithmetic, SIZE ERROR, CORRESPONDING, comparison, class, INITIALIZE with REPLACING NUMERIC and ALPHANUMERIC, TIMES, subscript, DEPENDING ON, VALUE with a number and with text, ACCEPT, INSPECT, STRING, `N (1:1)`, CALL both ways, functions.
- P19 T1253: each value is from cobc, not from ours; what cobc does and ours does not is refused before the run and told. Java compiles and gives the same, also CORRESPONDING. The programs whose result changes are in `docs/using/other-results.md`.
- P20 T1253: `is_number`, `lower.rs`, `data.rs` and `types.rs` give one answer; Micro Focus keeps its digits (2, 4, 7, 9 ...), and COMP-X of GnuCOBOL stays refused with words that name the usage.
