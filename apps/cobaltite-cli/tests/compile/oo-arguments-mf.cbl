       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: arguments BY VALUE, BY CONTENT
      * and BY REFERENCE, SELF as an argument, "doesNotUnderstand" of
      * the class, INITIALIZE of object references, and RETURNING
      * after a message which the class does not understand, which
      * ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 V PIC S9(9) COMP-5 VALUE 5.
       01 T PIC S9(9) COMP-5.
       01 X PIC X(3) VALUE "ok".
       01 M PIC X(10) VALUE "total".
       01 R PIC X COMP-5.
       01 G.
         05 GR OBJECT REFERENCE.
         05 GX PIC X(2) VALUE "gx".
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE A "add" USING BY VALUE V
           INVOKE A "add" USING BY VALUE V
           INVOKE A M RETURNING T
           DISPLAY T
           INVOKE A "spoil" USING BY CONTENT X
           DISPLAY X
           INVOKE A "spoil" USING X
           DISPLAY X
           INVOKE A "same" USING A RETURNING R
           DISPLAY R
           INVOKE A "what"
           INVOKE A "what" USING X
           SET B TO NIL
           IF B = NIL DISPLAY "nil" END-IF
           INVOKE A "equal" USING NIL RETURNING R
           DISPLAY R
           INITIALIZE G REPLACING OBJECT-REFERENCE BY A
           IF GR = A DISPLAY GX END-IF
           INITIALIZE G
           IF GR = NULL DISPLAY "[" GX "]" END-IF
           SET B TO A
           INITIALIZE B
           IF B = NULL DISPLAY "initialized" END-IF
           INVOKE A "what" RETURNING T
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Total PIC S9(9) COMP-5 VALUE 0.
       METHOD-ID. "add".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING BY VALUE L.
           ADD L TO Total
           EXIT METHOD.
       END METHOD "add".
       METHOD-ID. "spoil".
       LINKAGE SECTION.
       01 L PIC X(3).
       PROCEDURE DIVISION USING L.
           MOVE "bad" TO L
           EXIT METHOD.
       END METHOD "spoil".
       METHOD-ID. "total".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION RETURNING L.
           MOVE Total TO L
           EXIT METHOD.
       END METHOD "total".
       METHOD-ID. "same".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING L RETURNING R.
           INVOKE L "equal" USING SELF RETURNING R
           EXIT METHOD.
       END METHOD "same".
       METHOD-ID. "doesNotUnderstand".
       PROCEDURE DIVISION.
           DISPLAY "not understood"
           EXIT METHOD.
       END METHOD "doesNotUnderstand".
       END OBJECT.
       END CLASS Account.
