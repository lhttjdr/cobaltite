       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: classes which inherit from
      * Dependent, "an abstract class" whose superclass is Base
      * (cldepn00), as dependnt.cbl of Personal COBOL 1.1 has it:
      * "addDependent", "changed" with its parameter to the dependent,
      * through one without a "changed" of its own, and
      * "removeDependent". "changed" to two dependents, whose order no
      * page tells, is not executed, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Clerk IS CLASS "clerk".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE Account "new" RETURNING B
           INVOKE Clerk "new" RETURNING C
           INVOKE A "greet"
           INVOKE A "display"
           DISPLAY "."
           INVOKE C "changed" USING A
           INVOKE A "addDependent" USING B
           INVOKE B "addDependent" USING C
           INVOKE A "changed" USING A
           INVOKE B "removeDependent" USING C
           INVOKE A "changed" USING A
           INVOKE A "addDependent" USING C
           INVOKE A "changed" USING C
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Account INHERITS FROM Dependent.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Dependent IS CLASS "dependnt".
       OBJECT.
       METHOD-ID. "greet".
       PROCEDURE DIVISION.
           DISPLAY "hello"
           EXIT METHOD.
       END METHOD "greet".
       END OBJECT.
       END CLASS Account.
       CLASS-ID. Clerk INHERITS FROM Dependent.
       OBJECT SECTION.
       CLASS-CONTROL.
           Clerk IS CLASS "clerk"
           Dependent IS CLASS "dependnt".
       OBJECT.
       METHOD-ID. "changed".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           DISPLAY "own"
           INVOKE L "greet"
           EXIT METHOD.
       END METHOD "changed".
       END OBJECT.
       END CLASS Clerk.
