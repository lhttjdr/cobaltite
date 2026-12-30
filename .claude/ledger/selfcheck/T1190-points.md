# T1190 review points: JUSTIFIED in the entry of a host variable

From studies/T1190.md and selfcheck/T1190-matrix.tsv, by the author of the study, before the check of the study; its checker completes them. REPLACE is done (USR013): no change there.

P1 The border is the release: refused with 8.0.5, 8.1.5 to 8.1.7, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2; accepted with 12.1 and without a version. Rows at 11.2 and 12.1, and at 1.8 by decision 2.
P2 The page of each side is cited: PCB-00214 (Database Error Messages, by edition) and the release notes of 12.1, bug 9266470. The row and the message do not say "no page".
P3 The clause is found as JUSTIFIED, JUSTIFIED RIGHT, JUST and JUST RIGHT, and not in a comment, a name or a literal.
P4 `:A`, `:G.A`, `:G` with such an item in INTO and in VALUES, an element of a host table, an indicator, a block of PL/SQL, USING of a dynamic statement, CONNECT: each refused or told why not.
P5 Not refused: a JUSTIFIED item which no SQL uses, one in a group of which SQL uses another item, OpenESQL, Db2 and HiRDB, FD and LINKAGE items not in SQL.
P6 The refusal is seen by run, compiled, Java, check and lint, before anything runs; the same words, each item once.
P7 The remedy (an item without the clause and MOVE) is tried as the message says it, in the oldest and the newest release.
P8 With REPLACE or COPY which writes JUSTIFIED into the entry: one message, by USR013 or the refusal of COPY, not two which contradict.
P9 PHV-137 and tests/oracle/hostjust stay: from 12.1 on the text is at the left; "inferred" is said of the place of the text only.
P10 If PCB-00216 and 00218 come in: examples of the guides looked at first, as for INDEXED (docs/evidence/sql.md); no program of the vendor's samples stops.
P11 told: sqlca.md 196 and 219 in en, zh, ja, evidence/sql.md (English only), the Pro*COBOL version table with the border at 12.1.
P12 (check) An item in :G which redefines another is not substituted and not refused; an implicit VARCHAR (VARCHAR=YES) is one value; 1.8 stays accepted, with its source.

## Review of the design, round 1 (2026-12-30, design-reviewer): RETURN. Log: selfcheck/T1190-logs/review1.log

R1 (refusal; P7) The remedy stops for NULL, an empty text and no row: `A-SQL-ARR(1:0)` or `(1:8224) is not within its 5 characters`. In a FETCH loop a NULL after "AB" moves the old AB. Test SQLCODE, the indicator and LEN > 0 before the MOVE.
R2 (refusal; P4) The message gives the MOVE of a receiver for items which are sent (VALUES, WHERE, USING, CONNECT, PREPARE, IN) too. Say what to do for a sender, for an element of a table and for an item of :G, each tried.
R3 (claim; P12) PHV-429: the VARCHAR of level 49 with JUST at its text does not run today with VARCHAR=YES: `not supported: A`; without JUST it runs. check says nothing.
R4 (claim) Matrix, lines with "+": "taken" for all six ways, but the log has only run or check with MF. WHERE, USING, CALL, VARYING, level 49 and REPLACE or COPY are not in it; the block did not parse; the table ended with status 3.
R5 (when) 10.1 and 11.1 have no row, and the message would cite a book of theirs which does not have PCB-00214. Name the book for each release; rows also for 8.1.6, 8.1.7 and 9.0.
R6 (reader) Graph: the matrix has today's "whole" where the row says refused; page and PHV-420 do not say what the graph gives.
R7 (claim) A type with JUST (PHV-426) is accepted on the page of PCB-00214, which does not tell it: "ours", or a point.
R8 (told) docs/using/other-results.md, table of Pro*COBOL programs which stop, is not in the guide text (en, zh, ja).
R9 (question) `EXEC SQL VAR A IS ...` alone, with A JUST: is that a use? No row. Also a GLOBAL item used in a nested program.

