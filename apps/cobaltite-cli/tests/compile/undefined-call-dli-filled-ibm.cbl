      * ours: only DL/I knows the length of the segment, and nothing
      * is
      * undefined.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'f.out' FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F RECORD VARYING FROM 3 TO 6.
       01 R.
           05 R1 PIC X(3).
           05 R2 PIC X(3).
       01 R3 PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 NM PIC X(8) VALUE 'SUB'.
       01 GN PIC X(4) VALUE 'GN'.
       LINKAGE SECTION.
       01 PCB.
           05 DBD PIC X(8).
           05 LEV PIC XX.
           05 ST PIC XX.
           05 PROC PIC X(4).
           05 FILLER PIC X(4).
           05 SEG PIC X(8).
           05 KFBL PIC 9(9) COMP.
           05 NSENS PIC 9(9) COMP.
           05 KFB PIC X(3).
       PROCEDURE DIVISION USING PCB.
           OPEN OUTPUT F
           MOVE 'GHI' TO R3 WRITE R3 CLOSE F
           OPEN INPUT F
           READ F
           MOVE SPACES TO R2
           CALL 'CBLTDLI' USING GN PCB R3
           DISPLAY R '|'
           GOBACK.
       END PROGRAM T.
