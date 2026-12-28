      $SET HOSTFD
       IDENTIFICATION DIVISION.
       PROGRAM-ID. HOSTFDS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat"
               ORGANIZATION SEQUENTIAL FILE STATUS S.
           SELECT G ASSIGN TO "g.dat" ORGANIZATION SEQUENTIAL.
       I-O-CONTROL.
           SAME RECORD AREA FOR F G.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 FR PIC X(3).
       FD G.
       01 GR PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           MOVE "abc" TO FR
           OPEN OUTPUT F
           DISPLAY "[" GR "]"
           CLOSE F
           STOP RUN.