## Round 2 (2026-12-30, design-reviewer, 4ff2227fe): RETURN for R10 only. R1 to R9 are answered. Logs: selfcheck/T1190-logs/review2.log, review2b.log

R10 (refusal) The remedy for a block or CALL changes what is sent, without a word:
- a) `MOVE 0 TO A-IND` in front of it also overwrites an indicator which the program has set: `CALL PR(:A:A-IND)` with -1 sends NULL today, with the guide's three lines it sends the text of A (ownold, ownnew); without the third line NULL (ownkeep). Say: 0 only where the program had no indicator; its own stays. Row: NULL sent to a block.
- b) by reading: a block or CALL which only READS A gets a VARCHAR instead of a CHAR, so `WHERE C = :A` with a CHAR(10) column is no longer compared blank-padded (compatibility README, PICX; 11.2, 4-23, 4-24). Say: such a block takes the plain `A-SQL PIC X(5)` of "the SQL reads the item"; the three lines are for one which fills A. Page, PHV-435 and guide in en, zh, ja.

Binding for the code (no return):
B1 A host table with FETCH: SQLERRD(3) counts all rows so far, so "up to SQLERRD(3)" is for SELECT only; the page and the guide say what FETCH takes (the difference to the count before).
B2 A CHAR column comes with its blanks: A-SQL-LEN is 5 for "AB   ", and the text stays at the left (qchar). One sentence in the guide, with RTRIM.
B3 CALL and an SQL error have no row or log of the author; both ran right in review2b.log (ctext to cerr). Take CALL into PHV-435.

## Round 3 (2026-12-30, design-reviewer, 1881e2ee3): PASS. R10 is answered (a: the program's indicator stays, none is added; b: what is only read takes PIC X). Log: selfcheck/T1190-logs/review3.log

Binding for the code (B1 to B3 of round 2 are in the texts now):
B4 Host table: the last rows come with SQLCODE 1403. With the first test of the guide, `IF SQLCODE = 0`, around the loop they are lost without a word (tab0: [ZZZZZ], tab1403: [   AB]). The program q-fetch-table has `0 OR 1403`; page and guide (en, zh, ja) do not say it. Say it there and show the loop of q-fetch-table; the test of PHV-436 runs that text of the guide.
B5 Page: "A NULL with an indicator is the one value for which A differs from before" is not so: a short text is at the right now, at the left before. Write "beside the place of the text".

## Round 4 (2026-12-30, design-reviewer, acad069c2; G1, G2): RETURN for R11 to R13, each an exemption wider than its page. Log: selfcheck/T1190-logs/review4.log

G1 (query of a cursor) and G2 (type, SAME AS) are right. The nine programs run with GC too, and translated to Java and run in MF, IBM and GC (27 runs) they show the same as `run`.
R11 (reader) `descriptorName` is not only an SQLDA: it has the name of a descriptor of ANSI dynamic SQL too, `ALLOCATE | GET | SET | DEALLOCATE DESCRIPTOR :A`, USING and INTO DESCRIPTOR :A. "The descriptor name, desc_nam, is a host variable" (11.2, 10-10). With DYNAMIC=ANSI m-desc-alloc and m-desc-get run today, with A JUST; by the page they go on without a word, and PCB-00214 is for them. Leave out only the name of an SQLDA. Row with DYNAMIC=ANSI.
R12 (claim) "in any program of the source, as `external_for` finds it": external_for looks only in the program of the statement and those around it (`outwards`). VAR in a contained program, :G in the outer one: G is two host variables (m-var-inner: [007AB   ] from two columns), and A with JUST would go on. Ask the program of the statement and those around it. Row.
R13 (claim) `EXEC SQL VAR G CONVBUFSZ (20)` gives no type, and G stays two host variables (m-convbuf: [007AB   ]). Only a varStatement with `externalDataType` counts. Row.
The code in koopa-rs-t1190-host (`is_below(.. "descriptorName")`, `typed`) has all three as the page has them.
Binding for the code: B6 the page has "805 <= release", but release_of gives 800 for 8.0.5 and 801 for 8.1.5 to 8.1.7; the code has 800, the page has to say it (missed before).

