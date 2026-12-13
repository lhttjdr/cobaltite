       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE38.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'PROBEX1'
               ORGANIZATION IS INDEXED
               ACCESS MODE IS DYNAMIC
               RECORD KEY IS K
               ALTERNATE RECORD KEY IS A WITH DUPLICATES
               FILE STATUS IS S.
       DATA DIVISION.
       FILE SECTION.
       FD  F.
       01  R.
           05  K PIC X(2).
           05  A PIC X(2).
       WORKING-STORAGE SECTION.
       01  S PIC XX VALUE SPACES.
       01  ALL-OF-THEM.
           05  S1 PIC XX VALUE SPACES.
           05  S2 PIC XX VALUE SPACES.
           05  S3 PIC XX VALUE SPACES.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           OPEN OUTPUT F.
           IF S NOT = '00'
               DISPLAY 'NOT MEASURED, THE FILE STATUS IS ' S
               STOP RUN.
           MOVE '01AA' TO R.
           WRITE R INVALID KEY CONTINUE.
           MOVE '02AA' TO R.
           WRITE R INVALID KEY CONTINUE.
           MOVE S TO S1.
           CLOSE F.
           OPEN I-O F.
           READ F KEY IS A INVALID KEY CONTINUE.
           MOVE S TO S2.
           MOVE '03BB' TO R.
           REWRITE R INVALID KEY CONTINUE.
           MOVE S TO S3.
           CLOSE F.
           DISPLAY 'THE STATUS CODES ARE ' ALL-OF-THEM.
           IF ALL-OF-THEM = '020223'
               DISPLAY 'RULE run.files.status ibm'
           ELSE IF ALL-OF-THEM = '000021'
               DISPLAY 'RULE run.files.status gnucobol'
           ELSE
               DISPLAY 'RULE run.files.status other'.
           STOP RUN.
