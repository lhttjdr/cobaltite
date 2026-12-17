       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: Callback, entryCallback and the
      * ExceptionManager of the class library in a compiled program.
      * A Callback stores the receiver, the message and the addresses
      * of the parameters of "new", which come before those of
      * "invoke" (clcalb05, clcalb06); an entryCallback calls an
      * entry-point (clentr08, clentr09). "register" of the
      * ExceptionManager stores a Callback for an object or a class
      * object, which is then the exception handler of
      * "raiseException" (clexpt06, 20.2.2, 20.2.3); without one the
      * system exception handler of the class library displays the
      * exception, waits for a line and ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Greeter IS CLASS "greeter"
           Callback IS CLASS "callback"
           entryCallback IS CLASS "entrycll"
           ExceptionManager IS CLASS "exptnmgr".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G OBJECT REFERENCE.
       01 P OBJECT REFERENCE.
       01 Q OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 E OBJECT REFERENCE.
       01 R OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 F PIC 99 COMP-5.
       01 M PIC X(81).
       01 N PIC 9(9) COMP-5.
       PROCEDURE DIVISION.
           INVOKE Greeter "new" RETURNING G
           INVOKE Callback "new" USING G "pair" P RETURNING C
           SET P TO G
           INVOKE C "invoke" USING G RETURNING R
           IF R = G DISPLAY "back" END-IF
           INVOKE C "invoke" USING Q RETURNING R
           IF R = NULL DISPLAY "null" END-IF
           INVOKE C "getMessage" RETURNING M
           DISPLAY "[" M(1:6) "]"
           INVOKE C "getReceiver" RETURNING R
           IF R = G DISPLAY "receiver" END-IF
           MOVE 1 TO N
           INVOKE C "getParameter" USING N RETURNING R
           IF R = G DISPLAY "parameter" END-IF
           INVOKE Callback "new" USING G "PAIR" RETURNING Q
           INVOKE C "equal" USING Q RETURNING F
           DISPLAY F
           INVOKE C "active" RETURNING F
           DISPLAY F
           INVOKE Callback "new" USING G "check" RETURNING Q
           INVOKE Q "invoke" USING Q
           INVOKE entryCallback "new" USING "show" P RETURNING E
           INVOKE E "invoke" USING G
           INVOKE E "invoke" USING E
           INVOKE C "finalize" RETURNING C
           IF C = NULL DISPLAY "gone" END-IF
      * The exception handlers.
           SET Q TO NULL
           SET T TO NULL
           INVOKE Greeter "new" RETURNING P
           INVOKE Callback "new" USING G "onError" RETURNING C
           INVOKE ExceptionManager "register" USING G C
           INVOKE G "fail" RETURNING R
           IF R = G DISPLAY "returned" END-IF
           INVOKE G "failSuper" RETURNING R
           IF R = G DISPLAY "super" END-IF
           INVOKE Callback "new" USING G "onText" RETURNING E
           SET Q TO Greeter
           INVOKE ExceptionManager "register" USING Q E
           SET R TO G
           INVOKE P "failText" USING T RETURNING R
           IF R = NULL DISPLAY "null" END-IF
           INVOKE ExceptionManager "cancel" USING G RETURNING F
           DISPLAY F
           INVOKE ExceptionManager "cancel" USING G RETURNING F
           DISPLAY F
           INVOKE ExceptionManager "cancel" USING Q RETURNING F
           INVOKE G "fail" RETURNING R
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Greeter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Greeter IS CLASS "greeter"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "pair".
       LINKAGE SECTION.
       01 P OBJECT REFERENCE.
       01 Q OBJECT REFERENCE.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION USING P Q RETURNING R.
           IF P = Q DISPLAY "same" ELSE DISPLAY "other" END-IF
           SET R TO Q
           EXIT METHOD.
       END METHOD "pair".
       METHOD-ID. "check".
       LOCAL-STORAGE SECTION.
       01 F PIC 99 COMP-5.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           INVOKE L "active" RETURNING F
           DISPLAY F
           EXIT METHOD.
       END METHOD "check".
       METHOD-ID. "fail".
       LOCAL-STORAGE SECTION.
       01 Num PIC X(4) COMP-5.
       LINKAGE SECTION.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING R.
           MOVE 7 TO Num
           INVOKE SELF "raiseException" USING Num RETURNING R
           DISPLAY "after"
           EXIT METHOD.
       END METHOD "fail".
       METHOD-ID. "failText".
       LOCAL-STORAGE SECTION.
       01 Num PIC X(4) COMP-5.
       LINKAGE SECTION.
       01 T OBJECT REFERENCE.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION USING T RETURNING R.
           MOVE 8 TO Num
           INVOKE SELF "raiseExceptionWithTextCollection"
               USING Num T RETURNING R
           EXIT METHOD.
       END METHOD "failText".
       METHOD-ID. "failSuper".
       LOCAL-STORAGE SECTION.
       01 Num PIC X(4) COMP-5.
       LINKAGE SECTION.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING R.
           MOVE 9 TO Num
           INVOKE SUPER "raiseException" USING Num RETURNING R
           EXIT METHOD.
       END METHOD "failSuper".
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
       METHOD-ID. "onText".
       LINKAGE SECTION.
       01 O OBJECT REFERENCE.
       01 N PIC X(4) COMP-5.
       01 T OBJECT REFERENCE.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION USING O N T RETURNING R.
           DISPLAY "text " N
           IF T = NULL DISPLAY "no text" END-IF
           SET R TO NULL
           EXIT METHOD.
       END METHOD "onText".
       END OBJECT.
       END CLASS Greeter.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. show.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L1 OBJECT REFERENCE.
       01 L2 OBJECT REFERENCE.
       PROCEDURE DIVISION USING L1 L2.
           IF L1 = L2 DISPLAY "show same" ELSE DISPLAY "show other"
           END-IF
           GOBACK.
       END PROGRAM show.
