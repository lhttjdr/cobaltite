IDENTIFICATION DIVISION.
PROGRAM-ID. SETS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9.
01 A PIC 9.
01 X PIC X.
01 Y PIC X.
01 G.
   05 GA PIC X.
   05 GB PIC X.
PROCEDURE DIVISION.
MAIN.
*> One write reaching two reads: one set, two REACHES.
    ACCEPT N
    MOVE 1 TO A
    DISPLAY A
    DISPLAY "AGAIN" A
*> Two writes reaching one read: one set of two writes.
    IF N = 1
        MOVE 2 TO A
    ELSE
        MOVE 3 TO A
    END-IF
    DISPLAY "BRANCH" A
*> One statement writing two items which one statement reads: a set for each item.
    MOVE "B" TO X Y
    DISPLAY X Y
*> A write of a group reaching reads of two of its fields: the same writes, a set for each item.
    MOVE SPACES TO G
    DISPLAY GA
    DISPLAY GB
    STOP RUN.
