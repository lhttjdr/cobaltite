# T1254 review points: WRITE, REWRITE, RELEASE FROM is the written MOVE

Study: `studies/T1254.md`; table `T1254-matrix.tsv`. The danger: a refusal of today is lost, or one of run, compiled and Java keeps the old way.

P1 One way for the three statements: does `record_of` call the functions of a written MOVE, or a copy of some of them? Name each step of `move_statement` (bits, sent_value, object, address, index, check_moved, move_to_all) and what FROM does with it.
P2 HOST-NUMMOVE: 1a2b in 9(4) into X, X JUSTIFIED, a group, a number, an edited record: the words of MOVE, before anything is written (the file has no record), for WRITE, REWRITE, RELEASE, in run, compiled and Java. With SPZERO: the words of MOVE.
P3 HOST-NUMMOVE and a valid number still writes; a sender which is a group, a literal or a part is not asked.
P4 TRUNC"ACU": 1234567 into S9(5) COMP-5 is 34567 in each verb, also from a function; a COMP-5 item in a group record is not cut (group move). Java says the words of MOVE.
P5 URR061 with TRUNC"ACU": an item in the record itself is refused as today (`o/ov.cbl`), though the MOVE goes over a temporary. MOVE and INTO lose it (`o/ov2.cbl`): corrected with it or a task?
P6 Java: a record without a field (`find_passing_records`) and one with a field; the guard stands in both, once, before the text goes out. No `unsupported` for a program which runs today.
P7 The table in `check`: alphabetic, numeric, edited, alphanumeric-edited, index, for items and literals; the words name the statement ("WRITE FROM moves S as MOVE does") and the remedy, tried as written (PIC X).
P8 Which dialects are asked, each with its page: IBM, MF, ISO:1985 (uncertain, as MOVE), GC (cobc), RM pp. 395, 438, Fujitsu PDF 415, Hitachi 3020-3-D45-Q0 PDF 502. `into-with-varying` is no condition here.
P9 NOIOCONV: WRITE FROM stays a group move and is asked nothing by the table; REWRITE and RELEASE convert. JUSTIFIED by T1226.
P10 Programs which stop from now on: the guide (en, zh, ja) names D1, D3, D4, D5 with message and remedy, with an example that a test runs; `Changed-results:` lines.
P11 Object reference and index: refused in run, compiled and Java with the words of MOVE; Java no longer writes a class which does not compile.
P12 A file which is not open: status 48 as today, also with HOSTFD and TRUNC"ACU" (`hostfd_implicit`); with HOST-NUMMOVE and a bad number the order of the two is said and has a row.
P13 OCCURS DEPENDING ON in the record: `Length::Received` stays; ODOSLIDE; a sender with ODO; the undefined bytes which FROM carries (`carry`, `Cobol.carried`).
P14 FDCLEAR, FILE STATUS, INVALID KEY, ADVANCING, LINAGE, WITH LOCK: more operations before the Write change nothing there (Java `write` takes them one by one).
P15 `from_moves` crosses what `into_moves` does, and also literals, figurative constants, parts, subscripts, functions, LENGTH OF, RETURN-CODE; RETURN-CODE without a platform has its note and its refusal as MOVE.
P16 The proof does not compare FROM with itself: the other program has a written MOVE, and one value of each of D1 to D7 stands in a row with its number.
P17 Slice 3: bits into characters and a group, G and N literals with DBCS(3), numeric functions: GC runs, MF and IBM name the page.
P18 Told: design/files.md:78 ("are the MOVE to the record already"), docs/using/floating-moves.md:29, semantic-rules.md:636, compatibility rows; en, zh, ja.
P19 The other implicit moves of section 4 are tasks or lines of found.md, not half solved here.
P20 `record_of` calls the body of `move_statement`; nothing of it is copied. The message names of a constant (`written`) find the operand of FROM as they find that of MOVE.
P21 HOST-NUMMOVE and a file which is not open: the MOVE stops first; a good number keeps 48 (chk/c1, c2, c3).
P22 The remedy depends on the sender: PICTURE X for an integer, an edited item, a literal; not for a number with decimals (chk/r5), there a group record (chk/r3).
P23 A literal longer than the record is told by check and lint as for MOVE (DAT006).
P24 The receiver behind the temporary of TRUNC"ACU" is asked for URR061 in MOVE, INTO, CORRESPONDING and FROM; a MOVE of an item to itself still runs.
P8 is limited by the decision of the PM: RM, Fujitsu and Hitachi stay as on main.

