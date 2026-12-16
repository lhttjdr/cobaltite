      * The keys of functions by the rules of Micro Focus: CALL X'AF'
      * turns them on, ON EXCEPTION sees them, and CURSOR IS tells
      * where the cursor was. The last value of keys is not used.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEYS.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CURSOR IS C
           CRT STATUS IS S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) VALUE SPACE.
       01 F PIC 99 COMP-X VALUE 1.
       01 G.
          05 FILLER PIC 99 COMP-X VALUE 1.
          05 FILLER PIC X VALUE '1'.
          05 FILLER PIC 99 COMP-X VALUE 0.
          05 FILLER PIC 99 COMP-X VALUE 11.
       01 S.
          05 S1 PIC X.
          05 S2 PIC 99 COMP-X.
          05 S3 PIC X.
       01 N PIC 999.
       01 C PIC 9(4) VALUE 0103.
       PROCEDURE DIVISION.
           ACCEPT X AT 0101 ON EXCEPTION DISPLAY 'key' AT 0301
               NOT ON EXCEPTION DISPLAY 'done' AT 0301
           END-ACCEPT.
           CALL X'AF' USING F G.
           PERFORM 2 TIMES
               ACCEPT X AT 0101
                   ON EXCEPTION
                       MOVE S2 TO N
                       DISPLAY 'key' AT 0301 N
                   NOT ON EXCEPTION
                       DISPLAY 'done' AT 0301
               END-ACCEPT
               DISPLAY X AT 0201 S1 C
           END-PERFORM.
           MOVE 0 TO C.
           ACCEPT X AT 0401.
           DISPLAY C AT 0501.
           STOP RUN.
