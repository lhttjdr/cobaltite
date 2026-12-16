       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: methods by name in any case,
      * also in an item; SELF, SUPER and SELFCLASS; the data of the
      * class object, of each object, and the WORKING-STORAGE of the
      * class; methods of Base and Behavior; and a method invoked on
      * an object which "finalize" destroyed, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 N PIC S9(7)V99 VALUE 10.
       01 E PIC -9(7).99.
       01 M PIC 9(4).
       01 SAME-ONE PIC 99 COMP-5.
       01 H PIC S9(9) COMP-5.
       01 MNAME PIC X(10) VALUE "Balance".
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE Account "NEW" RETURNING B
           INVOKE A "deposit" USING N
           INVOKE B "twice" USING BY REFERENCE N
           INVOKE A MNAME RETURNING N
           MOVE N TO E
           DISPLAY E
           INVOKE B "balance" RETURNING N
           MOVE N TO E
           DISPLAY E
           INVOKE A "made" RETURNING M
           DISPLAY M
           INVOKE Account "made" RETURNING M
           DISPLAY M
           INVOKE B "calls" RETURNING M
           DISPLAY M
           INVOKE A "copy" RETURNING C
           INVOKE C "deposit" USING N
           INVOKE C "balance" RETURNING N
           MOVE N TO E
           DISPLAY E
           INVOKE A "equal" USING C RETURNING SAME-ONE
           DISPLAY SAME-ONE
           INVOKE A "equal" USING A RETURNING SAME-ONE
           DISPLAY SAME-ONE
           INVOKE A "isClass" RETURNING SAME-ONE
           DISPLAY SAME-ONE
           INVOKE Account "IsClass" RETURNING SAME-ONE
           DISPLAY SAME-ONE
           INVOKE Account "initializeClass"
           INVOKE A "hash" RETURNING H
           DISPLAY H
           INVOKE A "class" RETURNING C
           INVOKE C "made" RETURNING M
           DISPLAY M
           INVOKE A "display"
           DISPLAY "."
           IF A = B DISPLAY "same" ELSE DISPLAY "other" END-IF
           SET B TO A
           IF A = B DISPLAY "same" ELSE DISPLAY "other" END-IF
           INVOKE A "finalize" RETURNING A
           IF A = NULL DISPLAY "null" END-IF
           INVOKE B "balance" RETURNING N
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 Calls PIC 9(4) VALUE 0.
       CLASS-OBJECT.
       OBJECT-STORAGE SECTION.
       01 Made PIC 9(4) VALUE 0.
       METHOD-ID. "new".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING L.
           INVOKE SUPER "new" RETURNING L
           ADD 1 TO Made
           EXIT METHOD.
       END METHOD "new".
       METHOD-ID. "made".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Made TO L
           EXIT METHOD.
       END METHOD "made".
       END CLASS-OBJECT.
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Balance PIC S9(7)V99 VALUE 0.
       METHOD-ID. "deposit".
       LINKAGE SECTION.
       01 L PIC S9(7)V99.
       PROCEDURE DIVISION USING L.
           ADD L TO Balance
           ADD 1 TO Calls
           EXIT METHOD.
       END METHOD "deposit".
       METHOD-ID. "balance".
       LINKAGE SECTION.
       01 L PIC S9(7)V99.
       PROCEDURE DIVISION RETURNING L.
           MOVE Balance TO L
           EXIT METHOD.
       END METHOD "balance".
       METHOD-ID. "twice".
       LINKAGE SECTION.
       01 L PIC S9(7)V99.
       PROCEDURE DIVISION USING L.
           INVOKE SELF "deposit" USING L
           INVOKE self "Deposit" USING L
           EXIT METHOD.
       END METHOD "twice".
       METHOD-ID. "made".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           INVOKE SELFCLASS "made" RETURNING L
           EXIT METHOD.
       END METHOD "made".
       METHOD-ID. "calls".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Calls TO L
           EXIT METHOD.
       END METHOD "calls".
       END OBJECT.
       END CLASS Account.
