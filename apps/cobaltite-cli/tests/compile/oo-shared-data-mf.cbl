      $SET OOCTRL(-W)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TALLY.
      * Native OO COBOL of Micro Focus with OOCTRL(-W): "the Compiler
      * interprets the Working Storage Section in a factory (class
      * object) or instance object source element as a Working-Storage
      * Section. You can code an Object-Storage Section too. The scope
      * of the Working-Storage Section is restricted to the factory
      * (class object) or instance object in which the section appears"
      * (opmfdi of Server Express 4.0 SP2): one copy, which all objects
      * share, where each object has its own Object-Storage Section.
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
           INVOKE Counter "made"
           STOP RUN.
       END PROGRAM TALLY.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Base IS CLASS "base".
       CLASS-OBJECT.
       WORKING-STORAGE SECTION.
       01 Made PIC 9 VALUE 0.
       OBJECT-STORAGE SECTION.
       01 Asked PIC 9 VALUE 0.
       METHOD-ID. "new".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING L.
           INVOKE SUPER "new" RETURNING L
           ADD 1 TO Made
           EXIT METHOD.
       END METHOD "new".
       METHOD-ID. "made".
       PROCEDURE DIVISION.
           ADD 1 TO Asked
           DISPLAY "made " Made " asked " Asked
           EXIT METHOD.
       END METHOD "made".
       END CLASS-OBJECT.
       OBJECT.
       WORKING-STORAGE SECTION.
       01 Hits PIC 9 VALUE 0.
       OBJECT-STORAGE SECTION.
       01 Mine PIC 9 VALUE 0.
       METHOD-ID. "hit".
       PROCEDURE DIVISION.
           ADD 1 TO Hits
           ADD 1 TO Mine
           DISPLAY "hits " Hits " mine " Mine
           EXIT METHOD.
       END METHOD "hit".
       END OBJECT.
       END CLASS Counter.
