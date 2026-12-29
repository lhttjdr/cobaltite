      * A key which enters no character once the time starts again: the
      * pages differ (HRLHLHPDF801, uiadis, BKCICIADCFS023).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TIMEOUT2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5).
       01 S PIC X(3).
       01 F PIC 99 COMP-X VALUE 1.
       01 P.
          03 P-SETTING PIC 99 COMP-X VALUE 1.
          03 FILLER PIC X VALUE '6'.
          03 P-NUMBER PIC 99 COMP-X VALUE 15.
          03 FILLER PIC 99 COMP-X VALUE 1.
       PROCEDURE DIVISION.
           MOVE 'abcde' TO A.
           CALL X'AF' USING F P.
           ACCEPT A AT 0101 WITH TIME-OUT AFTER 10.
           DISPLAY 'REACHED' AT 0301.
           STOP RUN.
