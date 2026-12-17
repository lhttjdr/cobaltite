       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: a Dictionary "ofAssociations"
      * in a compiled program, which stores instances of Association
      * (cldict0r, opfwcl): "add", which does not add the same one
      * twice (cldict01), "at" (cldict05), "atPut" (cldict07),
      * "associationAt" (cldict02), "includesAssociation" (cldict0p),
      * "removeAssociation" (cldict0y), "includesKey" (cldict0j),
      * "removeKey" (cldict0z), "size" and "isEmpty". "at" of a key
      * which it does not have raises an exception, which ends the
      * run (cldict05, 20.2.6).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Association IS CLASS "associtn"
           Dictionary IS CLASS "dictinry"
           COBOLComp5 IS CLASS "comp5"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 3.
       01 K PIC X(3).
       01 V PIC S9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE cobolpicx "newClass" USING N RETURNING T
           SET S TO COBOLComp5
           INVOKE Association "newClass" USING T S RETURNING C
           INVOKE Dictionary "ofAssociations" USING C N RETURNING D
           MOVE "abc" TO K
           MOVE 42 TO V
           INVOKE C "keyData" USING K V RETURNING A
           INVOKE D "add" USING A
           INVOKE D "add" USING A
           INVOKE D "size" RETURNING L
           DISPLAY L
           MOVE 7 TO V
           INVOKE A "setData" USING V
           MOVE 0 TO V
           INVOKE D "at" USING K RETURNING V
           DISPLAY V
           MOVE 9 TO V
           INVOKE D "atPut" USING K V
           MOVE 0 TO V
           INVOKE A "getData" RETURNING V
           DISPLAY V
           MOVE "xyz" TO K
           MOVE 5 TO V
           INVOKE D "atPut" USING K V
           INVOKE D "associationAt" USING K RETURNING B
           MOVE SPACES TO K
           INVOKE B "getkey" RETURNING K
           DISPLAY K
           INVOKE D "includesAssociation" USING A RETURNING R
           DISPLAY R
           INVOKE D "removeAssociation" USING A
           INVOKE D "includesAssociation" USING A RETURNING R
           DISPLAY R
           MOVE "abc" TO K
           INVOKE D "includesKey" USING K RETURNING R
           DISPLAY R
           MOVE "xyz" TO K
           INVOKE D "removeKey" USING K
           INVOKE D "isEmpty" RETURNING R
           DISPLAY R
           INVOKE D "at" USING K RETURNING V
           DISPLAY "not reached"
           STOP RUN.
