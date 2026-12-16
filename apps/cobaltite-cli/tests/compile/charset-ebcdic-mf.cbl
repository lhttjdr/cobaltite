      $SET CHARSET"EBCDIC"
      * CHARSET"EBCDIC" of Micro Focus (HRCDRHCDIR1T): literals and data
      * are EBCDIC, converted for DISPLAY, ACCEPT and names of programs
      * in items, and records of line sequential files (prnals 8.11 of
      * Server Express 2.0).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EBCDIC.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'lines.txt'
               ORGANIZATION LINE SEQUENTIAL FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       WORKING-STORAGE SECTION.
       01 T PIC X(4) VALUE 'Ab1'.
       01 N PIC S9(3) VALUE -12.
       01 X REDEFINES N PIC X(3).
       01 U PIC 9(3).
       01 Y REDEFINES U PIC X(3).
       01 P PIC X(8).
       01 A PIC X VALUE 'a'.
       01 B PIC X VALUE 'A'.
       01 S PIC XX.
       01 E PIC -ZZ9.99.
       01 EX REDEFINES E PIC X(7).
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
           OPEN OUTPUT F
           MOVE 'Ab' TO R
           WRITE R
           MOVE X'C105F1' TO R
           WRITE R
           CLOSE F
           OPEN INPUT F
           READ F
           IF R = X'C1824040' DISPLAY 'LINE ' R END-IF
           READ F
           IF R = X'C105F140' DISPLAY 'TAB' END-IF
           READ F AT END CONTINUE END-READ
           IF S = X'F1F0' DISPLAY 'STATUS ' S END-IF
           CLOSE F
           MOVE -12.5 TO E
           IF EX = X'6040F1F24BF5F0' DISPLAY 'EDITED ' E END-IF
           MOVE E TO N
           DISPLAY X
           DISPLAY FUNCTION UPPER-CASE(T) FUNCTION REVERSE('ab')
           IF FUNCTION ORD('A') = 194 DISPLAY 'ORD' END-IF
           COMPUTE U = FUNCTION NUMVAL-C('$ 12') + 1
           DISPLAY U
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       PROCEDURE DIVISION.
           DISPLAY 'IN SUB'
           GOBACK.
       END PROGRAM SUB.
       END PROGRAM EBCDIC.
