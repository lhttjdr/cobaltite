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

**In a program which can call itself, each CALL has its own index for a table in the `LOCAL-STORAGE SECTION` or `LINKAGE SECTION`, and the index has no value until the CALL gives it one.** For Micro Focus such a program is one with a `LOCAL-STORAGE SECTION`, also if it never calls itself (HRLHLHPDF40F; without a value: HRLHLHCPRO01U052, and `DEFAULTBYTE` does not reach it: HRLHLHPDF306); for IBM one with `RECURSIVE`, and a method (Enterprise COBOL 6.4 Language Reference, pp. 74 and 203). A table in `LOCAL-STORAGE` counts in every program. `SET … TO`, `PERFORM VARYING` and `SEARCH ALL` give a value; `SET … UP BY` does not.

**What happens where the CALL has not given the index a value:**

| Use | What you see |
| --- | --- |
| `SEARCH`, and a subscript outside of the table | the run stops with the message below |
| any other use, as `SET N TO X`, `IF X > 5`, `PERFORM UNTIL X > 5`, `SET X UP BY 1` | a warning `run.data.undefined-bytes` with the index and the remedy (`the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start`), once for each place; the run goes on with a number which no program can count on |

Example 1, a program which goes on where the last CALL ended (CTL-387): the source, then the output `1`, the warning for `SET X UP BY 1` (`warning: <place>: the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start (reached 1 times)`), and the message for `T(X)`:

    the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start

The way out keeps the number in WORKING-STORAGE: `01 KEPT PIC 9(5) VALUE 1.`, `SET X TO KEPT` at the start and `SET KEPT TO X` before GOBACK. It shows 1, 2, 3. And `SET X TO 1` at the start of each CALL, as the messages say, runs with status 0 and tells nothing.

Example 2, `SEARCH` without a `SET` before it (CTL-392): the source, the message at `SEARCH`, and the changed line `SET X TO 1` before it, with the output: status 0, nothing told.

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus with a `LOCAL-STORAGE SECTION`, IBM with `RECURSIVE`: the index of a table in `LOCAL-STORAGE` or `LINKAGE` is SET in one CALL and used in the next one | It kept its value | The run stops at `SEARCH` and at a subscript outside of the table; every other use is told by a warning, and has another number than before | `SET` it at the start of each CALL, or keep the number in WORKING-STORAGE |
| The same programs, which use such an index before the first `SET` of the first CALL | `SEARCH` executed `AT END` (Micro Focus) or stopped at `WHEN` (IBM); others went on without a word | `SEARCH` stops with the message; the others are told | the same |
| GnuCOBOL: an index of a table in `LOCAL-STORAGE` which is SET in one CALL and used in the next one | It kept its value | 1 at the start of each CALL, as with cobc 3.2; nothing is told | the same |
| Micro Focus and IBM: a program or method which calls itself, and uses the index of such a table behind the CALL | It had the index of the inner CALL | It has its own | nothing |
| The same with `PERFORM … TIMES` around the CALL, in `run` and compiled programs | It ended after the round of the inner CALL | All its rounds are executed | nothing |
| Micro Focus: the same with two sections used as functions in one expression, or with a section which performs itself, in `run` and compiled programs | The result or the parameter of the inner CALL | Its own | nothing |

`docs/using/json.md`, `run.data.undefined-bytes`: "a use of bytes … , or of an index which was not SET in this call", with the link to this part.
