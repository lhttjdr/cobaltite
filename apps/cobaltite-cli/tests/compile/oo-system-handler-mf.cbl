       IDENTIFICATION DIVISION.
       PROGRAM-ID. HANDLERS.
      * Native OO COBOL of Micro Focus: the system exception handler
      * in a compiled program. "getSystemHandler" gives it back
      * (clexpt04), "setSystemHandler" sets another and gives back
      * the one before (clexpt09); until then it is a Callback of
      * "DefaultHandler" of the ExceptionManager (exptnmgr.cbl of
      * Personal COBOL for Windows 1.1, older than Server Express 4.0
      * SP2), which "displays the error number and message, then
      * terminates the application" (20.2.2): it displays what
      * "defaultHandler" of base.cbl of Personal COBOL for Windows 1.1
      * displays, waits for a line, and ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Guard IS CLASS "guard"
           Callback IS CLASS "callback"
           ExceptionManager IS CLASS "exptnmgr".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 R OBJECT REFERENCE.
       01 F PIC 99 COMP-5.
       01 M PIC X(81).
       PROCEDURE DIVISION.
           INVOKE Guard "new" RETURNING G
           INVOKE ExceptionManager "getSystemHandler" RETURNING D
           INVOKE D "getMessage" RETURNING M
           DISPLAY "[" M(1:15) "]"
           INVOKE D "active" RETURNING F
           DISPLAY F
           INVOKE Callback "new" USING G "onError" RETURNING C
           INVOKE ExceptionManager "setSystemHandler" USING C
               RETURNING O
           IF O = D DISPLAY "old" END-IF
           INVOKE ExceptionManager "getSystemHandler" RETURNING O
           IF O = C DISPLAY "set" END-IF
           INVOKE G "fail" RETURNING R
           IF R = G DISPLAY "returned" END-IF
           INVOKE ExceptionManager "setSystemHandler" USING D
               RETURNING O
           IF O = C DISPLAY "mine" END-IF
           INVOKE G "fail" RETURNING R
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM HANDLERS.
       CLASS-ID. Guard INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Guard IS CLASS "guard"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "fail".
       LOCAL-STORAGE SECTION.
       01 Num PIC X(4) COMP-5.
       LINKAGE SECTION.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING R.
           MOVE 18 TO Num
           INVOKE SELF "raiseException" USING Num RETURNING R
           EXIT METHOD.
       END METHOD "fail".
       METHOD-ID. "onError".
       LINKAGE SECTION.
       01 O OBJECT REFERENCE.
       01 N PIC X(4) COMP-5.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION USING O N RETURNING R.
           DISPLAY "error " N
           SET R TO O
           EXIT METHOD.
       END METHOD "onError".
       END OBJECT.
       END CLASS Guard.
