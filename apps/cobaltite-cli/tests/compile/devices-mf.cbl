       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEVICES-MF.
      * Files on the devices of Micro Focus (HRRTRHRTCF1S; 15.2.1 of
      * prdevc, Server Express 4.0 SP2; Table 14-1 of prdevc, Object
      * COBOL 4.1): :CI: reads the standard input a record at a time,
      * as ACCEPT does, and stdout, :CO: and :CE: write in order with
      * DISPLAY. SORT uses them too.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT I ASSIGN TO ':CI:' ORGANIZATION LINE SEQUENTIAL
               FILE STATUS S.
           SELECT O ASSIGN TO 'stdout' ORGANIZATION LINE SEQUENTIAL
               FILE STATUS S.
           SELECT E ASSIGN TO ':CE:' ORGANIZATION LINE SEQUENTIAL
               FILE STATUS S.
           SELECT F ASSIGN TO ':CO:' FILE STATUS S.
           SELECT W ASSIGN TO 'work'.
       DATA DIVISION.
       FILE SECTION.
       FD I.
       01 R PIC X(5).
       FD O.
       01 P PIC X(5).
       FD E.
       01 T PIC X(5).
       FD F.
       01 Q PIC X(3).
       SD W.
       01 K PIC X(5).
       WORKING-STORAGE SECTION.
       01 A PIC X(5).
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN INPUT I OUTPUT O E F
           READ I
           ACCEPT A
           DISPLAY "D1"
           WRITE P FROM R
           DISPLAY "[" A "]"
           WRITE T FROM "err"
           WRITE Q FROM "xyz"
           DISPLAY " fixed"
           CLOSE I O E F
           DISPLAY S
           SORT W ON ASCENDING KEY K USING I GIVING O
           STOP RUN.
