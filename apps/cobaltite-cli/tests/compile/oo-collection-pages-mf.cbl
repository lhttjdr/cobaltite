       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: methods of the collections of
      * the class library, each with its page of Server Express 4.0
      * SP2. Of an OrderedCollection "addAfter" and "addBefore"
      * (clordc01, clordc05), "addAfterIndex" (clordc02), "before"
      * (cldyar07), "isatIdentity" (cldyar0j), "removeAtIndex"
      * (cldyar0n), "removeLast" (cldyar0p), "includes" and
      * "occurrencesOf" of Collection (clcoll0p, clcoll0u) and "clear"
      * (cldyar09); "growTo" of an Array (clseqn0k); "addAll" of a
      * SortedCollection, which sorts (clsrtd02); "asIdentitySet"
      * (clcoll05); "hash" of a ValueSet, its size (clcoll0o);
      * "privatenew" (clvalu0e) and "ofReferences" (clvalu0c, clseqn0s);
      * and "finalize" of a Bag (clbagg06), after which a message to it
      * ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Array IS CLASS "array"
           OrderedCollection IS CLASS "ordrdcll"
           SortedCollection IS CLASS "srtdclln"
           Bag IS CLASS "bag"
           ValueSet IS CLASS "valueset"
           COBOLComp5 IS CLASS "comp5".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 U OBJECT REFERENCE.
       01 X OBJECT REFERENCE.
       01 E PIC S9(9) COMP-5.
       01 F PIC S9(9) COMP-5.
       01 G PIC S9(9) COMP-5.
       01 K PIC S9(9) COMP-5.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 L PIC S9(9) COMP-5 VALUE 5.
       01 R PIC 99 COMP-5.
       01 W PIC X(5).
       PROCEDURE DIVISION.
           INVOKE OrderedCollection "ofValues" USING COBOLComp5 N
               RETURNING D
           MOVE 5 TO E
           INVOKE D "add" USING E
           MOVE 9 TO E
           INVOKE D "add" USING E
           MOVE 7 TO E
           MOVE 5 TO F
           INVOKE D "addAfter" USING E F
           MOVE 6 TO E
           MOVE 9 TO F
           INVOKE D "addBefore" USING E F
           MOVE 8 TO E
           MOVE 1 TO F
           INVOKE D "addAfterIndex" USING E F
           PERFORM SHOW-D
           MOVE 9 TO E
           INVOKE D "before" USING E RETURNING K
           DISPLAY K
           MOVE 3 TO F
           INVOKE D "removeAtIndex" USING F RETURNING K
           DISPLAY K
           MOVE 1 TO F
           INVOKE D "removeLast" USING F
           PERFORM SHOW-D
           MOVE 6 TO E
           INVOKE D "includes" USING E RETURNING R
           DISPLAY R
           INVOKE D "occurrencesOf" USING E RETURNING K
           DISPLAY K
           INVOKE D "clear"
           INVOKE D "size" RETURNING K
           DISPLAY K
           INVOKE D "capacity" RETURNING K
           DISPLAY K
      * By identity: the same CharacterArray, and an equal one.
           INVOKE OrderedCollection "ofReferences" USING N RETURNING D
           MOVE "apple" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING S
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING T
           INVOKE D "add" USING S
           INVOKE D "add" USING S
           MOVE 1 TO F
           INVOKE D "isatIdentity" USING S F RETURNING R
           DISPLAY R
           INVOKE D "isatIdentity" USING T F RETURNING R
           DISPLAY R
           INVOKE D "add" USING T
           INVOKE D "asIdentitySet" RETURNING U
           INVOKE U "size" RETURNING K
           DISPLAY K
           INVOKE U "hash" RETURNING K
           DISPLAY K
      * "growTo" of an Array.
           INVOKE Array "ofValues" USING COBOLComp5 N RETURNING X
           MOVE 3 TO F
           INVOKE X "growTo" USING F
           INVOKE X "capacity" RETURNING K
           DISPLAY K
      * "addAll" of a SortedCollection.
           INVOKE SortedCollection "ofValues" USING COBOLComp5 N
               RETURNING S
           MOVE 4 TO E
           INVOKE S "add" USING E
           INVOKE OrderedCollection "ofValues" USING COBOLComp5 N
               RETURNING T
           MOVE 9 TO E
           INVOKE T "add" USING E
           MOVE 1 TO E
           INVOKE T "add" USING E
           MOVE 5 TO E
           INVOKE T "add" USING E
           INVOKE S "addAll" USING T
           SET D TO S
           PERFORM SHOW-D
      * "privatenew" of ValueSet (clvalu0e), as "ofValues" sends it
      * (valueset.cbl), and "ofReferences" of ValueSet (clvalu0c) and
      * of OrderedCollection (clseqn0s).
           MOVE 4 TO F
           INVOKE ValueSet "privatenew" USING N COBOLComp5 F
               RETURNING U
           MOVE 7 TO E
           INVOKE U "add" USING E
           INVOKE U "add" USING E
           INVOKE U "size" RETURNING K
           DISPLAY K
           INVOKE ValueSet "ofReferences" USING N RETURNING U
           INVOKE U "size" RETURNING K
           DISPLAY K
           INVOKE OrderedCollection "ofReferences" USING N RETURNING T
           INVOKE T "size" RETURNING K
           DISPLAY K
           INVOKE Bag "ofValues" USING COBOLComp5 N RETURNING B
           INVOKE B "finalize" RETURNING B
           IF B = NULL DISPLAY "null" END-IF
           INVOKE Bag "ofValues" USING COBOLComp5 N RETURNING B
           SET U TO B
           INVOKE B "finalize" RETURNING B
           INVOKE U "size" RETURNING K
           STOP RUN.
       SHOW-D.
           INVOKE D "size" RETURNING G
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > G
               INVOKE D "at" USING K RETURNING E
               DISPLAY E
           END-PERFORM.
       END PROGRAM SHOP.
