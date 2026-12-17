       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: the methods of the sequenced
      * collections of the class library which look for elements, in
      * a compiled program: "firstIndexOf" and "lastIndexOf" between
      * two indices (clseqn0h, clseqn0p), "isat" (cldyar0i),
      * "firstIndexOfIdentity" and "isatIdentity" (clseqn0i,
      * clseqn0m), "indexOfSubCollection" (clseqn0q); those which
      * change them: "replaceAll" (clseqn0w), "addAllFirst"
      * (clordc03), "addSubCollectionLast" (clordc0b) and "atAllPut"
      * (clseqn01). "addSubCollectionFirst" with a Bag raises an
      * exception, which ends the run (clordc0a, 20.2.6).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Array IS CLASS "array"
           OrderedCollection IS CLASS "ordrdcll"
           Bag IS CLASS "bag"
           COBOLComp5 IS CLASS "comp5".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 E PIC S9(9) COMP-5.
       01 F PIC S9(9) COMP-5.
       01 G PIC S9(9) COMP-5.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 K PIC S9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 X PIC X(6) VALUE "banana".
       PROCEDURE DIVISION.
           INVOKE OrderedCollection "ofValues" USING COBOLComp5 N
               RETURNING D
           MOVE 5 TO E
           INVOKE D "add" USING E
           MOVE 7 TO E
           INVOKE D "add" USING E
           MOVE 5 TO E
           INVOKE D "add" USING E
           MOVE 9 TO E
           INVOKE D "add" USING E
           MOVE 5 TO E
           INVOKE D "add" USING E
           MOVE 2 TO F
           MOVE 5 TO G
           INVOKE D "firstIndexOf" USING E F G RETURNING K
           DISPLAY K
           MOVE 1 TO F
           MOVE 4 TO G
           INVOKE D "lastIndexOf" USING E F G RETURNING K
           DISPLAY K
           MOVE 7 TO E
           MOVE 2 TO F
           INVOKE D "isat" USING E F RETURNING R
           DISPLAY R
           MOVE 5 TO E
           MOVE 6 TO K
           MOVE 2 TO F
           MOVE 5 TO G
           INVOKE D "replaceAll" USING E K F G
           INVOKE OrderedCollection "ofValues" USING COBOLComp5 N
               RETURNING B
           MOVE 6 TO E
           INVOKE B "add" USING E
           MOVE 9 TO E
           INVOKE B "add" USING E
           MOVE 1 TO F
           INVOKE D "indexOfSubCollection" USING B F RETURNING K
           DISPLAY K
           INVOKE D "addAllFirst" USING B
           MOVE 2 TO F
           MOVE 2 TO G
           INVOKE D "addSubCollectionLast" USING B F G
           PERFORM SHOW-D
           MOVE 1 TO E
           INVOKE D "atAllPut" USING E
           PERFORM SHOW-D
      * Objects, by identity and by "equal" of CharacterArray.
           MOVE 6 TO F
           INVOKE CharacterArray "withLengthValue" USING F X
               RETURNING S
           INVOKE CharacterArray "withLengthValue" USING F X
               RETURNING T
           MOVE 2 TO F
           INVOKE Array "ofReferences" USING F RETURNING B
           MOVE 1 TO F
           INVOKE B "atPut" USING F S
           MOVE 2 TO F
           INVOKE B "atPut" USING F T
           MOVE 1 TO F
           MOVE 2 TO G
           INVOKE B "firstIndexOfIdentity" USING T F G RETURNING K
           DISPLAY K
           INVOKE B "firstIndexOf" USING T F G RETURNING K
           DISPLAY K
           INVOKE B "isatIdentity" USING S F RETURNING R
           DISPLAY R
           INVOKE Bag "ofReferences" USING N RETURNING B
           INVOKE D "addSubCollectionFirst" USING B F G
           DISPLAY "not reached"
           STOP RUN.
       SHOW-D.
           INVOKE D "size" RETURNING G
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > G
               INVOKE D "at" USING K RETURNING E
               DISPLAY E
           END-PERFORM.
