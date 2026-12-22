      $SET CHARSET"EBCDIC" COMMAND-LINE-LINKAGE
      * COMMAND-LINE-LINKAGE (GUID-5C6BEF2F, HRRTRHRTCF05) with
      * CHARSET"EBCDIC" (HRCDRHCDIR1T) is refused before the program
      * starts: no manual tells whether the command line is converted.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       LINKAGE SECTION.
       01 COMMAND-LINE-PASS.
           03 COMMAND-LINE-LEN PIC 9(4) COMP.
           03 COMMAND-LINE PIC X(256).
       PROCEDURE DIVISION USING COMMAND-LINE-PASS.
           DISPLAY 'STARTED'
           STOP RUN.
