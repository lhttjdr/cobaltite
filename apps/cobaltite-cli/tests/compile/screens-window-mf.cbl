      $SET PREPROCESS"window1" ENDP
      * The window syntax of ACUCOBOL-GT: positions count from the corner
      * of the window, and CLOSE WINDOW shows again what was under it.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. WINDOWS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(10).
       01 X PIC X(3) VALUE 'abc'.
       PROCEDURE DIVISION.
           DISPLAY ALL '*' AT 0101 WITH SIZE 160.
           DISPLAY WINDOW LINE 2 COLUMN 3 SIZE 6 LINES 1 ERASE POP-UP S.
           ACCEPT X AT 0102.
           DISPLAY X AT 0104.
           CLOSE WINDOW S.
           DISPLAY S AT 0301.
           DISPLAY X AT 0401.
           STOP RUN.
