       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       AUTHOR. ME.
       REPLACE =="abcd"== BY =="zzzz"==.
           REPLACE OFF.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A1 PIC X(4) VALUE "abcd".
       PROCEDURE DIVISION.
           DISPLAY A1.
           GOBACK.
