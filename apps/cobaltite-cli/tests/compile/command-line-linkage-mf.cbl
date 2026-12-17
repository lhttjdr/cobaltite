      $SET COMMAND-LINE-LINKAGE
      * The first program gets the command line as its parameter
      * (GUID-5C6BEF2F, HRRTRHRTCF05): the length and the text, and
      * no more. S, which it calls, is as without.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W.
           03 W-LEN PIC 9(4) COMP VALUE 3.
           03 W-TEXT PIC X(3) VALUE "abc".
       LINKAGE SECTION.
       01 COMMAND-LINE-PASS.
           03 COMMAND-LINE-LEN PIC 9(4) COMP.
           03 COMMAND-LINE PIC X(256).
       PROCEDURE DIVISION USING COMMAND-LINE-PASS.
           DISPLAY COMMAND-LINE-LEN "["
               COMMAND-LINE(1:COMMAND-LINE-LEN) "]"
           CALL "S" USING W
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 PASSED.
           03 PASSED-LEN PIC 9(4) COMP.
           03 PASSED-TEXT PIC X(3).
       PROCEDURE DIVISION USING PASSED.
           DISPLAY PASSED-LEN " " PASSED-TEXT
           EXIT PROGRAM.
       END PROGRAM S.
       END PROGRAM T.
