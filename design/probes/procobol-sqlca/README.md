# What the clients of Oracle do with errors in a row and with warnings

Measured with Oracle Database Free 23.26.4: `m1.py`, `m2.py` and `m3.py` call OCI, the client which SQLLIB uses, through `ocilib.py` and
`m1lib.py`; `J1.java` and `J2.java` use the JDBC driver ojdbc11 23.26.4. The output is in `oci-jdbc-1.txt` (m1, J1), `oci-jdbc-2.txt`
(m2, J2) and `oci-3.txt` (m3); `m4.py` has the conversions, with its output in `oci-4.txt`; `m5.py` and `m6.py` have the rows fetched ahead, with their output in `oci-5.txt`; `m7.py` has the statements which are no query, with its output in `oci-7.txt`; `m8.py` has the rows which the client still has of a cursor FOR UPDATE after COMMIT, ROLLBACK, a data definition statement, a COMMIT in a block or a procedure and ROLLBACK TO, and `J8.java` asks the JDBC driver the same; `m9.py` has the numbers of 39 and 40 digits, as 1/3, in each external type; `m10.py` has values beside `m4.py` and `m11.py` the decimals of a DECIMAL and DISPLAY by each way back; the output of m8 to m11 is in `oci-8.txt` to `oci-11.txt`; `m12.py` and `J12.java` have scrollable cursors FOR UPDATE, with their output in `oci-12.txt` and `jdbc-12.txt`. `J3.java` asks the JDBC driver the same as `m5.py`: it fetches by its own size, so the Java runtime has a buffer of its own. They need a user of their own in the database, whose name and password `m1lib.py` and the Java files have.