## Round 5 (2026-12-30, design-reviewer, c6c5cd7cb): PASS. R11 to R13, B4 to B6 are answered; PHV-440 to 442 read with their programs (lists/k.py, k3.log). The page of "desc_nam is a host variable" is 10-2, as the author has it, not 10-10 as R11 said.

## Code review, round 1 (2026-12-30, rules-reviewer; uncommitted on 7f36032cc, by reading, against c6c5cd7cb): RETURN for C1

C1 (control, valid) The exemption of an SQLDA does not work for its usual form. Without a colon the reference is the node `descriptorName` itself (semantics/src/embedded.rs:82), and `Tree::ancestor` begins with the parent, so `is_below(&r.node, &["descriptorName"])` (pro_cobol.rs:178) is false. `DESCRIBE SELECT LIST FOR S INTO SEL` with X PIC X(5) JUST in SEL runs today at 11.2 (k-sqlda.cbl, SQLCODE 0) and would stop with "X OF SEL cannot be a host variable". areas.rs:339 asks for both, the node and what is around it. The condition of c6c5cd7cb: such a node; and a name with or without a colon below describeOracle and describeInto. PHV-442 is the test which it needs (three programs, DESCRIBE INTO SEL, INTO :SEL, EXECUTE USING DESCRIPTOR SEL); without the exemption all three turn red, and today the first and the third do.

Binding for the commit:
C2 (told) The rows of c6c5cd7cb: the cases phv-424-descriptor-* are PHV-441, with DESCRIBE OUTPUT S USING DESCRIPTOR :A, which has no case; PHV-442; PHV-440 with `VAR G IS CHARF(8) CONVBUFSZ (20)`, which has none. The sentence "The descriptor name, desc_nam, is a host variable" is on 10-2 of the guide of 11.2, as the page has it; the comment in pro_cobol.rs and the cases have 10-10.
C3 (control) `WHENEVER SQLERROR DO CALL "S" USING A` with A JUST is no host variable (is_host_variable, 8-12, 8-13) and runs today (tried); no row and no case. It is the one exemption of the names left without its program.
C4 (claim) Sentences of the guide without a test: a CHAR column "AB   " stays at the left; MOVE A-SQL TO A of a plain PIC X(5) does not help (both tried on main: true); MOVE 0 TO BEFORE-IT after a second OPEN of the cursor. One case each.
C5 (claim) "or that version of pro-cobol in the project": no test runs a program or `check` with a project; the_graph_is_that_of_12_1 looks only for the absence of the refusal. One run with cobaltite.toml at 11.2 (refused, with the version) and at 12.1 (runs), run and compiled: T1250 lost its precompiler in just this place.

## Code review, round 2 (2026-12-30, rules-reviewer; 4c42c7bf3 on 78e7a92a8, against c6c5cd7cb): RETURN

C1 to C5 are answered: `is_sqlda` at pro_cobol.rs:173 tests the node and its ancestors; PHV-440 to 442, WHENEVER ... DO CALL, the CHAR column, the plain MOVE, the second OPEN and the project version test are there and green (selfcheck/T1190-logs/tests.log: 127 cases, 519 runs). No wrong result or crash found in the rule. Return for C6 to C9.

