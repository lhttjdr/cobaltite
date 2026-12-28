      $SET FILETYPE"21"
      * FILETYPE"21", the files of RM/COBOL, is for indexed files only:
      * the others are those of the File Handler (GUID-8F9ACEE9), and
      * the indexed file F is not opened, which would be refused
      * (HRCDRHCDIR37); compiled as with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FTYPE21.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT S ASSIGN TO "FT.SEQ".
           SELECT L ASSIGN TO "FT.LIN" ORGANIZATION LINE SEQUENTIAL.
           SELECT N ASSIGN TO "FT.REL" ORGANIZATION RELATIVE.
           SELECT F ASSIGN TO "FT.IDX"
               ORGANIZATION INDEXED RECORD KEY IS K.
       DATA DIVISION.
       FILE SECTION.
       FD S.
       01 RS PIC X(4).
       FD L.
       01 RL PIC X(4).
       FD N.
       01 RN PIC X(4).
       FD F.
       01 R.
          02 K PIC XX.
          02 X PIC X.
       PROCEDURE DIVISION.
           OPEN OUTPUT S L N
           MOVE "SEQ" TO RS
           WRITE RS
           MOVE "LIN" TO RL
           WRITE RL
           MOVE "REL" TO RN
           WRITE RN
           CLOSE S L N
           OPEN INPUT S L N
           READ S
           READ L
           READ N
           DISPLAY RS RL RN "|"
           CLOSE S L N
           STOP RUN.
