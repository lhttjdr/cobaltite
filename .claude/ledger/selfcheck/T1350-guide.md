# T1350: what the guide has to say (en; zh and ja the same, in the commit of the code)

| Place | Now | Then |
| --- | --- | --- |
| `docs/using/calls.md` | - | the new part below, with its line in the list of messages at the top |
| `docs/using/other-results.md`, the table | - | the lines of "Who is affected", linked to the new part |
| `docs/using/control-flow.md:194` (zh, ja 196) | a repeated call of a program with LOCAL-STORAGE takes as much as all data of that program, WORKING-STORAGE included | "takes as much as its LOCAL-STORAGE, its indexes and what its statements keep" |
| `docs/using/control-flow.md:196` (zh, ja 198), compiled | 1 GiB of LOCAL-STORAGE for the open calls of one program | the same with "and indexes" |
| `docs/using/functions.md:375` | "every item but those of LOCAL-STORAGE, every index and every register" | "every item but those of LOCAL-STORAGE, every index but those of tables in LOCAL-STORAGE and LINKAGE, and every register" |
| `docs/ai/graph-export/README.md`, index-names | - | one sentence: what a SET gives such an index does not reach the next CALL |

## New part of calls.md, `### The index of a table in LOCAL-STORAGE or LINKAGE`

**In a program which can call itself, each CALL has its own index for a table in the `LOCAL-STORAGE SECTION` or `LINKAGE SECTION`, and the index has no value until the CALL gives it one.** For Micro Focus such a program is one with a `LOCAL-STORAGE SECTION`, also if it never calls itself (HRLHLHPDF40F; without a value: HRLHLHCPRO01U052, and `DEFAULTBYTE` does not reach it: HRLHLHPDF306); for IBM one with `RECURSIVE`, and a method (Enterprise COBOL 6.4 Language Reference, pp. 74 and 203). A table in `LOCAL-STORAGE` counts in every program. `SET … TO`, `PERFORM VARYING` (its FROM) and `SEARCH ALL` give a value; `SET … UP BY` does not. Run, compiled programs and Java tell the same words and have the same status.

**What happens where the CALL has not given the index a value:**

| Use | What you see |
| --- | --- |
| a subscript outside of the table (alone, or with `+` or `-` a number), and `SEARCH` (format 1, serial) which begins at the index | the run stops with the message below: for a subscript a run-time error (status 255 for Micro Focus on UNIX, 32 on Windows, 3 for the other dialects), or with `NOBOUND` a limit of ours with status 3; for `SEARCH` a stop of ours with status 3. `SEARCH ALL` gives the index a value and is none of these |
| a subscript which lies inside the table, as 8224 (two spaces) with `OLDINDEX` in a table of 9000 | told with the words for T, and the element of that number is used, as today |
| any other use, as `SET N TO X`, `IF X > 5`, `PERFORM UNTIL X > 5`, `SET X UP BY 1`, `PERFORM VARYING N FROM X`, a subscript with more than that in it | a warning `run.data.undefined-bytes` with the index and the remedy (`the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start`), one line for the uses with the same words, with ` (reached N times)`; the run goes on with a number which no program can count on |

The line is `warning: <text> (reached N times)`, after what the program wrote: in `run`, in compiled programs and in Java at the end. `run --json` gives it with the position of the first use. A subscript (inside or outside) and `SEARCH` say `for T`; the other uses say `before it is used`. The one-line count is the sum of the uses with the same words.

Example 1, a program which goes on where the last CALL ended (CTL-387): the source, then the output `1`, the warning for `SET X UP BY 1` (`warning: the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start (reached 1 times)`), and the message for `T(X)` (a run-time error, status 255 for Micro Focus):

    the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start

The way out keeps the number in WORKING-STORAGE: `01 KEPT PIC 9(5) VALUE 1.`, `SET X TO KEPT` at the start and `SET KEPT TO X` before GOBACK. It shows 1, 2, 3. And `SET X TO 1` at the start of each CALL, as the messages say, runs with status 0 and tells nothing.

Example 2, `SEARCH` without a `SET` before it (CTL-392): the source, the message at `SEARCH` (a stop of ours, status 3), and the changed line `SET X TO 1` before it, with the output: status 0, nothing told.

**With `OLDINDEX`** a table of 9000 occurrences has at the start of a CALL 8224 (two spaces), which lies inside: a use as a subscript (`MOVE ... TO T(X)`) is told with the words for T and changes `T(8224)`, as today; `SEARCH` stops as in Example 2 (status 3). This is ours: no page tells what the index holds before SET.

**In every other dialect** (GnuCOBOL, ISO 1985 and later, RM/COBOL, Hitachi, Fujitsu, ACUCOBOL-GT, NonStop) the index of a table in LOCAL-STORAGE is new at each CALL as well, and it begins as at the first CALL today: 1 in GnuCOBOL and ISO 1985, 538976288 (spaces) in RM/COBOL, 0 in Hitachi. The bytes are ours; for GnuCOBOL and ISO 1985 data without a VALUE is X"00", the 1 is the index's own first value; no page of these dialects was read on an index before SET. Nothing is warned and nothing stops by this part; a subscript outside the table stops with the ordinary subscript message, and `SEARCH` runs as today.

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus with a `LOCAL-STORAGE SECTION`, IBM with `RECURSIVE`: the index of a table in `LOCAL-STORAGE` or `LINKAGE` is SET in one CALL and used in the next one (run, compiled programs, Java, with the same status) | It kept its value | The run stops at `SEARCH` (status 3) and at a subscript outside of the table (a run-time error: 255 Micro Focus, 32 on Windows, 3 others; 3 with `NOBOUND`); every other use is told by a warning, and has another number than before | `SET` it at the start of each CALL, or keep the number in WORKING-STORAGE |
| The same programs, which use such an index before the first `SET` of the first CALL (run, compiled programs, Java) | `SEARCH` executed `AT END` (Micro Focus) or stopped at `WHEN` (IBM); others went on without a word | `SEARCH` stops with the message (status 3); the others are told; with `OLDINDEX` a subscript inside the table is told and goes on | the same |
| GnuCOBOL, ISO 1985 and later: an index of a table in `LOCAL-STORAGE` which is SET in one CALL and used in the next one | It kept its value | 1 at the start of each CALL, as with cobc 3.2; nothing is told | the same |
| RM/COBOL, Hitachi and the other dialects of the part above: an index of a table in `LOCAL-STORAGE` SET in one CALL and used in the next one | It kept its value | New at each CALL, as at the first CALL today (538976288 in RM/COBOL, 0 in Hitachi; GnuCOBOL and ISO 1985: 1); nothing is told | nothing; do not rely on the bytes |
| Micro Focus and IBM: a program or method which calls itself, and uses the index of such a table behind the CALL | It had the index of the inner CALL | It has its own | nothing |
| The same with `PERFORM … TIMES` around the CALL, in `run` and compiled programs | It ended after the round of the inner CALL | All its rounds are executed | nothing |
| Micro Focus: the same with two sections used as functions in one expression, or with a section which performs itself, in `run` and compiled programs | The result or the parameter of the inner CALL | Its own | nothing |

`docs/using/json.md`, `run.data.undefined-bytes`: "a use of bytes … , or of an index which was not SET in this call", with the link to this part; it is also told by Java.