C6 (control; C1 fix) `describeInto` is a condition of the new exemption with no test. `is_sqlda` = `node.is_node_named("descriptorName") || is_below(node, &["describeOracle", "describeInto"])`. Dropping `"describeInto"` alone turns no test red: PHV-442-into and -into-colon use `SELECT LIST FOR ... INTO` (describeOracle; the tree has descriptorName with parent describeOracle), PHV-442-using uses the node test, PHV-441-describe is describeUsing and expects a refusal. The valid short Oracle method 4 form `EXEC SQL DESCRIBE S INTO :SEL` (SQL.kg:2762/2780; guide 11.2, 11-22/11-25) parses as describeInto with the reference node an identifier under descriptorName, neither the descriptorName node nor under describeOracle: without that one word an 11.2 program with X PIC X(5) JUST in SEL is refused "X OF SEL cannot be a host variable". Add it to PHV-442 and its row, and name in the control line the test which turns red for each disjunct.
C7 (control/claim; selfcheck lines 13 and 25; C1 fix) "the three PHV-442 programs turn red without the node test" is not true of `node.is_node_named("descriptorName")`: with that disjunct alone dropped, phv-442-into (reference node descriptorName, parent describeOracle) and phv-442-into-colon (identifier under describeOracle) stay green; only phv-442-using (parent parameterList) turns red. The line gives no test for `describeInto` (C6), and line 25 "each condition and guide sentence now has its program and row" is not true for it either.
C8 (told/claim; guide en, zh, ja; missed in round 1) `docs/using/input/sqlca.md:196` says "Up to 11.2 Pro*COBOL refuses the item with PCB-00214" (zh:198 "11.2 及更早的 Pro*COBOL"; ja:198 "11.2 までの Pro*COBOL"). Pro*COBOL 1.8 is older than 8.0.5 and takes it: PHV-422 (`[AB   ] 0`), the same section line 205 ("with 1.8 ... nothing changes"), design "Not refused ... release 1.8", compatibility README "1.8 takes it". A 1.8 user is told the opposite of the behaviour and of the same page. Say "From 8.0.5 to 11.2" in the three languages and in the design guide draft selfcheck/T1190-guide.md:7.
C9 (told; compatibility README zh and ja; missed in round 1) `docs/zh/dialects/compatibility/README.md:393` says "在运行前拒绝它，与 PCB-00214 相同" and `docs/ja/...:393` "PCB-00214 と同じく実行前に拒否し", while en:497 says "refused before the run, with PCB-00214". "Same as PCB-00214" is not a true statement (PCB-00214 is the message number, not a behaviour): say "以 PCB-00214 拒绝" / "PCB-00214 で拒否".

Bindings for the commit:
C10 (claim, test) `the_version_of_a_project_pcb_00214` (host_variable_cases.rs:367-375) at 12.1 checks only the absence of "PCB-00214" for `java`, `check` and `lint`; it does not check that java translated (exit 0, classes) or check/lint status. If the project path broke Java with another error the test stays green; check status/output for java at 12.1 or narrow selfcheck line 18.
C11 (claim/told, minor) design/procobol-host-variables.md:120 says `refuse_justified_host_variables(model, release)` while the code takes `(model, &OracleOptions)`, and "`Texts::is_varying` has the test" while `values_of_group` re-implements it; selfcheck/T1190-rows.tsv ends at PHV-440 (441 and 442 missing); selfcheck/T1190-code.tsv:6 cites code-programs.log (the pre-rule main run, "555 runs 0 to look at") for the remedies instead of tests.log; guide bullets without a case: "Read in one place and filled in another" (sqlca.md:259) and the Declare Section remedy (sqlca.md:261, no DECLARE_SECTION=YES run); the list of what reads an item omits `IN` (PHV-434-in tests it); sqlca.md:205 "An item in a group counts too" is said without the typed-group/VARCHAR/redefines exceptions (PHV-440-into runs); row PHV-440 says "the last two are refused" while phv-440-type-of-an-item is a third refused case.

## Code review, round 3 (2026-12-30, rules-reviewer; f8501f036 on 4c42c7bf3, against c6c5cd7cb): RETURN

C6 to C11 are answered: PHV-442-short (`DESCRIBE S INTO :SEL`), each disjunct of `is_sqlda` named with the case that turns red, guide and compatibility en/zh/ja say "From 8.0.5 to 11.2" and "with PCB-00214", design page and rows corrected, project test checks exit and Java classes, rows 441/442 and proof renewed; tests.log 6 passed, 130 cases, 528 runs; no product code changed. Return for C12 and C13.

