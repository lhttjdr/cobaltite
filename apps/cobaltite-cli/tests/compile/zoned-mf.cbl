       IDENTIFICATION DIVISION.
       PROGRAM-ID. ZONED.
      * What run.invalid-zoned makes of characters which are no digits,
      * the same compiled as with run.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(3).
       01 N REDEFINES X PIC 9(3).
       01 Y PIC X(3).
       01 SN REDEFINES Y PIC S9(3).
       01 Z PIC X(4).
       01 LS REDEFINES Z PIC S9(3) SIGN LEADING SEPARATE.
       01 D PIC S9(4) SIGN LEADING SEPARATE VALUE 0.
       PROCEDURE DIVISION.
           MOVE "123" TO X. MOVE "12p" TO Y. MOVE "-012" TO Z.
           COMPUTE D = N + SN + LS. DISPLAY D.
           MOVE "12}" TO Y. COMPUTE D = SN. DISPLAY D.
           MOVE "*012" TO Z. COMPUTE D = LS. DISPLAY D.
           MOVE "AB1" TO X. COMPUTE D = N. DISPLAY D.
           STOP RUN.