| Question | Result | Rows of `design/cases/procobol-host-variables.tsv` |
| --- | --- | --- |
| An error of the database in row 2 of an array fetch | row 1 is in the buffer, 1 row fetched, ORA-01476; the next fetch is ORA-01002 | PHV-082, PHV-126, PHV-127, PHV-173 |
| A number too large for an INTEGER or UNSIGNED | ORA-01455; the low-order bytes of the number where 8 bytes hold it, else unchanged; the indicator unchanged | PHV-011, PHV-175, PHV-179 |
| A number too large for a DECIMAL or DISPLAY | ORA-01457; the item and the indicator unchanged | PHV-010, PHV-013 |
| The next fetch after such a number | another row for each number of rows fetched ahead and of elements | PHV-174 |
| NULLs which a group function leaves out, ORA-24347 | with the row of a query; hidden when the fetch ends with ORA-01403; none for INSERT, UPDATE, DELETE, CREATE TABLE ... AS SELECT and blocks in OCI (`oci-7.txt`), one in JDBC | PHV-097, PHV-171, PHV-172, PHV-176, PHV-188 |
| CREATE or ALTER which does not compile, ORA-24344 | a success with the warning, also from a block; JDBC throws it from a block | PHV-107, PHV-168, PHV-170, PHV-184 |
| UPDATE and DELETE without WHERE, ORA-24348 | none | PHV-098 |
| More defines than columns | ORA-01007 at the execution; fewer are no error | PHV-095, PHV-096 |
| The error of the first row | with no rows fetched ahead at the first fetch, then ORA-01002; with 1 or more at the execution | PHV-152, PHV-180 |
| The error of a later row, with n rows fetched ahead (OCI_ATTR_PREFETCH_ROWS) | the execution fetches the rows 1 to n, a fetch which finds none left n + 1 rows; the call which fetches the batch has the error, and the good rows of the batch are lost; then ORA-01002 | PHV-191, PHV-192 |
| The same with a LONG or LOB column | nothing is fetched ahead | PHV-194 |
| The warning ORA-24347 of a later group, with n rows fetched ahead | at the first fetch from its batch | PHV-193 |
| Numbers of IEEE floating point sent and fetched | a double has 15 digits in a NUMBER, .1; a float its binary value, .100000001490116; .1 is fetched as the nearest double | PHV-005, PHV-119, PHV-144, PHV-156, PHV-165 |
| More decimals than a DECIMAL or a DISPLAY of type 91 has, with its precision and scale | cut, not rounded: 1.999 gives 1.99, 999.999 gives 999.99 | PHV-008, PHV-009 |
| The same into the DISPLAY of type 152, 153, 154 and 172 (`m13.py`, `m13c.py`, `oci-13.txt`) | rounded, a half away from zero; below one unit of the last place 0, from 0.9995 units 1, and digits are written behind the item | PHV-009, PHV-239 |
| A number too large for them | ORA-24353; the item unchanged, or `:` for its digits where only the rounded number is too large | PHV-013, PHV-240 |
| A number below 0 into the DISPLAY without a sign, type 153 | ORA-24355, the item has the digits | PHV-241 |
| -1/3 into each DISPLAY, by a query, CALL and a block | the zero is negative, from a block +0 | PHV-231 |
| Blanks at the end of LONG, CHARF, STRING and VARCHAR2 sent (`m14.py`, `oci-14.txt`) | VARCHAR2 loses them, the others keep them | PHV-041, PHV-243 |
| Numbers at the ends of a FLOAT of 4 bytes | ORA-01426 from 3.4028235E38 on and below 1.17549435E-38, the item unchanged | PHV-242 |
| A text into an INTEGER | 1234, or ORA-03400 | PHV-015 |
| Texts into INTEGER, DECIMAL, DISPLAY of type 91 and FLOAT (`m10.py`, `oci-10.txt`) | blanks around, a sign, a point and `1E3` are numbers; `10F`, a blank, `1,5` and `0x10` are ORA-03400, the item unchanged | PHV-015, PHV-142, PHV-250 |
| DATE, TIMESTAMP, INTERVAL, RAW, ROWID and CLOB into them (`m10.py`, `oci-10.txt`) | ORA-00932 with the name of the type, the item unchanged | PHV-143, PHV-251, PHV-252 |
| Other forms, characters which are not ASCII, NCHAR and other types, NULL, no row, two columns and an array (`m17.py`, `oci-17.txt`) | '5.', '1E-3' and a tab around are numbers; '.', '- 5', X'00' and a full-width digit are ORA-03400; ORA-00932 comes for a NULL and without a row too, and the columns before it are not put; an array stops at its row | PHV-250 to PHV-263 |
| The forms, binary numbers and types left open there (`m18.py`, `oci-18.txt`) | '5-', '1E', '1.2.3', X'0D' and bytes which are no character of AL32UTF8 are ORA-03400, a line feed around is as a blank; beyond a NUMBER 1E127 gives 1E126 and -1E126 gives 0 in a FLOAT; BFILE and JSON are ORA-00932 | PHV-253, PHV-256, PHV-258, PHV-263 |
| A cursor and a cursor variable as Pro\*COBOL has them, whose columns are defined by the FETCH (`m18.py`, `oci-18.txt`) | OPEN is no error; each FETCH into a number is ORA-00932, also for a NULL and without a row, and a FETCH into a text then gets the row; after ORA-03400 the next row depends on the rows fetched ahead | PHV-261, PHV-264, PHV-265 |
| Numbers into text | .5 and -.5; 123456789 in 6 characters is 123456 with the indicator 9, where 4-8 has 1.2E08 | PHV-016, PHV-017 |
| CHAR(10) with two letters into 5 characters | cut, the indicator 10 | PHV-029 |
| NULL, and no row | the host variable stays as it was; the indicator is -1, and unchanged without a row | PHV-049, PHV-054, PHV-055 |
| Indicators -1 and -2 sent, and a NULL compared | both store NULL; `V = :v` finds no row and is no error | PHV-044, PHV-051 |
| The rows fetched ahead of a cursor FOR UPDATE after COMMIT, ROLLBACK, a data definition statement and ROLLBACK TO (`oci-8.txt`) | without rows ahead ORA-01002, as 3-16 says; with n rows ahead the client still gives those which it has, then ORA-01002 | PHV-214 |
| 1/3 and 12/7 into INTEGER, DECIMAL and DISPLAY of type 91, and the zero of -1/3 (`oci-9.txt`) | cut; the zero is +0 in a DECIMAL and -0 in a DISPLAY | PHV-217, PHV-219, PHV-221, PHV-231 |
| The same into FLOAT | not the nearest double: 1/3 ends in 54, the nearest in 55; 12/7 is 20 units off; the floats of 1/3 and 12/7 are the nearest | PHV-223 |
| Numbers of 1 to 40 digits into FLOAT of 8 and 4 bytes, by a fetch, a block and CALL (`m16.py`, `oci-16.txt`) | often not the nearest double, also 1.9, .35, .57, .7 and 1.13; each is that of `as_oracle` (crates/cobaltite-runtime/src/floating.rs), whose test compares all lines | PHV-157, PHV-223, PHV-246 |
| The same into characters, NUMBER and VARNUM | all digits; cut where the buffer is shorter, the indicator is the length | PHV-223 |
| Decimals beyond the scale of a DECIMAL and a DISPLAY of type 91 (`oci-11.txt`) | a block rounds; a fetch, RETURNING, CALL and CALL ... INTO cut; an INTEGER is always cut | PHV-222, PHV-232 |

`m13.py` needs in its schema a table `T13 (K NUMBER)` with a row of 1 and a function `T13_F (X NUMBER) RETURN NUMBER`, which returns `X`; it runs each type in a process of its own, as the client writes behind the buffer.
