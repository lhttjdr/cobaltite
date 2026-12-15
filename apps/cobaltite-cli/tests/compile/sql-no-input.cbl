       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOINPUT.
      * EXEC SQL needs a description of the input, which has the
      * answers: without one the run ends before the program starts.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 A PIC X(3).
       PROCEDURE DIVISION.
           DISPLAY 'NOT SHOWN'
           EXEC SQL SELECT X INTO :A FROM T END-EXEC
           STOP RUN.
