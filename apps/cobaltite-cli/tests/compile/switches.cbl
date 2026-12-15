       IDENTIFICATION DIVISION.
       PROGRAM-ID. SWITCHES.
      * Switches as --switches sets them, and as SET changes them, also
      * in a program which is called.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           UPSI-0 IS SW0 ON STATUS IS ON0 OFF STATUS IS OFF0
           UPSI-1 IS SW1 OFF IS OFF1
           UPSI-2 ON ON2
           UPSI-7 IS SW7 ON ON7 OFF OFF7.
       PROCEDURE DIVISION.
           PERFORM SHOW
           SET SW0 TO OFF SW7 TO ON
           SET SW1 TO ON
           PERFORM SHOW
           CALL "INNER"
           PERFORM SHOW
           STOP RUN.
       SHOW.
           IF ON0 DISPLAY "0" END-IF
           IF NOT OFF1 DISPLAY "1" END-IF
           IF ON2 DISPLAY "2" END-IF
           IF ON7 DISPLAY "7" END-IF
           DISPLAY "=".
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           IF OFF7 DISPLAY "INNER OFF7" ELSE DISPLAY "INNER ON7" END-IF
           SET SW7 TO OFF
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM SWITCHES.
