       IDENTIFICATION DIVISION.
       PROGRAM-ID. LINE-ENDS-WINDOWS-MF.
      * Lines of LINE SEQUENTIAL files end with x"0D0A" on Windows
      * and with x"0A" on UNIX (BKFHFHORGSS005): by the platform of
      * the rules, here windows, on any machine, compiled as with run.
      * The file is read back in records of 3 bytes to see the end.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'ends.txt' ORGANIZATION LINE SEQUENTIAL
               FILE STATUS S.
           SELECT B ASSIGN TO 'ends.txt' ORGANIZATION SEQUENTIAL
               FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       FD B.
       01 RB PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE 'AB' TO R
           WRITE R
           MOVE 'C' TO R
           WRITE R
           CLOSE F
           OPEN INPUT B
           READ B
           IF RB(3:1) = X'0D' DISPLAY 'ENDS WITH CR' END-IF
           IF RB(3:1) = X'0A' DISPLAY 'ENDS WITH LF' END-IF
           CLOSE B
           OPEN INPUT F
           READ F
           DISPLAY '[' R '] ' S
           READ F
           DISPLAY '[' R '] ' S
           CLOSE F
           STOP RUN.
