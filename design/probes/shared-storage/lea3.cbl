       IDENTIFICATION DIVISION.
       PROGRAM-ID. lea3.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(6).
       01 A PIC 9.
       01 B PIC 9.
       01 C PIC 9.
       PROCEDURE DIVISION.
           MOVE "CBAAAA" TO S MOVE 0 TO A B C
           INSPECT S TALLYING A FOR LEADING "B" AFTER "C"
             B FOR LEADING "A" AFTER "B" C FOR ALL "A"
           DISPLAY A B C
           GOBACK.
