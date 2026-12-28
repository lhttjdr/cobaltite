IDENTIFICATION DIVISION.
PROGRAM-ID. KILLS.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 REC.
   05 REC-A PIC X(4).
   05 REC-B PIC X(4).
01 BUF PIC X(8).
01 BUF-PARTS REDEFINES BUF.
   05 BUF-L PIC X(4).
   05 BUF-R PIC X(4).
01 OTHER-BUF PIC X(8).
01 TBL.
   05 CELL PIC X OCCURS 4.
01 FLAG PIC X GLOBAL.
PROCEDURE DIVISION.
MAIN.
*> A write of the group replaces the earlier write of its field.
    MOVE "A" TO REC-A
    MOVE SPACES TO REC
    DISPLAY REC
*> A write of a part, by reference modification or a subscript, replaces nothing.
    MOVE "ABCDEFGH" TO OTHER-BUF
    MOVE "X" TO OTHER-BUF (1:1)
    DISPLAY OTHER-BUF
    MOVE "WXYZ" TO TBL
    MOVE "Q" TO CELL (2)
    DISPLAY TBL
*> In one storage: the redefining record replaces its field; the record it redefines does not.
    MOVE "L" TO BUF-L
    MOVE SPACES TO BUF-PARTS
    MOVE "12345678" TO BUF
    DISPLAY BUF-L
*> A GLOBAL item, written here, read and written in the nested program.
    MOVE "N" TO FLAG
    CALL "INNER"
    DISPLAY FLAG
    STOP RUN.
IDENTIFICATION DIVISION.
PROGRAM-ID. INNER.
PROCEDURE DIVISION.
WORK.
    DISPLAY FLAG
    MOVE "Y" TO FLAG
    GOBACK.
END PROGRAM INNER.
END PROGRAM KILLS.
