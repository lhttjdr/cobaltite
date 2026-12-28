       IDENTIFICATION DIVISION.
       PROGRAM-ID. HSTATUS.
      * Native OO COBOL of Micro Focus: the system exception handler
      * ends the run (20.2.2) with the RETURN-CODE of the class whose
      * method called the class library, not of the first program
      * (HRLHLHPDFC06).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Guard IS CLASS "guard"
           ExceptionManager IS CLASS "exptnmgr".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 R OBJECT REFERENCE.
       01 N PIC X(4) COMP-5 VALUE 18.
       PROCEDURE DIVISION.
           MOVE 9 TO RETURN-CODE
           INVOKE Guard "new" RETURNING G
           INVOKE ExceptionManager "getSystemHandler" RETURNING D
           INVOKE G "fail" USING N RETURNING R
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM HSTATUS.
       CLASS-ID. Guard INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Guard IS CLASS "guard"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "fail".
       LINKAGE SECTION.
       01 Num PIC X(4) COMP-5.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION USING Num RETURNING R.
           MOVE 5 TO RETURN-CODE
           INVOKE SELF "raiseException" USING Num RETURNING R
           EXIT METHOD.
       END METHOD "fail".
       END OBJECT.
       END CLASS Guard.