## Design review, round 1 (2026-12-30): RETURN for P25. Programs: ~/.cobaltite/scratch-moved/T1254/review

P25 (cause: valid) Java and TRUNC"ACU": the design stops programs which run right today. Tried: record PIC S9(5) COMP-5, `WRITE R FROM 12` and FROM an X(3) item with 012 run in Java with the bytes of run, 0C0000 (aculit.cbl, acux.cbl). With `move_one` they go through the packed temporary and are refused. Java can do the cut at small cost, by reading (not built):
  - The temporary needs only a local variable. `declare_temporaries` (java sections.rs:178) declares one for each hidden receiver of a `Move` or `Compute`, with the type of `field_type`, and puts it into `self.temporaries`, which `path` asks first (places.rs:69). `field_type` has a type for a packed number.
  - `stored_as` (numbers.rs) cuts a packed receiver to its digits already: `% 100000`, or `Cobol.truncate`. The second MOVE, from the variable to the item, then has a number of n digits, which fits COMP-5: so `storing a large number in R, which is COMP-5` goes for this directive too, where S9(9) COMP-5 with 12 is refused in Java today (acufit.cbl).
  - What goes: the refusal in places.rs:79 to 83 and the part of `refuse_unheld` (held.rs) for the cut; the test `moves_to_comp_5_with_trunc_acu_refused_guid_04c1cff2`; "Java: not yet" in FILES-1246, 1247, 1263, 1267, MDN-074, WHN-007, 008, 101, 103, 134, 165, 179; the line "The same in Java" of the table.
  - To design: MOVE with one and several receivers, each in its turn (WHN-007, 101, 103), CORRESPONDING, a function (`Compute` into the temporary), INTO, FROM in `write` of java files.rs (the second `Move` reads the variable, also for a record without a field), a variable used in a lambda or declared twice in a loop, S9(18) and 9(18), decimals, a negative number to an unsigned item (`Repr::Wrapped`: the temporary is signed). A row for each with run, compiled and Java. My estimate is 1.5 to 2 h. If one kind does not go, refuse that kind alone and name it.
P26 (cause: claim) The table says of Java "Ran, if no number was too large for Java". It is refused today by the description of the sender and not by its number (acufit.cbl). With P25 the line goes; else correct it.

Read and right: move_one in place of copies; the two readers `written` and `overlaps`; URR061 behind the temporary; status 48 and the order with HOST-NUMMOVE; the remedies; the table by dialect; all kinds of cells of the matrix have a row.
E3 holds: identifier-1 alone in Enterprise COBOL 6.5 LR pp. 313, 443, 445, 486, 487 and in X3.23-1985 for RELEASE, REWRITE and WRITE (text of the pages searched). REWRITE of a collection with KEY takes a literal (Micro Focus): the mark does not touch that branch.

## Code review, round 2 (2026-12-31), 3661c70a5: RETURN. All were visible in round 1 ("missed before")

P27 (claim) Each sentence of "Who is affected" in write-from.md holds against every row of its own table and against FILES rows: "a program whose FROM a MOVE allows has no other result" (TRUNC"ACU": MOVE allows it, the result changes); NOIOCONV "none of this is asked" (object reference: FILES-1257b). What was there before: status 48 of a file which is not open with HOST-NUMMOVE; Java with TRUNC"ACU" refused.
P28 (reader) NOIOCONV: `is_group_from` asks the node `identifier`, which a constant of level 78 is too: `WRITE R FROM C78` with C78 VALUE "AB" and R PIC 9(4): run goes the way of MOVE, check says nothing. MOVE of it is told.
P29 (refusal) `--strict`, IBM and ISO:1985: FROM SPACES and FROM ZERO are refused by the same mark as a literal: a row for each statement, and the word in the guide.
P30 (control) A row whose test exists names it (FILES-1259: `dbcs_literals_after_from_hrlhlhpdfc0e`).
