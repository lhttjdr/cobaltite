      $SET DIALECT"ANS85"
      * DIALECT"ANS85" of 2.1 to 4.0 sets COMS85 (HRCDRHCDIRB0), which
      * changes nothing in a program without the communication module.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 7.
       PROCEDURE DIVISION.
           DISPLAY "RAN " N
           STOP RUN.
