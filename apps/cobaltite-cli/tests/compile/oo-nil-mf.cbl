       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: the NilObject, which NIL and
      * a null object reference refer to, with "equal" (clnill06),
      * "shallowCopy", "copy", "deepCopy" (clnill0a, clnill03,
      * clnill04) and "finalize" (clnill07), which give back null,
      * "asParameter" (clnill01) and "getAddress" (clnill08), which
      * give back zero and the null address, and "display"
      * (clnill05); a message which it does not understand ends the
      * run (10.6.1).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 R PIC X COMP-5.
       01 N PIC 9(9) COMP-5 VALUE 7.
       01 P POINTER.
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
           SET B TO A
           INVOKE NIL "copy" RETURNING B
           IF B = NULL DISPLAY "copy" END-IF
           SET B TO A
           INVOKE NIL "deepCopy" RETURNING B
           IF B = NULL DISPLAY "deepCopy" END-IF
           SET B TO A
           INVOKE NIL "finalize" RETURNING B
           IF B = NULL DISPLAY "finalize" END-IF
           INVOKE NIL "asParameter" RETURNING N
           DISPLAY N
           SET P TO ADDRESS OF N
           INVOKE NIL "getAddress" RETURNING P
           IF P = NULL DISPLAY "no address" END-IF
           INVOKE NIL "display"
           DISPLAY "|"
           SET B TO NULL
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
