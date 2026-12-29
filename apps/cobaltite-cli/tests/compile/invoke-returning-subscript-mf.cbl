      * The example of docs/using/returning.md: the class is
      * initialized at its first INVOKE and changes the subscript,
      * which counts before the INVOKE (ANSI X3.23-1985, IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       01 G.
          05 T PIC 9(3) VALUE 1 OCCURS 3.
       PROCEDURE DIVISION.
           MOVE 2 TO I.
           INVOKE Counter "seven" RETURNING T(I).
           DISPLAY "T(2) " T(2) ", T(3) " T(3).
           STOP RUN.
       END PROGRAM MAIN.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       PROCEDURE DIVISION.
           ADD 1 TO I.
           EXIT PROGRAM.
       CLASS-OBJECT.
       METHOD-ID. "seven".
       LINKAGE SECTION.
       01 L PIC 9(3).
       PROCEDURE DIVISION RETURNING L.
           MOVE 7 TO L.
           EXIT METHOD.
       END METHOD "seven".
       END CLASS-OBJECT.
       END CLASS Counter.
