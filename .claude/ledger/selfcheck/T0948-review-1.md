# T0948 design (633505258), review 1: RETURN; decisions of the PM in bold
1. Alphabetic is forgotten (Table 51; HRLHLHPDFA02 3a, 3b): ALF (`A(4)` into `9(6)V99`), NAF (`9(4)` into `A(8)`) run with INTO today, the written MOVE is refused only by semantics/src/types.rs:955, 970. **One table for MOVE and INTO, asked by check, run, compiled and Java; rows for IBM, MF, ISO.** Correct the two false sentences and the known limit.
2. A short VALUE record into a receiver that is no number (SHG group, SHX X, SHE edited): `56      ` today: **into a group and X it goes on as a move of the bytes read (as rows 1062, 1063); edited: refused, as its number is not known.** Rows, who is affected.
3. RETURN INTO with a short record (SRT: 73961600, status 0): **refuse it if length_read can be had for sort files in this slice, else a `defect` row, a known limit and a task.**
4. UFI041 for the sender in Java: name the function and its place after the READ; rows 1086, 1087 as real Java runs.
5. Texts that become partly true: docs/unspecified-behaviour.md:1159, docs/dialects/compatibility/national-dbcs.md:647, design/unknown-contents.md:93, UKC-049.
6. Pages: p. 192 is RECORD VARYING, so the cut of rows 1062, 1063 is `ours`; row 1058: p. 203; row 1079 `ours`, and "as a MOVE of the record does, for every dialect"; rows for ISO.
7. Rows without a value: 1052, 1061, 1083, 1088, 1096, 1068.
8. The words of the three refusals in full. The guide names the programs that are refused now (decimals or COMP-1 into X run today).
Points P11 to P14 in T0948-points.md; also native/src/lib.rs:2256, ir/src/nested.rs:183, java/src/files.rs:517 in the self-check.
