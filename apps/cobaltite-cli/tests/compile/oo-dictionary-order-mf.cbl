       IDENTIFICATION DIVISION.
       PROGRAM-ID. DICTORDER.
      * Native OO COBOL of Micro Focus: what depends on the order of
      * the entries of a Dictionary, which no page tells, as a
      * Dictionary is a ValueSet, which "stores non-ordered elements"
      * (cldict00, clvalu00), executed where that order cannot be
      * seen: "display" (clcoll0i) and "displayKeysAndData" (clcoll0j)
      * of one entry, and of two entries of the same data "do",
      * "doWithOutCopy" (cldict0e, cldict0f), "select" and "reject"
      * which keep all or none (cldict11, cldict0w), "data" (cldict0c)
      * and "display", as collectn.cbl and dictinry.cbl of Personal
      * COBOL 1.1 do them.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Doer IS CLASS "doer"
           Callback IS CLASS "callback"
           Association IS CLASS "associtn"
           Dictionary IS CLASS "dictinry"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 E OBJECT REFERENCE.
       01 F OBJECT REFERENCE.
       01 M OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 3.
       01 L PIC S9(9) COMP-5.
       01 I PIC S9(9) COMP-5 VALUE 2.
       01 K PIC X(3).
       01 V PIC X(3).
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE Doer "new" RETURNING O
           INVOKE cobolpicx "newClass" USING N RETURNING T
           INVOKE Association "newClass" USING T T RETURNING C
           INVOKE Dictionary "ofValues" USING C N RETURNING D
           MOVE "abc" TO K
           MOVE "one" TO V
           INVOKE D "atPut" USING K V
           INVOKE D "display"
           DISPLAY "|"
           INVOKE D "displayKeysAndData"
           DISPLAY "|"
           MOVE "xyz" TO K
           INVOKE D "atPut" USING K V
           INVOKE Callback "new" USING O "show" RETURNING M
           INVOKE D "do" USING M
           INVOKE D "doWithOutCopy" USING M
           INVOKE Callback "new" USING O "yes" RETURNING M
           INVOKE D "select" USING M RETURNING F
           INVOKE F "size" RETURNING L
           DISPLAY L
           INVOKE D "reject" USING M RETURNING F
           INVOKE F "isEmpty" RETURNING R
           DISPLAY R
           INVOKE D "data" RETURNING E
           INVOKE E "size" RETURNING L
           DISPLAY L
           INVOKE E "at" USING I RETURNING V
           DISPLAY V
           INVOKE D "display"
           DISPLAY "|"
           STOP RUN.
       END PROGRAM DICTORDER.
       CLASS-ID. Doer INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Doer IS CLASS "doer"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Seen PIC 9 VALUE 0.
       METHOD-ID. "show".
       LINKAGE SECTION.
       01 V PIC X(3).
       PROCEDURE DIVISION USING V.
           DISPLAY V
           EXIT METHOD.
       END METHOD "show".
       METHOD-ID. "yes".
       LINKAGE SECTION.
       01 V PIC X(3).
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING V RETURNING R.
           MOVE 1 TO R
           EXIT METHOD.
       END METHOD "yes".
      * 1 for the first entry only: which one that is depends on the
      * order of the entries.
       METHOD-ID. "once".
       LINKAGE SECTION.
       01 V PIC X(3).
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING V RETURNING R.
           IF Seen = 0
               MOVE 1 TO R
               MOVE 1 TO Seen
           ELSE
               MOVE 0 TO R
           END-IF
           EXIT METHOD.
       END METHOD "once".
       END OBJECT.
       END CLASS Doer.
