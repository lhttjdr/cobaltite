       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: SortedCollection of the class
      * library in a compiled program. "The default sort method of a
      * SortedCollection instance sends the "lessThanOrEqual"
      * message" to its elements, and the method of "setSortMethod"
      * gets two elements and gives back 1 if the first comes first,
      * 0 if not, in PIC X COMP-5 (opfwcl, rhclex05); "addNoSort",
      * then "reSort" (clsrtd03, clsrtd0a); "remove" and "first" as of
      * an OrderedCollection; intrinsic data in ascending order.
      * Where the pages are silent, srtdclln.cbl of Personal COBOL for
      * Windows 1.1: "add" puts an element after those which come
      * before it ("indexForInserting"), "addAll" (clsrtd02), "reSort"
      * and "setSortMethod" (clsrtd0c) sort all by its quicksort
      * ("sort"), so equal elements go where those put them.
      * "withAll" (clcoll14, clarrd03; collectn.cbl, arrayed.cbl) and
      * "withAllandSortMethod" (clsrtd0e); cobolpicx data and
      * CharacterArrays by "lessThanOrEqual" (clchar10, chararry.cbl).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Sorter IS CLASS "sorter"
           SortedCollection IS CLASS "srtdclln"
           OrderedCollection IS CLASS "ordrdcll"
           Array IS CLASS "array"
           Bag IS CLASS "bag"
           ValueSet IS CLASS "valueset"
           CharacterArray IS CLASS "chararry"
           COBOLComp5 IS CLASS "comp5"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 E OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 I PIC S9(9) COMP-5 VALUE 4.
       01 L PIC S9(9) COMP-5.
       01 N PIC S9(9) COMP-5.
       01 K PIC 9(4).
       01 T PIC X.
       01 C PIC X.
       01 W PIC X(5).
       PROCEDURE DIVISION.
      * By "lessThanOrEqual".
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           MOVE 30 TO K PERFORM ADD-ONE
           MOVE 10 TO K PERFORM ADD-ONE
           MOVE 40 TO K PERFORM ADD-ONE
           MOVE 20 TO K PERFORM ADD-ONE
           MOVE 50 TO K PERFORM ADD-ONE
           PERFORM SHOW-ALL
      * By the method "down" of a Sorter.
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           INVOKE Sorter "new" RETURNING S
           INVOKE D "setSortMethod" USING S "down"
           MOVE 30 TO K PERFORM ADD-ONE
           MOVE 10 TO K PERFORM ADD-ONE
           MOVE 40 TO K PERFORM ADD-ONE
           MOVE 20 TO K PERFORM ADD-ONE
           PERFORM SHOW-ALL
      * "copyWith" (clseqn08, cldyar0f): "copy", and "add" to the
      * copy, by the sort method of the collection (dynarray.cbl),
      * which keeps its own 4 elements.
           MOVE 25 TO K PERFORM MAKE-ONE
           INVOKE D "copyWith" USING A RETURNING E
           INVOKE D "size" RETURNING N
           DISPLAY N
           SET D TO E
           PERFORM SHOW-ALL
      * "addNoSort", then "reSort".
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           MOVE 30 TO K PERFORM ADD-NO-SORT
           MOVE 10 TO K PERFORM ADD-NO-SORT
           MOVE 20 TO K PERFORM ADD-NO-SORT
           INVOKE D "reSort"
           INVOKE D "remove" USING A
           INVOKE D "first" RETURNING A
           INVOKE A "show"
           PERFORM SHOW-ALL
      * Intrinsic data.
           INVOKE SortedCollection "ofValues" USING COBOLComp5 I
               RETURNING D
           MOVE 500 TO L
           INVOKE D "add" USING L
           MOVE 3 TO L
           INVOKE D "add" USING L
           MOVE 9 TO L
           INVOKE D "add" USING L
           PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3
               INVOKE D "at" USING N RETURNING L
               DISPLAY L
           END-PERFORM
      * Equal elements: "add" puts one after those equal to it, but by
      * "down" before them.
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           MOVE 10 TO K MOVE "a" TO T PERFORM ADD-ONE
           MOVE 20 TO K MOVE "b" TO T PERFORM ADD-ONE
           MOVE 10 TO K MOVE "c" TO T PERFORM ADD-ONE
           PERFORM TELL-ALL
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           INVOKE D "setSortMethod" USING S "down"
           MOVE 10 TO K MOVE "a" TO T PERFORM ADD-ONE
           MOVE 10 TO K MOVE "b" TO T PERFORM ADD-ONE
           PERFORM TELL-ALL
      * "reSort" swaps two equal elements at the end.
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           MOVE 20 TO K MOVE "a" TO T PERFORM ADD-NO-SORT
           MOVE 10 TO K MOVE "b" TO T PERFORM ADD-NO-SORT
           MOVE 20 TO K MOVE "c" TO T PERFORM ADD-NO-SORT
           INVOKE D "reSort"
           PERFORM TELL-ALL
      * "setSortMethod" sorts the elements there by the new method.
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           MOVE 30 TO K MOVE "d" TO T PERFORM ADD-ONE
           MOVE 10 TO K PERFORM ADD-ONE
           MOVE 20 TO K PERFORM ADD-ONE
           INVOKE D "setSortMethod" USING S "down"
           PERFORM TELL-ALL
      * "addAll" adds at the end, then sorts all.
           INVOKE OrderedCollection "ofReferences" USING I RETURNING O
           MOVE 30 TO K MOVE "y" TO T PERFORM MAKE-ONE
           INVOKE O "add" USING A
           MOVE 10 TO K MOVE "z" TO T PERFORM MAKE-ONE
           INVOKE O "add" USING A
           MOVE 20 TO K MOVE "w" TO T PERFORM MAKE-ONE
           INVOKE O "add" USING A
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           MOVE 10 TO K MOVE "x" TO T PERFORM ADD-ONE
           INVOKE D "addAll" USING O
           PERFORM TELL-ALL
      * "withAllandSortMethod" and "withAll".
           INVOKE SortedCollection "withAllandSortMethod" USING O S
               "down" RETURNING D
           PERFORM TELL-ALL
           INVOKE SortedCollection "withAll" USING O RETURNING D
           PERFORM TELL-ALL
           INVOKE OrderedCollection "withAll" USING D RETURNING E
           SET D TO E
           PERFORM TELL-ALL
           INVOKE Array "withAll" USING O RETURNING D
           PERFORM TELL-ALL
           INVOKE OrderedCollection "ofValues" USING COBOLComp5 I
               RETURNING O
           MOVE 5 TO L
           INVOKE O "add" USING L
           MOVE 7 TO L
           INVOKE O "add" USING L
           MOVE 5 TO L
           INVOKE O "add" USING L
           INVOKE Bag "withAll" USING O RETURNING D
           INVOKE D "size" RETURNING N
           DISPLAY N
           INVOKE ValueSet "withAll" USING O RETURNING D
           INVOKE D "size" RETURNING N
           DISPLAY N
      * Data of cobolpicx, by "lessThanOrEqualbyLengthValue".
           MOVE 1 TO L
           INVOKE SortedCollection "ofValues" USING cobolpicx L
               RETURNING D
           MOVE "b" TO C
           INVOKE D "add" USING C
           MOVE "a" TO C
           INVOKE D "add" USING C
           MOVE "b" TO C
           INVOKE D "add" USING C
           PERFORM VARYING N FROM 1 BY 1 UNTIL N > 3
               INVOKE D "at" USING N RETURNING C
               DISPLAY C
           END-PERFORM
      * CharacterArrays, by their "lessThanOrEqual".
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           MOVE 5 TO L
           MOVE "pear" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING A
           INVOKE D "add" USING A
           MOVE "apple" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING A
           INVOKE D "add" USING A
           MOVE "fig" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING A
           INVOKE D "add" USING A
           INVOKE D "reSort"
           INVOKE D "size" RETURNING N
           PERFORM VARYING L FROM 1 BY 1 UNTIL L > N
               INVOKE D "at" USING L RETURNING A
               INVOKE A "display"
               DISPLAY "|"
           END-PERFORM
           STOP RUN.
       MAKE-ONE.
           INVOKE Item "new" RETURNING A
           INVOKE A "setKey" USING K
           INVOKE A "setTag" USING T.
       ADD-ONE.
           PERFORM MAKE-ONE
           INVOKE D "add" USING A.
       ADD-NO-SORT.
           PERFORM MAKE-ONE
           INVOKE D "addNoSort" USING A.
       SHOW-ALL.
           INVOKE D "size" RETURNING N
           PERFORM VARYING L FROM 1 BY 1 UNTIL L > N
               INVOKE D "at" USING L RETURNING A
               INVOKE A "show"
           END-PERFORM.
       TELL-ALL.
           INVOKE D "size" RETURNING N
           PERFORM VARYING L FROM 1 BY 1 UNTIL L > N
               INVOKE D "at" USING L RETURNING A
               INVOKE A "tell"
           END-PERFORM
           DISPLAY "-".
       END PROGRAM SHOP.
       CLASS-ID. Item INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Key PIC 9(4) VALUE 0.
       01 Tag PIC X VALUE SPACE.
       METHOD-ID. "setKey".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION USING L.
           MOVE L TO Key
           EXIT METHOD.
       END METHOD "setKey".
       METHOD-ID. "setTag".
       LINKAGE SECTION.
       01 L PIC X.
       PROCEDURE DIVISION USING L.
           MOVE L TO Tag
           EXIT METHOD.
       END METHOD "setTag".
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
       METHOD-ID. "tell".
       PROCEDURE DIVISION.
           DISPLAY Key Tag
           EXIT METHOD.
       END METHOD "tell".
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
       END OBJECT.
       END CLASS Sorter.
