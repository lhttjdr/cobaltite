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
