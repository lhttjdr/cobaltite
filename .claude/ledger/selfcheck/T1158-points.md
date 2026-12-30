# T1158 slice 1 review points: VALUE in or under REDEFINES (Micro Focus)

The danger is a valid program that stops. Programs: `~/.cobaltite/scratch-moved/t1158-study/v` (V run, X stop). Study: studies/T1158.md, section 4.

P1 Level 88 at the entry with REDEFINES, below it, and in a type it uses (`USAGE T`): runs. Is it known by the level, or by the kind of clause? A level 78 behind the redefinition and a level 66 of the record: run.
P2 Where does the redefinition end? VALUE of the next item at the same level, at a lower level number, at 77, in the next section: runs. VALUE in the redefined item and in its children: runs, also where that item is itself inside of another redefinition (then it stops).
P3 Records of one FD or SD with VALUE and no REDEFINES clause: run. The layout marks them as sharing storage: does the rule ask for the clause, or for `redefines`?
P4 Each section by itself: WORKING-STORAGE, LOCAL-STORAGE, LINKAGE, FILE, THREAD-LOCAL. In LINKAGE and FILE the VALUE has no effect today: does the message still say something true? INITIALIZE … TO VALUE of such an item ran before.
P5 Forms of VALUE: figurative constant, NULL of a pointer, table `VALUE … FROM (1)`, VALUES ARE, a level 78 as the literal, an item with VALUE and no PICTURE. REDEFINES behind PICTURE or USAGE (40K allows it), FILLER and no name.
P6 Gap: a missing COPY between the entry with REDEFINES and the VALUE (it can begin a new record) is not sure; is one before the redefinition or behind the VALUE handled as T1063 does?
P7 Told once: two VALUEs below one redefinition, a VALUE in a redefinition of a redefinition, and an entry which T1063 refuses too (REDEFINES past storage, CONSTANT). run, compile, java, check, lint: the same words. Is the new id in `OURS`, `json.md` and the desktop patterns?
P8 Entries nobody wrote: SQLCA, ORACA, SQLDA, VARYING of Pro*COBOL, COBSQL and OpenESQL records, DFHAID, BMS maps, inherited data of a class. None may be told; a test with each that has a REDEFINES.
P9 Other dialects give what they gave: IBM (same rule, p. 225, not in this slice), GC, ACU (`settings.acu`), RM, classes; every release of MF, `MF:VC-2.1` too.
P10 The remedy as the message says it, run in three ways: VALUE moved to the redefined item, also where the redefinition is longer or numeric (`PIC 9(4) VALUE 1234` over PIC X(4)). Guide (en, zh, ja): who is affected, old and new value. DAT-122 only displays "RAN": is there a row which showed the wrong data before?
P11 (review 1) The item with the VALUE and the first item are of different kinds: `01 A PIC X(4). 01 B REDEFINES A PIC 9(8) COMP VALUE ZERO.`, COMP-1, POINTER VALUE NULL, COMP-3, a number under a text. "Give it to A" as the message says it: does the program run, and with the value of B? Also A with VALUE in A1 only, and the VALUE of the redefinition over A2.
P12 (review 1) Two reasons at one entry (EXTERNAL without a name and with REDEFINES; level 05 with REDEFINES): does the remedy of the reason told lead to a program that runs?
P13 (review 1) A method: EXTERNAL in its WORKING-STORAGE (allowed, HRLHLHPDF409) and VALUE in a redefinition there. The data of the class itself: what is told, what is "not yet"?
