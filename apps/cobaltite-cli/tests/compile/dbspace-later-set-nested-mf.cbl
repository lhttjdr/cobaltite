      $SET DBCS"3"
      * DBSPACE in a later $SET of Micro Focus 2.3 (HRCDRHCDIR2J,
      * HHBUCHCOMP08) in a nested program, compiled as it runs: a
      * GLOBAL DBCS item of the program around takes the setting of
      * the statement which uses it, x"8140" with DBSPACE and x"2020"
      * after NODBSPACE, in Shift JIS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G PIC N(2) GLOBAL.
       PROCEDURE DIVISION.
           CALL "INNER"
           DISPLAY G "|"
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           MOVE N"“ú" TO G
           DISPLAY G "|"
      $SET NODBSPACE
           MOVE N"“ú" TO G
           DISPLAY G "|"
           EXIT PROGRAM.
       END PROGRAM INNER.
       END PROGRAM OUTER.
