       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMMAND-LINE-ACCEPT-MF.
      * command_line_accept TRUE in the run-time configuration file
      * (HRRTRHRTCF0R): the first ACCEPT behaves as ACCEPT FROM
      * COMMAND-LINE, those after it of the same program read the input
      * (Passing the Command Line, Micro Focus COBOL for UNIX, MPE/iX
      * 5.0). An ACCEPT of another program after it is refused, as the
      * pages do not agree on what it gets.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(9).
       01 B PIC X(9).
       PROCEDURE DIVISION.
           ACCEPT A
           ACCEPT B
           DISPLAY '[' A '][' B ']'
           CALL 'OTHER'
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OTHER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C PIC X(9).
       PROCEDURE DIVISION.
           ACCEPT C
           DISPLAY '[' C ']'
           GOBACK.
       END PROGRAM OTHER.
       END PROGRAM COMMAND-LINE-ACCEPT-MF.
