      * Case c1 of tools/screens/cases.txt: with CONSOLE IS CRT, the
      * console of GnuCOBOL is on the screen.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CONSOLES.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CONSOLE IS CRT.
       PROCEDURE DIVISION.
           DISPLAY 'A'. DISPLAY 'B'. DISPLAY 'C' AT 0505. DISPLAY 'E'.
           STOP RUN.
