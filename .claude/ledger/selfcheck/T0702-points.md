# T0702 review points, slice 1: two runs with one relative or indexed file, GC, IBM and ISO:1985

Rule: only INPUT goes beside INPUT; else the OPEN of the second run fails and changes nothing: 61 (GC), 93 (IBM), the run ends with a message (ISO:1985). From studies/T0702.md with its Feasibility, before design and code. Pages: SC23-6855-02 pp. 199, 200; Enterprise COBOL 6.5 LR p. 312; X3.23-1985 VII-5; cobc 3.2, measured.

P1 All 16 pairs of INPUT, I-O, OUTPUT, EXTEND, relative and indexed, each dialect; an OPEN OUTPUT that fails does not empty the file.
P2 run, compiled and Java, each beside each; and a run of MF beside one of GC or IBM, in both orders, each with its own state.
P3 The shape gets no `OnePath`: what `one_path.is_some()` and Java's `microFocus` mean beside the lock (UFI064, WRITETHROUGH, `can_apply`, `is_of_other_organization` with 39, UFI047, UFI049, UFI024) is as before for GC, IBM and ISO. Name each place.
P4 Two SELECTs, and two programs of one run, on one file: ONE.cbl and TWO*.cbl give what they give today; the second OPEN finds the lock of its own run. The first CLOSE does not free the lock of the other one; INPUT first and then I-O while another run reads is 61 or 93.
P5 Clauses of GC change nothing: LOCK MODE (each form), SHARING in SELECT and OPEN, WITH LOCK of OPEN (INPUT/INPUT stays 00; `sharing_of_open` gives NoOther today).
P6 A killed run: the next OPEN is 00, for the three ways on Linux; on Windows a row in the run of GitHub. Is an OPEN just after the end of a process tried again, or a false 61 told?
P7 No lock to be had (folder without write permission): the run goes on with the warning, once; INPUT without it. `/dev/null`, a pipe, a missing OPTIONAL file, hard links, a symbolic link.
P8 EXTERNAL (compiled clears its shares and adds them at the CALL), GLOBAL, SORT USING and GIVING, CLOSE and OPEN again, STOP RUN without CLOSE, CANCEL.
P9 FILE STATUS, USE procedure, neither: the state and message of each. ISO:1985: the message comes before anything is changed and names the file and what to do.
P10 Affected in docs/using (en, zh, ja) with a tried example: parallel runs; CALL "SYSTEM" of a second run while the file is open; readers of an indexed GC file beside a writer, which cobc allows. input/README.md:543 and :961, design/files-between-runs.md:7 and execution.md tell the new state.
P11 Not solved and told: indexed, two SELECTs of one run which each change a record (IBM, ISO); sequential files of GC (slice 2).

Found in the review of the design, could have been named before:

P12 One run, indexed, IBM and ISO:1985: F INPUT, G OUTPUT, F is read and G written (INOUT.cbl in ~/.cobaltite/scratch-moved/T0702/rev/t): today all records are there afterwards. What does a shared store make of it?
P13 Two SELECTs with the same ALTERNATE RECORD KEYs in another order (ORD.cbl, there): the same file attributes, 00 today, never 39.
P14 INPUT beside a writer on Windows: `run_lock::take` waits its 20 tries itself for a lock with others; how long is a loop around it?

Found in the review of the code, could have been named before:

P15 A called program of MF whose version does not look at its run unit (COBOL 3.2, Object COBOL 4.1, level 10 and older) beside a file of a GC, IBM or ISO:1985 caller: UFI024 stops run and compiled now, 00 before. Row at the default and at unguaranteed, guide and Affected.
P16 F INPUT, then an OPEN of G which fails (OUTPUT of a file 444: 37; IBM other keys: 39) after `strengthen`: the run keeps the lock alone though it only reads; another run's INPUT gets 61, 93 or the message.
P17 The guide tells who is kept out by a run which has only INPUT left after the CLOSE of its writer (FBR-159), and SORT of IBM with a USE procedure.

Found in review 2 of the code:

P18 One run has the file by two hard links (F INPUT by one, G I-O by the other) while another run reads it by the first name: G is kept out; no change of either run is undone (relative: the store has no stamp).
P19 A lock which was lost while it was changed (Windows, Java) is not had again beside a store which was read under it.

Found in review 4 of the code (tip 461123eb7), could have been named before:

P20 Relative file, G with a longer record beside F (FBR-193, 202), by one name and by a hard link: what is in the file after both changed a record and closed, in either order; can F and G open it again; run and Java alike.
P21 Indexed file, G longer, and the size of the file is a multiple of the record of G (3 records of 8 bytes, G has 12): is it 39 as FBR-202 and the guide say, or 00 with parts of two records.

Found in review 3 of the design (a8c82df1b), could have been named before:

P22 The remedy of the messages on the file which is there, not on a new one: both SELECTs with 12, the file made with 8 (3 records, indexed): 00, and REWRITE loses record 2 (~/.cobaltite/scratch-moved/T0702-review5/t.log). Which length is the right one, and what about the file?
P23 The words of the message in FBR-212 (H is described as F) and FBR-219 (12 and up to 12): what are "both", and what is to be changed?
P24 Programs which only read a relative file by two lengths read whole records today (GC 00, IBM 04): who tells them that they stop?

Found in review 4 of the design (9267cb9ba), for the code and its guide text:

P25 Guide, "If one of the two is shorter, add `02 FILLER PIC X(4)`" (T0702-guide-texts.md, en, zh, ja): shorter than the record of the data file, not than the other SELECT. In a file made with 8, with G 12, the FILLER in F gives the loss of P22; there G is to be cut.
P26 The advice of FBR-212 while F is still open: H described as G beside F INPUT has 00, in the three ways (the log has it only with F closed: FI0 39).

Found in review 5 of the code (daa745487), could have been named before:

P27 Indexed file, IBM and ISO:1985, both described with several lengths (two record descriptions, up to 8 and up to 12), both only read: whole records with 00 on main, 39 now (FBR-220). Which row of the guide says so?
P28 Each form and size a row names is in its test: two record descriptions beside RECORD VARYING (FBR-209, 220), the size with which G alone gets 00 (FBR-215), each pair of modes for 2 of 12 and for 2 of 8 (FBR-210, 223), the file read by both names (FBR-214).
