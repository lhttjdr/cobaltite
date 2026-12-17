       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: classes which inherit from
      * Dependent, "an abstract class" whose superclass is Base
      * (cldepn00): their own methods, those of Base, and one of their
      * own with the name of one of Dependent. The methods of
      * Dependent are not executed, as no page tells which parameters
      * the dependents get (cldepn02), which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Clerk IS CLASS "clerk".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE Clerk "new" RETURNING C
           INVOKE A "greet"
           INVOKE A "display"
           DISPLAY "."
           INVOKE C "changed" USING A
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
           EXIT METHOD.
       END METHOD "changed".
       END OBJECT.
       END CLASS Clerk.
