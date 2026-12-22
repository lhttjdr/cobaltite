      * Names in Shift_JIS, the encoding in which the source is read:
      * CALL of a PROGRAM-ID and of an ENTRY (HRLHLHPDF902) by a
      * literal and by an item, CANCEL, and files which ASSIGN names
      * in Japanese (prnals 8.11.1 of Server Express 2.0), also by a
      * dd_ variable which the program sets (BKFHFHNAMEU002). A name
      * with bytes which are no character of Shift_JIS ends the run.
      * Run and compiled the same.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "日本語.dat"
               ORGANIZATION IS SEQUENTIAL.
           SELECT F2 ASSIGN TO "REPORT"
               ORGANIZATION IS SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F1.
       01 R1 PIC X(10).
       FD F2.
       01 R2 PIC X(10).
       WORKING-STORAGE SECTION.
       01 NAMED PIC X(20).
       PROCEDURE DIVISION.
           CALL "日本語"
           CALL "日本語"
           CANCEL "日本語"
           CALL "日本語"
           MOVE "日本語" TO NAMED
           CALL NAMED
           CANCEL NAMED
           CALL NAMED
           CALL "入口"
           MOVE "入口" TO NAMED
           CALL NAMED
           MOVE "無い" TO NAMED
           CALL NAMED ON EXCEPTION DISPLAY "NO 無い"
           END-CALL
           OPEN OUTPUT F1
           WRITE R1 FROM "ABC"
           CLOSE F1
           OPEN INPUT F1
           READ F1
           DISPLAY R1
           CLOSE F1
           DISPLAY "dd_REPORT" UPON ENVIRONMENT-NAME
           DISPLAY "帳票.dat" UPON ENVIRONMENT-VALUE
           OPEN OUTPUT F2
           WRITE R2 FROM "DEF"
           CLOSE F2
           MOVE X"81FD" TO NAMED
           CALL NAMED
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM MAIN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. "日本語".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO N
           DISPLAY "PROGRAM " N
           GOBACK.
       ENTRY "入口".
           DISPLAY "ENTRY " N
           GOBACK.
