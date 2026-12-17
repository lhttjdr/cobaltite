       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: SortedCollection of the class
      * library in a compiled program. "The default sort method of a
      * SortedCollection instance sends the "lessThanOrEqual"
      * message" to its elements, and the method of "setSortMethod"
      * gets two elements and gives back 1 if the first comes first,
      * 0 if not, in PIC X COMP-5 (opfwcl, rhclex05); "addNoSort",
      * then "reSort" (clsrtd03, clsrtd0a); "remove" and "first" as of
      * an OrderedCollection; intrinsic data in ascending order. Where
      * an element goes beside an equal one no page tells, so the run
      * ends.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Sorter IS CLASS "sorter"
           SortedCollection IS CLASS "srtdclln"
           COBOLComp5 IS CLASS "comp5".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 I PIC S9(9) COMP-5 VALUE 4.
       01 L PIC S9(9) COMP-5.
       01 N PIC S9(9) COMP-5.
       01 K PIC 9(4).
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
      * Equal elements.
           INVOKE SortedCollection "ofReferences" USING I RETURNING D
           MOVE 10 TO K PERFORM ADD-ONE
           MOVE 20 TO K PERFORM ADD-ONE
           MOVE 10 TO K PERFORM ADD-ONE
           STOP RUN.
       ADD-ONE.
           INVOKE Item "new" RETURNING A
           INVOKE A "setKey" USING K
           INVOKE D "add" USING A.
       ADD-NO-SORT.
           INVOKE Item "new" RETURNING A
           INVOKE A "setKey" USING K
           INVOKE D "addNoSort" USING A.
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
