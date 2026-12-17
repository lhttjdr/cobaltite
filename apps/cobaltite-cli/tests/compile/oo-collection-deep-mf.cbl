       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: methods of Collection which
      * make a SortedCollection of the elements, copy them or destroy
      * them. "asSortedCollection" (clcoll07) of a Bag of Items, which
      * sorts by their "lessThanOrEqual", and sorts what is added
      * later; "asSortedCollectionWithSort" (clcoll13) by the method
      * "down" of a Sorter; "asDefaultSortedCollection" (clcoll10) of
      * an Array of intrinsic data. "deepCopy" (clcoll0g, cldyar0h) of
      * an OrderedCollection of CharacterArrays: fresh copies which are
      * equal; of a SortedCollection an OrderedCollection, its species
      * (clsrtd0d), to which "addFirst" adds. "deepFinalizeWithDepth"
      * (clcoll0m): with 1 the Items and the collection in it get
      * "finalize", not the Item in that collection; with 2 that Item
      * too. Then a message to the destroyed collection ends the run.
      * Also "copy" and "basicCopy" of a CharacterArray (clbase0d,
      * clbase03; "Copy" of chararry.cbl of Personal COBOL 1.1).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Sorter IS CLASS "sorter"
           CharacterArray IS CLASS "chararry"
           Array IS CLASS "array"
           OrderedCollection IS CLASS "ordrdcll"
           SortedCollection IS CLASS "srtdclln"
           Bag IS CLASS "bag"
           COBOLComp5 IS CLASS "comp5".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 X OBJECT REFERENCE.
       01 I PIC S9(9) COMP-5 VALUE 4.
       01 L PIC S9(9) COMP-5.
       01 N PIC S9(9) COMP-5.
       01 V PIC S9(9) COMP-5.
       01 H PIC 9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 K PIC 9(4).
       01 W PIC X(5).
       PROCEDURE DIVISION.
      * "asSortedCollection" of a Bag of Items.
           INVOKE Bag "ofReferences" USING I RETURNING C
           MOVE 30 TO K PERFORM NEW-ONE
           INVOKE C "add" USING A
           MOVE 10 TO K PERFORM NEW-ONE
           INVOKE C "add" USING A
           MOVE 20 TO K PERFORM NEW-ONE
           INVOKE C "add" USING A
           INVOKE C "asSortedCollection" RETURNING D
           PERFORM SHOW-ALL
           MOVE 15 TO K PERFORM NEW-ONE
           INVOKE D "add" USING A
           PERFORM SHOW-ALL
      * "asSortedCollectionWithSort" of an OrderedCollection.
           INVOKE OrderedCollection "ofReferences" USING I RETURNING C
           MOVE 30 TO K PERFORM NEW-ONE
           INVOKE C "add" USING A
           MOVE 10 TO K PERFORM NEW-ONE
           INVOKE C "add" USING A
           MOVE 40 TO K PERFORM NEW-ONE
           INVOKE C "add" USING A
           INVOKE Sorter "new" RETURNING S
           INVOKE C "asSortedCollectionWithSort" USING S "down"
               RETURNING D
           PERFORM SHOW-ALL
      * "asDefaultSortedCollection" of an Array of intrinsic data.
           MOVE 3 TO N
           INVOKE Array "ofValues" USING COBOLComp5 N RETURNING C
           MOVE 1 TO N
           MOVE 8 TO V
           INVOKE C "atPut" USING N V
           MOVE 2 TO N
           MOVE 2 TO V
           INVOKE C "atPut" USING N V
           MOVE 3 TO N
           MOVE 6 TO V
           INVOKE C "atPut" USING N V
           INVOKE C "asDefaultSortedCollection" RETURNING D
           PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3
               INVOKE D "at" USING N RETURNING V
               DISPLAY V
           END-PERFORM
      * "deepCopy" of an OrderedCollection of CharacterArrays.
           INVOKE OrderedCollection "ofReferences" USING I RETURNING C
           MOVE 5 TO L
           MOVE "apple" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE C "add" USING X
           MOVE "mango" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE C "add" USING X
           INVOKE C "deepCopy" RETURNING T
           INVOKE T "display"
           DISPLAY "."
           MOVE 2 TO N
           INVOKE T "at" USING N RETURNING A
           IF A = X DISPLAY "same" ELSE DISPLAY "fresh" END-IF
           INVOKE A "equal" USING X RETURNING R
           DISPLAY R
      * "copy" of a CharacterArray, which is "Copy" of chararry.cbl,
      * which invokes "basicCopy" of Base (clbase0d, clbase03): a
      * fresh one with the same characters.
           INVOKE X "copy" RETURNING A
           IF A = X DISPLAY "same" ELSE DISPLAY "fresh" END-IF
           INVOKE A "basicCopy" RETURNING T
           INVOKE T "display"
           DISPLAY "."
      * Of a SortedCollection, sorted by "longer" of the Sorter.
           INVOKE Bag "ofReferences" USING I RETURNING C
           MOVE 3 TO L
           MOVE "fig" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE C "add" USING X
           MOVE 5 TO L
           MOVE "apple" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE C "add" USING X
           MOVE 4 TO L
           MOVE "pear" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE C "add" USING X
           INVOKE C "asSortedCollectionWithSort" USING S "longer"
               RETURNING D
           INVOKE D "display"
           DISPLAY "."
           INVOKE D "deepCopy" RETURNING T
           MOVE "kiwi" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE T "addFirst" USING X
           INVOKE T "display"
           DISPLAY "."
      * "deepFinalizeWithDepth" with 1, then with 2.
           INVOKE OrderedCollection "ofReferences" USING I RETURNING C
           INVOKE OrderedCollection "ofReferences" USING I RETURNING T
           MOVE 1 TO K PERFORM NEW-ONE
           INVOKE C "add" USING A
           INVOKE C "add" USING T
           MOVE 2 TO K PERFORM NEW-ONE
           INVOKE T "add" USING A
           MOVE 1 TO H
           INVOKE C "deepFinalizeWithDepth" USING H RETURNING X
           IF X = NULL DISPLAY "null" END-IF
           INVOKE A "show"
           INVOKE OrderedCollection "ofReferences" USING I RETURNING C
           INVOKE OrderedCollection "ofReferences" USING I RETURNING T
           MOVE 3 TO K PERFORM NEW-ONE
           INVOKE C "add" USING A
           INVOKE C "add" USING T
           MOVE 4 TO K PERFORM NEW-ONE
           INVOKE T "add" USING A
           MOVE 5 TO K PERFORM NEW-ONE
           INVOKE T "add" USING A
           MOVE 2 TO H
           INVOKE C "deepFinalizeWithDepth" USING H RETURNING X
           IF X = NULL DISPLAY "null" END-IF
           INVOKE C "size" RETURNING N
           STOP RUN.
       NEW-ONE.
           INVOKE Item "new" RETURNING A
           INVOKE A "setKey" USING K.
       SHOW-ALL.
           INVOKE D "size" RETURNING N
           PERFORM VARYING L FROM 1 BY 1 UNTIL L > N
               INVOKE D "at" USING L RETURNING A
               INVOKE A "show"
           END-PERFORM.
       END PROGRAM SHOP.
       CLASS-ID. Item INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Key PIC 9(4) VALUE 0.
       METHOD-ID. "setKey".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION USING L.
           MOVE L TO Key
           EXIT METHOD.
       END METHOD "setKey".
       METHOD-ID. "key".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Key TO L
           EXIT METHOD.
       END METHOD "key".
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY Key
           EXIT METHOD.
       END METHOD "show".
       METHOD-ID. "lessThanOrEqual".
       LOCAL-STORAGE SECTION.
       01 K PIC 9(4).
       LINKAGE SECTION.
       01 O OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING O RETURNING R.
           INVOKE O "key" RETURNING K
           IF Key <= K MOVE 1 TO R ELSE MOVE 0 TO R END-IF
           EXIT METHOD.
       END METHOD "lessThanOrEqual".
       METHOD-ID. "finalize".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING L.
           DISPLAY "finalize " Key
           INVOKE SUPER "finalize" RETURNING L
           EXIT METHOD.
       END METHOD "finalize".
       END OBJECT.
       END CLASS Item.
       CLASS-ID. Sorter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Sorter IS CLASS "sorter"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "down".
       LOCAL-STORAGE SECTION.
       01 K1 PIC 9(4).
       01 K2 PIC 9(4).
       LINKAGE SECTION.
       01 E1 OBJECT REFERENCE.
       01 E2 OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING E1 E2 RETURNING R.
           INVOKE E1 "key" RETURNING K1
           INVOKE E2 "key" RETURNING K2
           IF K1 > K2 MOVE 1 TO R ELSE MOVE 0 TO R END-IF
           EXIT METHOD.
       END METHOD "down".
       METHOD-ID. "longer".
       LOCAL-STORAGE SECTION.
       01 N1 PIC S9(9) COMP-5.
       01 N2 PIC S9(9) COMP-5.
       LINKAGE SECTION.
       01 E1 OBJECT REFERENCE.
       01 E2 OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING E1 E2 RETURNING R.
           INVOKE E1 "size" RETURNING N1
           INVOKE E2 "size" RETURNING N2
           IF N1 > N2 MOVE 1 TO R ELSE MOVE 0 TO R END-IF
           EXIT METHOD.
       END METHOD "longer".
       END OBJECT.
       END CLASS Sorter.
