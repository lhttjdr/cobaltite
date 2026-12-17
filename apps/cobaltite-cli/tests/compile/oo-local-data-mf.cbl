      $SET OOCTRL(+W)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLS.
      * Native OO COBOL of Micro Focus with OOCTRL(+W): "Working-Storage
      * to mean Object-Storage in instances and class objects" and
      * "Working-Storage to mean Local-Storage in methods" (cyadir of
      * Server Express 2.0; 1.0, 2.2 SP1 and 4.0 SP2 the same): each
      * object has its own Hits, and each call of "hit" its own Calls,
      * which starts from its VALUE.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE Counter "new" RETURNING A
           INVOKE Counter "new" RETURNING B
           INVOKE A "hit"
           INVOKE A "hit"
           INVOKE B "hit"
           STOP RUN.
       END PROGRAM CALLS.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Base IS CLASS "base".
       OBJECT.
       WORKING-STORAGE SECTION.
       01 Hits PIC 9 VALUE 0.
       METHOD-ID. "hit".
       WORKING-STORAGE SECTION.
       01 Calls PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO Hits
           ADD 1 TO Calls
           DISPLAY "hits " Hits " calls " Calls
           EXIT METHOD.
       END METHOD "hit".
       END OBJECT.
       END CLASS Counter.
