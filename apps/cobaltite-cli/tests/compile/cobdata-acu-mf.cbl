      $SET DIALECT"ACU"
      $SET DISPLAY"CONSOLE"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COBDATA-ACU-MF.
      * Compiled with DIALECT"ACU", a name with a sub-path is looked
      * for in the locations of COBDATA too (HRENRHENVV01), so d/in.txt
      * is that of the folder cobdata-acu; one from the root is
      * refused, as the page does not tell whether it is put after a
      * location.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO 'd/in.txt' ORGANIZATION LINE SEQUENTIAL
               FILE STATUS S.
           SELECT G ASSIGN TO '/d/in.txt' ORGANIZATION LINE SEQUENTIAL
               FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(3).
       FD G.
       01 Q PIC X(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN INPUT F
           DISPLAY S
           READ F
           DISPLAY '[' R '] ' S
           CLOSE F
           OPEN INPUT G
           DISPLAY S
           STOP RUN.
