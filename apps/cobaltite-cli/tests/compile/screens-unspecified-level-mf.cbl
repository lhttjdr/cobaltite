      $SET PREPROCESS"window1" ENDP
      * A window past the edge of the screen: the page tells only that it
      * "extends off the screen" (BKUIUIWNSYS003F003, uiwnsy), point
      * USC044 of the registry of behaviour no manual settles. Refused by
      * run and by the compiled program alike, with the code.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. UNSETTLED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(10).
       PROCEDURE DIVISION.
           DISPLAY 'A' AT 0101.
           DISPLAY WINDOW LINE 2 LINES 25.
           DISPLAY 'NOT REACHED' AT 0101.
           STOP RUN.
