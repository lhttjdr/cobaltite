      * TIME-OUT AFTER of ACCEPT (HRLHLHPDF801 of Enterprise Developer
      * 2.1). Described keys take no time: where they end without
      * ending the ACCEPT the time-out is next. X"AF" with "6" sets the
      * unit and the new start (uiadis of Server Express 4.0 SP2).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TIMEOUT1.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CURSOR IS C.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C PIC 9(4) VALUE 0101.
       01 A PIC X(5) VALUE 'abcde'.
       01 N PIC S9(4) COMP VALUE 10.
       01 F PIC 99 COMP-X VALUE 1.
       01 P.
          03 P-SETTING PIC 99 COMP-X VALUE 1.
          03 FILLER PIC X VALUE '6'.
          03 P-NUMBER PIC 99 COMP-X VALUE 14.
          03 FILLER PIC 99 COMP-X VALUE 1.
       PROCEDURE DIVISION.
           ACCEPT A AT 0101 TIME-OUT AFTER +10.
           DISPLAY A AT 0301 C.
           PERFORM 2 TIMES
               MOVE 0101 TO C
               ACCEPT A AT 0101 WITH FULL TIME-OUT AFTER N
                   ON EXCEPTION
                       DISPLAY 'time-out' AT 0401 A C
                   NOT ON EXCEPTION
                       DISPLAY 'enter' AT 0501 A C
               END-ACCEPT
               MOVE 0 TO N
           END-PERFORM.
           CALL X'AF' USING F P.
           MOVE 15 TO P-NUMBER.
           CALL X'AF' USING F P.
           MOVE 0101 TO C.
           ACCEPT A AT 0101 WITH TIME-OUT AFTER 10
               ON ESCAPE DISPLAY 'again' AT 0601 A C
           END-ACCEPT.
           ACCEPT A AT 0101 WITH TIME-OUT AFTER -1
               NOT ON ESCAPE DISPLAY 'last' AT 0701 A
           END-ACCEPT.
           STOP RUN.
