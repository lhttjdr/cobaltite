       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: the phrases of METHOD-ID
      * which change nothing in a correct program (HRLHLHPDFX06).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Savings IS CLASS "savings".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE Account "count"
           INVOKE Savings "new" RETURNING A
           INVOKE A "all"
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       CLASS-OBJECT.
       OBJECT-STORAGE SECTION.
       01 Made PIC 9 VALUE 2.
       METHOD-ID. "count" STATIC PUBLIC.
       PROCEDURE DIVISION.
           DISPLAY "count " Made
           EXIT METHOD.
       END METHOD "count".
       END CLASS-OBJECT.
       OBJECT.
       METHOD-ID. "all" IS PUBLIC.
       PROCEDURE DIVISION.
           DISPLAY "public"
           INVOKE SELF "own"
           INVOKE SELF "unit"
           INVOKE SELF "heirs"
           INVOKE SELF "both"
           INVOKE SELF "last"
           INVOKE SELF "show"
           EXIT METHOD.
       END METHOD "all".
       METHOD-ID. "own" IS PRIVATE.
       PROCEDURE DIVISION.
           DISPLAY "private"
           EXIT METHOD.
       END METHOD "own".
       METHOD-ID. "unit" INTERNAL.
       PROCEDURE DIVISION.
           DISPLAY "internal"
           EXIT METHOD.
       END METHOD "unit".
       METHOD-ID. "heirs" PROTECTED.
       PROCEDURE DIVISION.
           DISPLAY "protected"
           EXIT METHOD.
       END METHOD "heirs".
       METHOD-ID. "both" PROTECTED INTERNAL.
       PROCEDURE DIVISION.
           DISPLAY "both"
           EXIT METHOD.
       END METHOD "both".
       METHOD-ID. "last" IS FINAL.
       PROCEDURE DIVISION.
           DISPLAY "final"
           EXIT METHOD.
       END METHOD "last".
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY "account"
           EXIT METHOD.
       END METHOD "show".
       END OBJECT.
       END CLASS Account.
       CLASS-ID. Savings INHERITS FROM Account.
       OBJECT SECTION.
       CLASS-CONTROL.
           Savings IS CLASS "savings"
           Account IS CLASS "account".
       OBJECT.
       METHOD-ID. "show" OVERRIDE.
       PROCEDURE DIVISION.
           DISPLAY "savings"
           INVOKE SUPER "show"
           EXIT METHOD.
       END METHOD "show".
       END OBJECT.
       END CLASS Savings.
