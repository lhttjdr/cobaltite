# T1310 review points: files of the OBJECT and CLASS-OBJECT paragraph

Study: `studies/T1310.md`, sections 8 and 9. The danger: one place still asks the program instead of the object.

P1 Two objects, two names (O05) and one name (O03): files, statuses and exit code the same in run, compiled and Java: two files; 9A, then 48.
P2 Compiled: do all three places of `emit.rs` that give a number (`file_index`, `file_areas`, WRITE) ask for the object? A row each for OPEN, READ, WRITE, REWRITE, DELETE, START, CLOSE, UNLOCK, DELETE FILE.
P3 A connector added at run time has its `FileMeta` beside it: the end of the run, CANCEL, a failure and CICS levels (`own_files`) reach it. Row: two objects leave their files open, the run ends normally and with an error.
P4 EXTERNAL (O15, I3): one connector for all objects, also with a program that has the same file; the constant number stays.
P5 The class object: C and its subclass K both open the file of `cm1` at once: two connectors (compiled gives one today).
P6 An inherited method called on an object of the subclass (I1), with a second object of the superclass at the same time.
P7 A class that extends WITH DATA (`extended_data`) and one that inherits WITH DATA: whose connector?
P8 `copy` and `basicCopy` (`shallow_copy`) with the file open and closed: decided (E4) with the search recorded, the same in all three ways. Java copies fields: does it share the connector?
P9 `finalize` closes the open file (E1, decided by the PM), and a new object then opens it with 00: the same in three ways; Java gives 9A today (O14). Also `finalize` of an object whose file is EXTERNAL and is used by another object: what does the design say, and from which page?
P10 A method that invokes another object which uses its own file, and goes on with its own: is the connector asked again after the INVOKE? Recursion on the same object.
P11 LINAGE, ASSIGN to an item of OBJECT-STORAGE, RECORD VARYING, RELATIVE KEY: the values are those of the same object as the connector.
P12 SD in OBJECT stays refused ("belongs to another program"); is the text right, and is SORT USING or GIVING a file of OBJECT reachable at all?
P13 IBM: refused before anything runs, page 162, in run, check and Java, at the FILE SECTION and not at the first OPEN.
P14 The guide says who is affected (compiled programs that shared a file between objects by accident: 48) with EXTERNAL or CLASS-OBJECT as a remedy that was run.

Added by the design review (3b0a45d282, returned):

P15 (missed before) The mirror of MFC-048: K `INHERITS FROM C WITH DATA` and K itself has a `FILE SECTION` in the paragraph, C has none. Today `run` and compiled show "    0 00050", then "00005 10008 00001", exit 0, for N1 5, N2 8 (`t.cbl c.cbl k.cbl`, K with `FD H`, `01 HR PIC X(4)`): the record of K stands before the copied data. Refused as MFC-048, also with both files; CLASS-OBJECT too; EXTERNAL and class body of K as remedies, each run.
P16 (missed before) Two places end an object by "finalize" of Base: the arm `"finalize"` (interp/src/objects.rs:1014, native/src/objects.rs:675) and `go_on_finalizing` (interp/src/objects.rs:1575, native/src/objects/finalizing.rs:83), for an element of a collection without a method of its own ("removeFirstandFinalize", "removeLastandFinalize", "deepFinalizeWithDepth"). Java has one (`library`, Cobol.java:16904). One function for both, and a row through a collection in the three ways.
P17 For the coder: the page says FILES-1530 to FILES-1565, the table ends at 1564.

Added by the second design review (c68c50b48a, passed), for the coder:

P18 The first step of the code is the web search for UOO134, recorded in docs/evidence. Finds it a page, the rows FILES-1548 and 1549 and the words go back to the design. No refusal is committed before it.
P19 "Before" in the row on WITH DATA is not whole: a file in BOTH paragraphs with record areas of one length runs right today though both classes use their data (`mirboth`, round2.log: 5 8 1 2, then 5 9), and is refused now. Correct the sentence "right only where one of the two classes used its data" in the design and in the guide (en, zh, ja).
P20 MFC-056 has two programs: EXTERNAL is refused by Java (`mirext`), the class body runs there (`mirbody`). Two rows, or the test names the way of each.

Added by the code review of 197f6be373:

P21 (missed before) A USE procedure of a method, for the file by name and for a mode, with two objects of which one has the file open: which object's connector chooses it? Row in the three ways. (Tried in review: right in all three.)
P22 (missed before) "finalize" closes "without FILE STATUS" (design, "The end of an object"): a row in which a method puts "zz" into the status item, sends "finalize" to SELF and shows it: "zz". (Tried in review: right in all three.)
