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

**In a program which can call itself, each CALL has its own index for a table in the `LOCAL-STORAGE SECTION` or `LINKAGE SECTION`, and the index has no value until the CALL does a `SET`.** For Micro Focus such a program is one with a `LOCAL-STORAGE SECTION`, also if it never calls itself (HRLHLHPDF40F); for IBM one with `RECURSIVE`, and a method (Enterprise COBOL 6.4 Language Reference, p. 203: "you must set the value of the index on every entry"). A table in `LOCAL-STORAGE` counts in every program.

Example: the program `keep` (CTL-387) with `SET X UP BY 1` in the second CALL. It shows `1` and stops:

    the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start

Then the two ways out, each as a changed line with its output:
- each CALL begins at 1: `SET X TO 1` at the start (1, 1, 1);
- the place is to be kept from one CALL to the next: `01 KEPT PIC 9(5) VALUE 1.` in WORKING-STORAGE, `SET X TO KEPT` at the start and `SET KEPT TO X` before GOBACK (1, 2, 3).

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus with a `LOCAL-STORAGE SECTION`, IBM with `RECURSIVE`: the index of a table in `LOCAL-STORAGE` or `LINKAGE` is SET in one CALL and used in the next one | It kept its value | Micro Focus: the run stops with the message above, and `SEARCH` executes `AT END` at once, without a message. IBM: the index is 0 at the start; `SET X UP BY 1` gives 1 | `SET` it at the start of each CALL, or keep the number in WORKING-STORAGE |
| GnuCOBOL: the same with a table in `LOCAL-STORAGE` | It kept its value | 1 at the start of each CALL, as with cobc 3.2 | the same |
| Micro Focus and IBM: a program or method which calls itself, and uses the index of such a table behind the CALL | It had the index of the inner CALL | It has its own | nothing |
| The same with `PERFORM … TIMES` around the CALL, in `run` and compiled programs | It ended after the round of the inner CALL | All its rounds are executed | nothing |
| Micro Focus: the same with two sections used as functions in one expression, or with a section which performs itself, in `run` and compiled programs | The result or the parameter of the inner CALL | Its own | nothing |
