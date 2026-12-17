       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: instances of Association and
      * of a clone of it in a compiled program: "keyData" and "key"
      * (classn0l, classn0k), "getkey", "getData" and "setData"
      * (classn0e, classn0b, classn0q), "keySize", "getDataSize",
      * "keyType" and "baseClass" (classn0m, classn0c, classn0n,
      * classn02). "getkeySize" of Association, whose key is an
      * object, is not executed, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Association IS CLASS "associtn"
           CharacterArray IS CLASS "chararry"
           COBOLComp5 IS CLASS "comp5"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 P OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 3.
       01 K PIC X(3).
       01 V PIC S9(9) COMP-5.
       01 W PIC 9(9) COMP-5.
       01 X PIC X(6) VALUE "banana".
       PROCEDURE DIVISION.
           INVOKE cobolpicx "newClass" USING N RETURNING T
           SET S TO COBOLComp5
           INVOKE Association "newClass" USING T S RETURNING C
           MOVE "abc" TO K
           MOVE 42 TO V
           INVOKE C "keyData" USING K V RETURNING A
           MOVE SPACES TO K
           INVOKE A "getkey" RETURNING K
           DISPLAY K
           MOVE 7 TO V
           INVOKE A "setData" USING V
           MOVE 0 TO V
           INVOKE A "getData" RETURNING V
           DISPLAY V
           INVOKE A "keySize" RETURNING W
           DISPLAY W
           INVOKE C "getDataSize" RETURNING W
           DISPLAY W
           INVOKE A "keyType" RETURNING P
           IF P = T
               DISPLAY "clone"
           END-IF
           INVOKE C "baseClass" RETURNING P
           SET S TO Association
           IF P = S
               DISPLAY "base"
           END-IF
           INVOKE C "key" USING K RETURNING A
           INVOKE A "getData" RETURNING V
           DISPLAY V
           INVOKE CharacterArray "withLengthValue" USING N X
               RETURNING S
           INVOKE Association "key" USING S RETURNING A
           INVOKE A "getkey" RETURNING P
           INVOKE P "display"
           DISPLAY "."
           INVOKE A "getData" RETURNING P
           IF P = NULL
               DISPLAY "null"
           END-IF
           INVOKE Association "getkeySize" RETURNING W
           DISPLAY "not reached"
           STOP RUN.
