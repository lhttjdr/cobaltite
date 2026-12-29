       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALL-MISSING.
      * No other text is in the program (HRLHLHPDF804: the phrase ON
      * EXCEPTION is for a program which is not there).
       PROCEDURE DIVISION.
           CALL "NOTTHERE" ON EXCEPTION DISPLAY "NONE" END-CALL.
           STOP RUN.
