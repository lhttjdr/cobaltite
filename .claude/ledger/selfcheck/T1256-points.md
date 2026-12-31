# T1256 review points: USAGE with a number of bytes

Rule: the number behind the word gives only the bytes (HRLHLHPDF40Q); with the bytes it has anyway, an item is the same as without it. From studies/T1256.md and selfcheck/T1256-matrix.tsv, by the author of the study, before design and code; P17 to P21 by the checker.

P1 Each line of the matrix which is not "right today" has a row; those which are right today have at least one control row for each statement.
P2 Forms: BINARY, COMP, COMPUTATIONAL, COMP-4, COMPUTATIONAL-4, COMP-5, COMPUTATIONAL-5, each with n; with and without USAGE, IS and the blank before `(`; at the item, from its group, from a group of the group, by TYPEDEF, level 66.
P3 A text, alphabetic, alphanumeric-edited and numeric-edited item in a group with each word and size is DISPLAY and runs; a number beside it keeps the n bytes; `X(4) COMP (4)` at the item itself is refused, as `X(4) COMP` is, and as a "problem".
P4 Two descriptions, prototype, header, EXTERNAL and call prototype: another spelling is the same usage; another number of bytes is not (BY REFERENCE), and by PROTOTYPE"RELAXED" it is converted BY VALUE and after RETURNING. `COMP` against `COMP (4)` of four bytes: decided, with its page.
P5 What the root would break: COMP5=YES of Pro*COBOL with `COMP (4)` stays refused with its own words; UDT046 (fewer bytes than the 9s need) stays in run, compiled and Java; UDT051 (SYNC with IBMCOMP) stays; implicit items `BINARY(4)` and COMP-1 `COMP-4(2)` of RM/COBOL run as before.
P6 IBMCOMP: `COMP (3)` has 4 bytes, and its description is compared by these.
P7 No message shows a word of Rust (`Other("COMP (4)")`); a message shows the usage as the program has it, or the equivalent word, always the same.
P8 check and lint: DAT001, DAT003 to DAT006, PRT001, CAL002, HRLHLHPDFA02 and the numbers for routines come for `COMP (n)` and `COMP-5 (n)` as without n. Is each right where n is greater or smaller than the 9s need? The guide says that check can now end with 1.
P9 COBSQL and SQLADR: refused with COMP (n), BINARY (n), COMP-4 (n), also in a group and in a copybook; COMP-5 (n) runs. `docs/using/other-results.md` in en, zh and ja names who is stopped and what to write; the remedy was tried.
P10 COMP"DISPLAY", "PACKED", "UNPACKED", MS, DIALECT"RM" (which sets UNPACKED) with `COMP (n)`, and with BINARY (n), COMP-4 (n), which they do not touch. The web search is recorded before a point is registered.
P11 Graph: `usage` is no longer "other" for BINARY (n), COMP (n), COMP-5 (n); is the number of bytes to be seen; are the ids of methods stable, and does docs/ai/graph-export say it?
P12 `COMP (S)` with S a constant of level 78, and 0, 17, a negative number.
P13 GEN-SQLCA: SQLCODE with 4 bytes is taken, with `COMP-5 (8)` or `(2)` it is not.
P14 The pair test: the programs of the templates with and without n give the same in run, compiled, Java, check and lint; it fails when a new place asks for the usage without the size. No list of exceptions without a reason.
P15 Another variant of `Usage` or another field: each `match` and `==` on `Usage` was read (search in the self-check), Java's `data.rs` too; no `_` arm hides a sized item.
P16 The slice with level 66: the usage of the item renamed is asked in one place; `RENAMES A THRU B` stays a group. BINARY-LONG and COMP-6 in the findings of P8 and in the graph.
P17 (the RM group rule: T1261, its own points.) Does the change of T1261 at `build.rs:2338` still hold when the bytes are a field of their own: is the group asked for its bytes and the item for its word?
P18 The number of bytes is a field beside `usage`: every place which copies or compares `usage` alone was read (TYPEDEF `build.rs:1955`, SAME AS, `record_of_type`, `Formal` and `Binary` of prototypes, `pro_cobol.rs:660`), and the graph, which writes the Debug text of `Usage` (`data.rs:202`), has no Rust word in it.
P19 Two methods whose parameters differ only in the bytes (`S9(9) COMP (4)`, `S9(9) COMP (8)`) keep two ids in the graph; FORMAT rises, as ids and `usage` change for the same source.
P20 COMP-5 (n) with X(n), and X(n) in a group with COMP-5 (n): as today, named by a row with its words, not by accident another message.
P21 The two lowerings of a binary number (`kind_of`, `kind_of_parameter`) and Java's `number_of_item` give the same number for `COMP (n)` with TRUNC, NOTRUNC and TRUNC"ACU"; NOTRUNC in Java stays refused with its words.
P22 (design review 1) COBSQL and SQLADR with COMP (n), COMP-4 (n), BINARY (n): refused by default by a registered point, and `unguaranteed` goes on as today (PM). Rows for both levels, in run, compiled, Java and check; USQ053 has no value today, and plain COMP stays as it is.
P23 (design review 1) Readers of Usage outside of the table: forbidden.rs:375 (VALUE of a redefinition), types.rs:1646 (`can_hold`), objects.rs:774, layout.rs:878: each named with its answer.
P24 (design review 1) The pair test has the item in a record of a file, as RECORD KEY and sort key, on a screen, in JSON and XML GENERATE too.
P25 (design review 1) docs/ai/graph-export (en, zh, ja) tells the form BINARY(4) in the id of a method.
P26 (design review 2) UBY-056 cannot be met: VALUE at a redefinition is refused for every pair, COMP and COMP too (`unfit_value`, DAT-814, DAT-820); `is_alike` only chooses the advice of the message ("and give it to A" or a statement), and is not asked at all where A has a VALUE. "Would let the second through" is not so. The row: VALUE at B alone, B COMP (4) over A COMP: "and give it to A"; COMP (8) over COMP (4), no such advice.
P27 (design review 2) A field with a number in a SQLCA, ORACA or SQLDA: COMP is allowed there today, as its value is the same either way, and only the bytes of the area are refused (`area`, `holds_binary` in cobsql.rs). COMP (4) has to be treated alike; USQ144 there stops a program whose result is certain. No row has it.
P28 (design review 3, binding for the code) areas.log: the program for `comp-4 (4)` in the SQLCA did not parse ("not understood: (2)", a fault of the script), so that member was not tried by the author. Tried in the review (sq-/sr- programs in ~/.cobaltite/scratch-moved/T1256-review): by value it runs, the bytes run without a word today, as COMP (4). UBY-086 and 087 have it as a program each. UBY-056 rests on reading alone: its test runs each pair of the row.
