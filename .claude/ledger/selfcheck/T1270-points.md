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