C12 (told/claim) `docs/using/input/sqlca.md:205` (zh:207, ja:207, and selfcheck/T1190-guide.md:21): "An item in a group counts too, if the SQL names the group and the group is not one value (a `VARCHAR`, or a group with a type of `EXEC SQL VAR`), except one which redefines another." This is false for the valid programs of PHV-426 whose items have the clause only through a type or SAME AS: `01 T TYPEDEF. 05 A PIC X(5) JUST. 01 G USAGE T.` with `SELECT ... INTO :G` at 11.2 runs (PHV-426-typed-group), as does `01 G SAME AS T.` (PHV-426-same-as), because the items' own entries have no clause (`copy_of`). The group is not a VARCHAR nor a group with an `EXEC SQL VAR` type, and the item does not redefine, so the sentence tells a user the program stops when it runs (design line 142: these are not refused, "ours"). Say that an item whose own entry is not described with the clause does not count (an item or group of a type, one with SAME AS), or add them to the exceptions, in en, zh, ja and the guide draft.
C13 (control/claim; selfcheck line 18) selfcheck/T1190-code.tsv:18 says "at 12.1 runs, in run, compiled, Java, check and lint, each command exits 0 and Java makes classes". Lint exits 1 on PHV-421 with the `[SQL005]` warning (no WHENEVER, SQLCODE not tested), which the test itself allows (`host_variable_cases.rs:369-373`); verified with the binary. Say run, compiled, Java and check exit 0, Java makes classes, and lint exits 1 only with SQL005 (or make the line match what the test asserts).

Bindings / doubts for the commit:
B12 `docs/using/input/sqlca.md:259` "Read in one place and filled in another of the same statement": PHV-435-read-and-filled uses two host variables in a CALL (:A-IN, :A-OUT), which is not one item read and filled in one statement; the sentence speaks of an item used both ways (a statement `INTO :A ... WHERE C = :A`), which no case has. Rename the sentence or add that case.
B13 The redefines exception (design line 125, guide) rests on 11.2, 2-13, whose sentence only says Pro*COBOL issues no warning or error when one INTO uses both a group item and its redefinition; it does not say a JUSTIFIED redefining item inside the group is not seen. Doubt for the design, not changed here.
B14 phv-434-declare-section's title names only 4-18, while the row cites 14-13 for DECLARE_SECTION=YES; name 14-13 in the title too.

## Code review, round 4 (2026-12-30, rules-reviewer; 35af99222 on f8501f036, against c6c5cd7cb): RETURN for C14 only

C12, C13 and B12 to B14 are answered: the guide in en/zh/ja and the draft state the own-entry rule (typed group and SAME AS run), PHV-435-into-and-where is a SELECT which reads one item in WHERE and fills another in INTO, the design marks the redefines exception as ours (as 2-13 says only that there is no warning or error when one INTO uses both), the Declare Section title cites 14-13, the proof says lint exits 1 only with SQL005. tests.log 6 passed, 131 cases, 531 runs; precheck ok against f8501f036; no product code changed. No untrue sentence found in the guide, design or rows; only:
C14 (claim, selfcheck line 17) selfcheck/T1190-code.tsv:17 says "group exceptions, own entry (PHV-426 typed group and SAME AS) and leaving out a redefines (PHV-440-into)": PHV-440-into is the group with `EXEC SQL VAR G IS CHARF(8)` (from PHV-440), it has no REDEFINES. The case for leaving out a redefines is PHV-426-redefines (as line 12 of the same file has it). Cite PHV-426-redefines, and PHV-440-into for the group with a type of EXEC SQL VAR.

## Code review, round 5 (2026-12-31, rules-reviewer; head 35af99222 on f8501f036, against c6c5cd7cb): PASS

C14 is answered: selfcheck/T1190-code.tsv:17 now cites PHV-426-redefines for the redefines exception and PHV-440-into for the group with a type of EXEC SQL VAR (no code change, head 35af99222). Re-read that line and the earlier points C1 to C13 and B1 to B14: all answered; tests.log 6 passed, 131 cases, 531 runs; precheck ok against f8501f036; docs 11/11. Nothing in the rule, rows, guide or design remains to return. PASS.
