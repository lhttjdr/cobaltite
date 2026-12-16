      $SET CHARSET"EBCDIC"
      * CHARSET"EBCDIC" of Micro Focus (HRCDRHCDIR1T): literals and data
      * are EBCDIC, converted for DISPLAY, ACCEPT and names of programs
      * in items (prnals 8.11 of Server Express 2.0).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EBCDIC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(4) VALUE 'Ab1'.
       01 N PIC S9(3) VALUE -12.
       01 X REDEFINES N PIC X(3).
       01 U PIC 9(3).
       01 Y REDEFINES U PIC X(3).
       01 P PIC X(8).
       01 A PIC X VALUE 'a'.
       01 B PIC X VALUE 'A'.
       PROCEDURE DIVISION.
           IF T = X'C182F140' DISPLAY 'LITERAL' END-IF
           IF X = X'F0F1D2' DISPLAY 'ZONED' END-IF
           ADD 20 TO N
           COMPUTE U = N * 3
           DISPLAY T '|' X '|' U
           IF A < B DISPLAY 'ORDER OF EBCDIC' END-IF
           ACCEPT T
           IF T = X'C1C24040' DISPLAY 'ACCEPTED ' T END-IF
           ACCEPT U
           IF Y = X'F0F4F2' DISPLAY 'NUMBER ' U END-IF
           MOVE 'SUB' TO P
           CALL P
           CANCEL P
           CALL 'SUB'
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       PROCEDURE DIVISION.
           DISPLAY 'IN SUB'
           GOBACK.
       END PROGRAM SUB.
       END PROGRAM EBCDIC.
