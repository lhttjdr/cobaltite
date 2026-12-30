# T1127, unit review of 28fa02412 (2026-12-30): RETURN, code

- R1 SHS-069, user function: 1b gives its argument away (given.rs, of_functions), the row is `no-test`. A program in run and compiled, the refusal of Java with its words, and functions named in the guide's list (en, zh, ja).
- R2 docs/using/other-results.md (en, zh, ja): the old result of 1b (went on without a word, CDEFGHGH; now URR061, remedy) and of 1a (stopped before the statement; now goes on or tells the first error).
- R3 four rows say more than their programs: SHS-020 (GnuCOBOL), 070 (a routine the table does not have), 101 (BYTE-MODE-MOVE for MF), 105 (a pointer whose address nothing takes). Add the case or cut the row.
- R4 the guide says LINK and XCTL with COMMAREA: a run of both (LINK of the program itself), or XCTL goes out of the sentence.
- R5 the 160 cases ran before 28fa02412: the table once on the corrected commit, with --nocapture.
- R6 head of design/shared-storage.md still says "the code is not" written.
- Words: SHS-130 is red in the baseline too, so its control proves nothing: correct the sentence in T1127-code.tsv. Name SHS-124 and 125 as the controls of the new conditions of b7ad01d3f.
- calls-289, 774, 909 without a line in not_yet.tsv: not of this task.

# T1127, code review of 28fa02412: RETURN (no engine code has to change)

- C1 (with R4) the guide (overlapping-operands.md:190, zh, ja :192) and section 4 say a program stops after LINK or XCTL with COMMAREA: false, each link level has new WORKING-STORAGE. Correct the words; valid rows LINK to itself and XCTL to itself that go on; one row with an address through the COMMAREA (`addr.cbl`), run and compiled.
- C2 SHS-067: `compiled` is `no` ("not supported when compiling: T is used in a program which LINK started …"), and no test runs it.
- C3 (against R1) SHS-069: a function cannot call the program again: "the function F has CALL; do it in the program" (user_functions.rs:825; ADDRESS OF: 804). Make it the row of that refusal (its words tested) or remove it; take "function" out of section 4, the slice table and the claim. If T1142 (CALL in a function) comes later, the row becomes its work: one line in its task file.
- C4 wrong page: 26 of 28 new IBM titles cite "PDF p. 487" (STRING) for MOVE, INITIALIZE, ADD: p. 327 as in the rows; also the comment at the_commarea_of_link_is_asked_for and the 1a cases shs-061, 117, 123 to 127.
- C5 SHS-131: NOTFOUND compiled and the copybook in Java: run them or narrow the row; name cobaltite-java/tests/sql.rs.
- Rows for CANCEL and call again, and for ENTRY: one each.

Programs of the reviewer: ~/.cobaltite/scratch-moved/T1127-review/. One hand-over for R1 to R6 and C1 to C5.
