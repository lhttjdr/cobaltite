       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: the Dictionary family of the
      * class library in a compiled program. A Dictionary "ofValues"
      * of keys of three characters and data of COBOLComp5:
      * "occurrencesOf" (cldict0q), "includes" (cldict0i), "keyAtData"
      * (cldict0k), "atOrNil" of a key which it does not have, low-values
      * (cldict06, dictinry.cbl of Personal COBOL 1.1), "keys"
      * (cldict0l), "copy", "basicCopy", "deepCopy" (cldict0a, cldict08,
      * cldict0d), "copyEmptyWithSize" (cldict0b) and "grow" (cldict14).
      * An IdentityDictionary of "ofValuesAuto" (cldict0v), which
      * compares keys of intrinsic data by their bytes (idictnry.cbl).
      * A Dictionary "ofAssociations", which does not add another
      * association with the key of one which it holds (cldict01),
      * "includesAssociation", "removeAssociation" (cldict0p, cldict0y),
      * "associations" and "data" of one entry (cldict03, cldict0c),
      * "removeAllAssociations" (cldict10), "ofAssociationsAuto"
      * (cldict0s) and "deepFinalizeWithDepth" (cldict0g). The
      * SystemDictionary (clsyst01 to clsyst08), a SymbolTable (clsymb01,
      * clsymb02, clsymb04), CobolComp5Association (clcmpa00), and
      * "hash", "equalbyLengthValue", "lessThanbyLengthValue",
      * "GreaterThanbyLengthValue", "getValue", "setValue", "displayKey",
      * "displayData" and "asCharacterArray" of an Association (classn0j,
      * classn0a, classn0o, classn0i, classn0h, classn0s, classn08,
      * classn07, classn01). "remove" of a Dictionary raises an
      * exception, which ends the run (cldict0x).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Association IS CLASS "associtn"
           Dictionary IS CLASS "dictinry"
           IdentityDictionary IS CLASS "idictnry"
           CharacterArray IS CLASS "chararry"
           COBOLComp5 IS CLASS "comp5"
           cobolpicx IS CLASS "picx"
           SystemDictionary IS CLASS "systemd"
           SymbolTable IS CLASS "symbtab"
           CobolComp5Association IS CLASS "compasoc".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 E OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 P OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 3.
       01 I PIC S9(9) COMP-5 VALUE 1.
       01 K PIC X(3).
       01 V PIC S9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 W PIC 9(9) COMP-5 VALUE 1.
       01 X PIC X(6) VALUE "banana".
       01 Y PIC X(32).
       01 Z PIC X(33).
       01 G.
           03 GK PIC X(3).
           03 GV PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           INVOKE cobolpicx "newClass" USING N RETURNING T
           SET S TO COBOLComp5
           INVOKE Association "newClass" USING T S RETURNING C
           INVOKE Dictionary "ofValues" USING C N RETURNING D
           MOVE "abc" TO K
           MOVE 42 TO V
           INVOKE D "atPut" USING K V
           MOVE "xyz" TO K
           INVOKE D "atPut" USING K V
           MOVE "pqr" TO K
           MOVE 7 TO V
           INVOKE D "atPut" USING K V
           MOVE 42 TO V
           INVOKE D "occurrencesOf" USING V RETURNING L
           DISPLAY L
           INVOKE D "includes" USING V RETURNING R
           DISPLAY R
           MOVE 7 TO V
           MOVE SPACES TO K
           INVOKE D "keyAtData" USING V RETURNING K
           DISPLAY K
           MOVE "nop" TO K
           INVOKE D "atOrNil" USING K RETURNING V
           DISPLAY V
           INVOKE D "keys" RETURNING E
           INVOKE E "size" RETURNING L
           DISPLAY L
           MOVE "xyz" TO K
           INVOKE E "includes" USING K RETURNING R
           DISPLAY R
           INVOKE D "copy" RETURNING E
           INVOKE E "removeKey" USING K
           INVOKE E "size" RETURNING L
           DISPLAY L
           INVOKE D "basicCopy" RETURNING E
           INVOKE E "size" RETURNING L
           DISPLAY L
           INVOKE D "deepCopy" RETURNING E
           INVOKE E "at" USING K RETURNING V
           DISPLAY V
           INVOKE D "copyEmptyWithSize" USING N RETURNING E
           INVOKE E "isEmpty" RETURNING R
           DISPLAY R
           INVOKE D "grow"
           INVOKE D "size" RETURNING L
           DISPLAY L
           INVOKE IdentityDictionary "ofValuesAuto" USING T S N
               RETURNING E
           MOVE "abc" TO K
           MOVE 1 TO V
           INVOKE E "atPut" USING K V
           MOVE 2 TO V
           INVOKE E "atPut" USING K V
           INVOKE E "size" RETURNING L
           DISPLAY L
      * ofAssociations
           INVOKE Dictionary "ofAssociations" USING C N RETURNING D
           MOVE 42 TO V
           INVOKE C "keyData" USING K V RETURNING A
           INVOKE D "add" USING A
           MOVE 5 TO V
           INVOKE C "keyData" USING K V RETURNING B
           INVOKE D "add" USING B
           INVOKE D "size" RETURNING L
           DISPLAY L
           INVOKE D "at" USING K RETURNING V
           DISPLAY V
           INVOKE D "includesAssociation" USING B RETURNING R
           DISPLAY R
           INVOKE D "associations" RETURNING O
           INVOKE O "at" USING I RETURNING P
           IF P = A DISPLAY "held" END-IF
           INVOKE D "data" RETURNING O
           INVOKE O "at" USING I RETURNING V
           DISPLAY V
           INVOKE D "deepCopy" RETURNING E
           INVOKE E "associationAt" USING K RETURNING P
           IF P NOT = A DISPLAY "copied" END-IF
           INVOKE Dictionary "ofAssociationsAuto" USING T S N
               RETURNING E
           INVOKE E "add" USING B
           INVOKE D "removeAllAssociations" USING E
           INVOKE D "isEmpty" RETURNING R
           DISPLAY R
           INVOKE E "removeAssociation" USING A
           INVOKE E "add" USING A
           INVOKE E "deepFinalizeWithDepth" USING W RETURNING P
           IF P = NULL DISPLAY "gone" END-IF
      * SystemDictionary and SymbolTable
           MOVE "alpha" TO Y
           INVOKE SystemDictionary "atPut" USING Y D
           MOVE "alpha" TO Z
           MOVE X"00" TO Z(6:1)
           INVOKE SystemDictionary "atz" USING Z RETURNING P
           IF P = D DISPLAY "atz" END-IF
           INVOKE SystemDictionary "removeKeyz" USING Z
           INVOKE SystemDictionary "at" USING Y RETURNING P
           IF P = NULL DISPLAY "removeKeyz" END-IF
           INVOKE SymbolTable "new" RETURNING E
           MOVE LOW-VALUES TO Y
           MOVE "abc" TO Y(1:3)
           INVOKE E "atPut" USING Y D
           MOVE "abcdef" TO Y
           MOVE X"00" TO Y(4:1)
           INVOKE E "atOrNil" USING Y RETURNING P
           IF P = D DISPLAY "symbol" END-IF
           MOVE 9 TO V
           INVOKE CobolComp5Association "key" USING V RETURNING A
           MOVE 0 TO V
           INVOKE A "getkey" RETURNING V
           DISPLAY V
      * Association
           MOVE "abc" TO K
           MOVE 42 TO V
           INVOKE C "keyData" USING K V RETURNING A
           INVOKE A "hash" RETURNING L
           DISPLAY L
           MOVE 3 TO W
           INVOKE A "equalbyLengthValue" USING W K RETURNING R
           DISPLAY R
           MOVE "abd" TO K
           INVOKE A "lessThanbyLengthValue" USING W K RETURNING R
           DISPLAY R
           INVOKE A "GreaterThanbyLengthValue" USING W K RETURNING R
           DISPLAY R
           INVOKE A "getValue" RETURNING G
           DISPLAY GK " " GV
           MOVE "xyz" TO GK
           MOVE 5 TO GV
           INVOKE A "setValue" USING G
           INVOKE A "displayKey"
           DISPLAY "|"
           INVOKE Association "key" USING D RETURNING B
           INVOKE B "displayData"
           DISPLAY "|"
           INVOKE Association "newClass" USING S S RETURNING E
           MOVE 12 TO L
           MOVE 5 TO V
           INVOKE E "keyData" USING L V RETURNING B
           INVOKE B "asCharacterArray" RETURNING P
           INVOKE P "display"
           DISPLAY "|"
           INVOKE D "remove" USING V
           DISPLAY "not reached"
           STOP RUN.
