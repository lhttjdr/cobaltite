       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: the PROCEDURE DIVISION of a
      * class, executed once, before its first message, that of the
      * class it inherits from first; then the INVOKE is executed.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Savings IS CLASS "savings".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 H PIC 9.
       PROCEDURE DIVISION.
           DISPLAY "go"
           INVOKE Savings "new" RETURNING A
           INVOKE Savings "started" RETURNING H
           DISPLAY H
           INVOKE Account "started" RETURNING H
           DISPLAY H
           INVOKE Account "new" RETURNING A
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 Started PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO Started
           DISPLAY "account"
           EXIT PROGRAM.
       CLASS-OBJECT.
       METHOD-ID. "started".
       LINKAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION RETURNING L.
           MOVE Started TO L
           EXIT METHOD.
       END METHOD "started".
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Account.
       CLASS-ID. Savings INHERITS FROM Account.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Savings IS CLASS "savings".
       PROCEDURE DIVISION.
           DISPLAY "savings"
           EXIT PROGRAM.
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Savings.
