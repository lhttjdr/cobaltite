       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMMAND-LINE-READ-MF.
      * command_line_accept TRUE in the run-time configuration file
      * (HRRTRHRTCF0R): the first READ of a line sequential file on :CI:
      * gets the command line, those after it the input (Passing the
      * Command Line, Micro Focus COBOL for UNIX, MPE/iX 5.0). An
      * ACCEPT after it is refused, as the pages do not agree on what
      * it gets.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT I ASSIGN TO ':CI:' ORGANIZATION LINE SEQUENTIAL
               FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD I.
       01 R PIC X(9).
       WORKING-STORAGE SECTION.
       01 A PIC X(9).
       01 S PIC XX.
       PROCEDURE DIVISION.
           OPEN INPUT I
           READ I
           DISPLAY '[' R '] ' S
           READ I
           DISPLAY '[' R '] ' S
           CLOSE I
           ACCEPT A
           DISPLAY '[' A ']'
           STOP RUN.
