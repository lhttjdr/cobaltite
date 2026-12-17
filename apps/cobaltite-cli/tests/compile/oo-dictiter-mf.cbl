       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: the iterator methods of a
      * Dictionary of one entry in a compiled program: "do" and
      * "doWithOutCopy" pass the data (cldict0e, cldict0f), "keysdo"
      * the key (cldict0n), "keysAndDatado" the key and the data
      * (cldict0m), "select" and "reject" give back a new dictionary
      * (cldict11, cldict0w), "associationsDo" and
      * "associationsDoWithOutCopy" pass the associations of one
      * "ofAssociations" (cldict04, cldict12), as dictinry.cbl of
      * Personal COBOL 1.1 does. At the end "do" of a dictionary of
      * two entries of other data is refused, as a Dictionary is a
      * ValueSet, which "stores non-ordered elements" (cldict00,
      * clvalu00), and the order of the data could be seen.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Doer IS CLASS "doer"
           Callback IS CLASS "callback"
           Association IS CLASS "associtn"
           Dictionary IS CLASS "dictinry"
           COBOLComp5 IS CLASS "comp5"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 E OBJECT REFERENCE.
       01 F OBJECT REFERENCE.
       01 M OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 P OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 3.
       01 K PIC X(3).
       01 V PIC S9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE Doer "new" RETURNING O
           INVOKE cobolpicx "newClass" USING N RETURNING T
           SET S TO COBOLComp5
           INVOKE Association "newClass" USING T S RETURNING C
           INVOKE Dictionary "ofValues" USING C N RETURNING D
           MOVE "abc" TO K
           MOVE 42 TO V
           INVOKE D "atPut" USING K V
           INVOKE C "keyData" USING K V RETURNING A
           INVOKE Callback "new" USING O "show" RETURNING M
           INVOKE D "do" USING M
           INVOKE D "doWithOutCopy" USING M
           INVOKE Callback "new" USING O "name" RETURNING M
           INVOKE D "keysdo" USING M
           INVOKE Callback "new" USING O "pair" RETURNING M
           INVOKE D "keysAndDatado" USING M
           INVOKE Callback "new" USING O "big" RETURNING M
           INVOKE D "select" USING M RETURNING F
           INVOKE F "size" RETURNING L
           DISPLAY L
           INVOKE F "at" USING K RETURNING V
           DISPLAY V
           INVOKE D "reject" USING M RETURNING F
           INVOKE F "isEmpty" RETURNING R
           DISPLAY R
           INVOKE Dictionary "ofAssociations" USING C N RETURNING E
           INVOKE E "add" USING A
           INVOKE Callback "new" USING O "held" RETURNING M
           INVOKE E "associationsDo" USING M
           INVOKE E "associationsDoWithOutCopy" USING M
           INVOKE Callback "new" USING O "big" RETURNING M
           INVOKE E "select" USING M RETURNING F
           INVOKE F "associationAt" USING K RETURNING P
           IF P = A DISPLAY "same" END-IF
           MOVE "xyz" TO K
           MOVE 7 TO V
           INVOKE D "atPut" USING K V
           INVOKE Callback "new" USING O "show" RETURNING M
           INVOKE D "do" USING M
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Doer INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Doer IS CLASS "doer"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "show".
       LINKAGE SECTION.
       01 V PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING V.
           DISPLAY V
           EXIT METHOD.
       END METHOD "show".
       METHOD-ID. "name".
       LINKAGE SECTION.
       01 K PIC X(3).
       PROCEDURE DIVISION USING K.
           DISPLAY K
           EXIT METHOD.
       END METHOD "name".
       METHOD-ID. "pair".
       LINKAGE SECTION.
       01 K PIC X(3).
       01 V PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING K V.
           DISPLAY K " " V
           EXIT METHOD.
       END METHOD "pair".
       METHOD-ID. "big".
       LINKAGE SECTION.
       01 V PIC S9(9) COMP-5.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING V RETURNING R.
           IF V > 5 MOVE 1 TO R ELSE MOVE 0 TO R END-IF
           EXIT METHOD.
       END METHOD "big".
       METHOD-ID. "held".
       LOCAL-STORAGE SECTION.
       01 K PIC X(3).
       LINKAGE SECTION.
       01 A OBJECT REFERENCE.
       PROCEDURE DIVISION USING A.
           INVOKE A "getkey" RETURNING K
           DISPLAY K
           EXIT METHOD.
       END METHOD "held".
       END OBJECT.
       END CLASS Doer.
