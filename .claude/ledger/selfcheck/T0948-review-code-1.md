# T0948 code (staged on a8bfba998), review 1: RETURN
Read against design/files.md and FILES-1042 to 1153. "main" = target/debug/cobaltite of 12-30 12:41, tried; the new code is read, not run. Programs: `~/.cobaltite/scratch-moved/T0948-review/`. That the last change has not run is no point here.

## Wrong results and valid programs that stop
1. **Java, MF, `READ F INTO RETURN-CODE`: a check is lost without a word.** java/src/files.rs:937 (`read`): the pattern `[Operation::Fail(text), ref rest @ ..]` takes ANY `Fail` for the short record. For MF without a platform `check_untold_return_code` (ir/src/statements.rs) puts the `Fail` of RETURN_CODE_BEYOND there. rc.fre (`S9(12)`, 5000000000): run stops, Java on main refuses to translate; now Java writes `Cobol.shortRead(length, 12, <that text>)`, the record is whole, and RETURN-CODE loses digits (with NOP64 Java gives 705032704, status 0). Take only the Fail of the short record; the other as `return_code_beyond` does for MOVE, or refuse. Cause: claim, reader.
2. **IBM, into a national-edited item: Java differs from run.** The sender has its item now, so run converts `X(3)` into `NBNN` (MOVE on main: X"0031002000320033"). Java `set_record` (java/src/files.rs:1192): `to_national` leaves out `Kind::NationalEdited`, so X goes to `moved_text` as bytes, X"3132332020202020", and N(3) as narrow characters, the same bytes. `moved` refuses this MOVE in Java. Before: X wrong in both, N wrong in Java only (ne.fre, ne2.fre). Cause: reader.
3. **MF with HOSTFD and DBCS: a valid program stops.** `characters(item.kind)` (ir/src/files.rs:1893) gives a `Kind::Dbcs` sender with a cut; `check_micro_focus_dbcs_move` asks `has_fixed_length` and refuses "has no fixed length". dbxi.fre (`G(2)` into `X(4)`, DBCS(3), Shift_JIS) runs on main with HOSTFD and without. Cause: valid.
4. **`takes_bytes` (ir/src/files.rs:1881) goes round the rules of MOVE for a group receiver, also when the record is whole.** With HOSTFD: (a) SIGNDISCARD, `S9(4)` into a group: `001r`, MOVE and NOHOSTFD `0012` (sgn.fre; Java too); (b) BINARY-LONG into a group runs, MOVE and NOHOSTFD refuse it (HRLHLHPDFA02; bch.fre). (a) and (b) are so on main, but the design says INTO is the MOVE. Only a short record may need the bytes. Cause: reader (the rules inside `move_to`).

## Not told
5. docs/using/read-into.md, table "Who is affected" (en, zh, ja), and the row in other-results.md. Each was run on main:
   - MF with HOSTFD, a short record of a number: 00005600, status 0 (hs.fre); now UFI041. The row names `IBM` only.
   - `RECORD CONTAINS` longer, decimals into X, MF without HOSTFD and ISO:1985: `0123` (rcxi.fre); now refused. The row "into any item ... Only the record" is false for it, and the row on decimals names only IBM and MF with HOSTFD.
   - IBM, `PIC X` into a national item: X"313233..." (xn.fre); now national characters (row 1151).
   - IBM and HOSTFD, alphanumeric-edited into a number: `X0XX` gave 001023 (x0.fre); now refused.
   - HOSTFD, BINARY-LONG into X: ran (bcx.fre); now refused. USAGE INDEX into a group, IBM and MF: ran (idx.fre); now refused by the table. Numeric-edited into PIC A: ran (nea.fre); now refused.
   - The section GnuCOBOL still names only "one numeric item"; a group changes too.
6. **RM, FUJITSU, HITACHI: `check` reports new problems.** `into` of semantics/src/types.rs:952 leaves out GnuCOBOL only. alpi.fre (`A(4)` into a number) gives nothing there on main; the MOVE is a `problem` in all three. No page, row, test or guide line. Give each its page and a test, or limit the rule to IBM, MF and ISO:1985.

## Design against code, rows
7. design/files.md:67 says Java asks the sender BEFORE `into_checks` of the receiver; `set_record` (java/src/files.rs:1145, 1158) writes `into_checks` first, then `shortRead` and `defined_places`. With a short record and an undefined subscript of the receiver Java names the subscript first. Settle the order by run; one row for IBM, one for HOSTFD.
8. Kinds the design names, or the code has an arm for, without a row: DBCS, pointer, index, bits, BINARY-CHAR to -DOUBLE, national-edited receiver, RETURN-CODE. Also SIGNDISCARD, and a subscripted and a reference-modified receiver.
9. FILES-1048 `defect` (Java `no`) names no task. 1105 and 1142: T1231; 1113: T1230; JUSTIFIED: T1226.

## Self-check
Line 3 ("one place decides what is sent") is not true: `move_to` decides again by kind and directive (points 3, 4). Samples: the 12 changed programs are in before-last-change-suites.log and in the message; the controls name their rows.

## Looked at, no finding
VARYING by the node, NOIOCONV, lines; several and no descriptions; ODO; comparison only after a successful READ (AT END, INVALID KEY, 47); RECORD CONTAINS longer in each dialect; EXTERNAL and GLOBAL; URR061 for the area (rows 1095, 1138, 1153: tomorrow's run decides); no `#[test]` taken; no comparison with vendor compilers. zh and ja say the same as en, with the same gaps.

Common cause of 1 to 4: the table was crossed by kind and length, not by what `move_to` does with DIRECTIVES and SPECIAL RECEIVERS. Go through every branch of `move_to` and `check_micro_focus_dbcs_move` with a sender that has a cut.
