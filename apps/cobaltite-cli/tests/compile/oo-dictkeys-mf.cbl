       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: keys of a Dictionary with an
      * "equal" and a "hash" written in COBOL, which the class library
      * sends as dictinry.cbl of Personal COBOL for Windows 1.1 does,
      * where the pages do not tell: "hash" (clbase0x) of the key,
      * whose remainder by the capacity (cldict0u) is the place where
      * "findKey" starts, and "equal" (clbase0t) to the key in each
      * place until one says true or a place is empty; "atPut"
      * (cldict07) grows it first, and adds the entries again; "at"
      * (cldict05), "removeKey" (cldict0z), "includesKey" (cldict0j);
      * of one "ofAssociations" (cldict0r) "add" (cldict01), "grow"
      * (cldict14), "includesAssociation" (cldict0p), "associationAt"
      * (cldict02) and "removeAssociation" (cldict0y). An
      * IdentityDictionary sends neither (clidic00). A "hash" of -1
      * would be looked for before the table, so the run ends.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Association IS CLASS "associtn"
           Dictionary IS CLASS "dictinry"
           IdentityDictionary IS CLASS "idictnry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 P OBJECT REFERENCE.
       01 K1 OBJECT REFERENCE.
       01 K2 OBJECT REFERENCE.
       01 K3 OBJECT REFERENCE.
       01 K4 OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 3.
       01 V PIC S9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE Item "new" RETURNING K1
           MOVE 1 TO V
           INVOKE K1 "setNumber" USING V
           INVOKE Item "new" RETURNING K3
           INVOKE K3 "setNumber" USING V
           INVOKE Item "new" RETURNING K4
           MOVE 17 TO V
           INVOKE K4 "setNumber" USING V
           INVOKE Item "new" RETURNING K2
           MOVE 4 TO V
           INVOKE K2 "setNumber" USING V
      * "ofValues".
           INVOKE Dictionary "ofValues" USING Association N
               RETURNING D
           INVOKE D "atPut" USING K1 K1
           INVOKE D "atPut" USING K4 K4
           INVOKE D "atPut" USING K2 K2
           INVOKE D "at" USING K3 RETURNING P
           IF P = K1 DISPLAY "K1" END-IF
           INVOKE D "removeKey" USING K1
           INVOKE D "includesKey" USING K4 RETURNING R
           DISPLAY R
           INVOKE D "size" RETURNING L
           DISPLAY L
      * "ofAssociations".
           INVOKE Dictionary "ofAssociations" USING Association N
               RETURNING D
           INVOKE Association "key" USING K1 RETURNING A
           INVOKE D "add" USING A
           INVOKE Association "key" USING K4 RETURNING B
           INVOKE D "add" USING B
           INVOKE D "grow"
           INVOKE D "includesAssociation" USING A RETURNING R
           DISPLAY R
           INVOKE D "associationAt" USING K3 RETURNING P
           IF P = A DISPLAY "A" END-IF
           INVOKE D "removeAssociation" USING B
           INVOKE D "size" RETURNING L
           DISPLAY L
      * An IdentityDictionary.
           INVOKE IdentityDictionary "ofValues" USING Association N
               RETURNING D
           INVOKE D "atPut" USING K1 K1
           INVOKE D "includesKey" USING K3 RETURNING R
           DISPLAY R
      * A "hash" of -1.
           INVOKE Dictionary "ofValues" USING Association N
               RETURNING D
           MOVE -1 TO V
           INVOKE K1 "setNumber" USING V
           INVOKE D "atPut" USING K1 K1
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Item INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Num PIC S9(9) COMP-5 VALUE 0.
       01 Shown PIC 99.
       01 Other PIC 99.
       METHOD-ID. "setNumber".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING L.
           MOVE L TO Num
           EXIT METHOD.
       END METHOD "setNumber".
       METHOD-ID. "number".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION RETURNING L.
           MOVE Num TO L
           EXIT METHOD.
       END METHOD "number".
       METHOD-ID. "hash".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION RETURNING L.
           MOVE Num TO Shown
           DISPLAY "hash " Shown
           MOVE Num TO L
           EXIT METHOD.
       END METHOD "hash".
       METHOD-ID. "equal".
       LOCAL-STORAGE SECTION.
       01 T PIC S9(9) COMP-5.
       LINKAGE SECTION.
       01 O OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING O RETURNING R.
           INVOKE O "number" RETURNING T
           MOVE Num TO Shown
           MOVE T TO Other
           DISPLAY "equal " Shown " " Other
           IF T = Num MOVE 1 TO R ELSE MOVE 0 TO R END-IF
           EXIT METHOD.
       END METHOD "equal".
       END OBJECT.
       END CLASS Item.
