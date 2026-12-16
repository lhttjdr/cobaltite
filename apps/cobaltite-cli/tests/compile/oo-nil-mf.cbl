       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: the NilObject, which NIL and
      * a null object reference refer to, with "equal" and
      * "shallowCopy", and a message which it does not understand,
      * which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE NIL "equal" USING B RETURNING R
           DISPLAY R
           INVOKE NIL "Equal" USING A RETURNING R
           DISPLAY R
           INVOKE B "equal" USING NIL RETURNING R
           DISPLAY R
           SET B TO A
           INVOKE NIL "shallowCopy" RETURNING B
           IF B = NULL DISPLAY "copy" END-IF
           INVOKE B "withdraw"
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "hello".
       PROCEDURE DIVISION.
           DISPLAY "hello"
           EXIT METHOD.
       END METHOD "hello".
       END OBJECT.
       END CLASS Account.
