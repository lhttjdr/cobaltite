# T1270 review points: ADD and SUBTRACT below zero with GnuCOBOL

Written with the study by its author, as the PM asked for study and design in one go; a reviewer may add to them.

P1 Each condition of the rule has a row on both sides of its edge: one operand and two, 9 and 10 digits, 4 and 8 bytes, 2147483647 and 2147483648, -2147483648, `5` and `5.0`, ROUNDED, ON SIZE ERROR and NOT ON SIZE ERROR alone.
P2 Each statement: ADD, SUBTRACT, CORRESPONDING, SET UP and DOWN BY, PERFORM VARYING, several receivers of which one has no such item; those which stay: COMPUTE, GIVING, MULTIPLY, DIVIDE, MOVE.
P3 Receivers: COMP-5 of 1, 2, 4, 8 bytes and with GC+MF 3 and 5; BINARY-CHAR to BINARY-DOUBLE UNSIGNED; COMP with GC (cut, stays) and with GC+MF and GC+IBM; signed ones; zoned and packed.
P4 The operand of 4 unsigned bytes above 2147483647, for each kind of receiver.
P5 Run, compiled (the inline arithmetic of LLVM too) and Java give the same; Micro Focus, IBM, RM and ISO do not change.
P6 Does the unused half byte of packed items (NUM-645 to 694) stay as it is?
P7 The guide names who gets other results, among them loops which never ended.
P8 Where the item is: table, LINKAGE, EXTERNAL, level 66, key, SEARCH ALL, JSON, group MOVE.
P9 (design review 1) NOT ON SIZE ERROR alone: the rule holds for COMP-5 only. COMP and COMP-4 with -std=mf and ibm: SUBTRACT 1 FROM N with 0 gives 1, and what overflows leaves the item and does not run the phrase, as today (log review1-packed-and-not-on.log). NUM-748 has COMP-5 alone; by the table the right result of today would become 5535 or 65535.
P10 (design review 1) SUBTRACT of a binary item of 4 bytes WITHOUT a sign (9(9) COMP-5, COMP, BINARY-LONG UNSIGNED) from a packed integer of ten or more digits: with D = 1 and 5 cobc gives 4294967300, not 4. "The operand counts as a signed number of 32 bits for every receiver but two" is not so there; the amount is 4294967296 - D. NUM-751 has only D = 4000000000, where both readings agree. A row and a decision: ours has 4 today.
P11 (design review 1) `review1-model.py <seed>`: 60 random programs against the rule; run it again after the correction (known: P9, P10; its literal -2147483648 of SUBTRACT is a fault of the model).

## Check of the study by a second reviewer (2026-12-30): RETURN. Measured with cobc 3.2.0 of this machine: ~/.cobaltite/scratch-moved/T1270/review (r.py, a.py, d.py, e.py, f.py; c2.py: 700 random programs, receiver x operand x start x -std, 219 of them with the sum in bits)

P9 **The condition on NOT ON SIZE ERROR is wrong for COMP, COMP-4 and BINARY** (f.py). "NOT ON SIZE ERROR alone does not count, for it the rule holds" was measured for COMP-5 alone. With -std=mf, ibm, mvs and realia `SUBTRACT 1 FROM N NOT ON SIZE ERROR ...`, N 9(4) or 9(9) COMP with 0, gives 1, by an item too (5); without the phrase 65535 (5535 shown). COMP-5 and COMP-X: 65535 with the phrase as well. Ours gives 1 today, so by the rule as written programs which are right today would become wrong. A row on both sides.
P10 The operand of 4 unsigned bytes above 2147483647 is read as signed for more receivers than the study names: COMP-1, COMP-2, 9(9)V99 DISPLAY and 9(9)V99 COMP-5 (d.py, e.py: ADD of 4000000000 to 5 in COMP-2 gives -294967291). Not for 9(4)V9 COMP and 9(18) COMP which are cut. Measure whether NOT ON SIZE ERROR alone changes this for each kind of receiver.
P11 FUNCTION BYTE-LENGTH counts as LENGTH does (65533, of an item and of a literal); `adds_to_half` has `NumberFunction::Length` alone: see what BYTE-LENGTH is in our IR. ORD, MOD, MAX, INTEGER, INTEGER-PART, SIGN, ORD-MIN, STORED-CHAR-LENGTH: not, as the study says of ABS.
P12 -std: gcos is left out though the log has it: COMP-5 is cut there and gives 1. COMP keeps the bits with mvs and realia too, not only with mf and ibm; it is cut with acu, rm, bs2000, gcos, cobol85, 2014 and xopen. So the condition has to be the rule of the dialect ("cut to its picture") for COMP and for COMP-5 each, and rows for GC+GCOS and GC+MVS. GC+COBOL85 has no COMP-5.
P13 An item and then the literal 0 (`SUBTRACT D 0 FROM N`) counts as one operand (65533); 0 before the item, and ZERO, do not. Small: a row, or a known limit.

Right as written, measured again: one operand, literals as their sum and its limit; 9 and 10 digits, 4 and 8 bytes; subscripted items, INDEX, an index-name, RETURN-CODE; SET, CORRESPONDING, PERFORM VARYING with AFTER; ON SIZE ERROR and ROUNDED for another receiver; GIVING and COMPUTE; -fno-trunc, -O0, -g, binary-byteorder and binary-size for COMP-5. SET of an index and of an index item is signed and right today.
