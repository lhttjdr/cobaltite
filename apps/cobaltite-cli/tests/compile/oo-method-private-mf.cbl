       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: a method with the name of a
      * PRIVATE one of the superclass (UDT058, HRLHLHPDFX06).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Savings IS CLASS "savings".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       PROCEDURE DIVISION.
           DISPLAY "started"
           INVOKE Account "new" RETURNING A
           INVOKE A "all"
           INVOKE Savings "new" RETURNING A
           INVOKE A "all"
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "all".
       PROCEDURE DIVISION.
           INVOKE SELF "own"
           EXIT METHOD.
       END METHOD "all".
       METHOD-ID. "own" IS PRIVATE.
       PROCEDURE DIVISION.
           DISPLAY "own of account"
           EXIT METHOD.
       END METHOD "own".
       END OBJECT.
       END CLASS Account.
       CLASS-ID. Savings INHERITS FROM Account.
       OBJECT SECTION.
       CLASS-CONTROL.
           Savings IS CLASS "savings"
           Account IS CLASS "account".
       OBJECT.
       METHOD-ID. "Own".
       PROCEDURE DIVISION.
           DISPLAY "own of savings"
           EXIT METHOD.
       END METHOD "Own".
       END OBJECT.
       END CLASS Savings.
