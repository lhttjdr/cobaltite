       IDENTIFICATION DIVISION.
       PROGRAM-ID. lea6.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(6) VALUE "aaabbb".
       01 A PIC 9 VALUE 0.
       01 B PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           INSPECT S REPLACING ALL "aa" BY "xx" LEADING "a" BY "y"
           DISPLAY S
           GOBACK.
