       IDENTIFICATION DIVISION.
       PROGRAM-ID. REN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R.
          05 A PIC X(3) VALUE "ABC".
          05 B PIC X(3) VALUE "DEF".
          05 C PIC X(3) VALUE "GHI".
          66 AB RENAMES A THRU B.
       PROCEDURE DIVISION.
           MOVE AB TO C
           DISPLAY "[" R "]"
           MOVE B TO AB
           DISPLAY "[" R "]"
           GOBACK.
