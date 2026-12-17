       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: the methods of Collection
      * which the collections inherit, in a compiled program:
      * "asBag", "asValueSet", "asArray", "asOrderedCollection"
      * (clcoll04, clcoll08, clcoll03, clcoll12), "indexOf"
      * (clcoll0q), "isCompatible" (clcoll0r), "isIndexed"
      * (clcoll0t), "addAll" and "removeAll" (clcoll02, clcoll0y),
      * "capacity" (clcoll09), "display" (clcoll0i),
      * "AsSeparatedString" (clcoll06), "copy" of a Bag (clbagg04),
      * "atNoGC" (cldyar05), "grow" of an Array (clseqn0j), and
      * "atAllPut" and "finalize" of a SortedCollection (clsrtd04,
      * clsrtd07). "remove"
      * of an Array raises an exception (clseqn0v), which ends the
      * run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Array IS CLASS "array"
           OrderedCollection IS CLASS "ordrdcll"
           SortedCollection IS CLASS "srtdclln"
           Bag IS CLASS "bag"
           COBOLComp5 IS CLASS "comp5".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 E PIC S9(9) COMP-5.
       01 F PIC S9(9) COMP-5.
       01 G PIC S9(9) COMP-5.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 K PIC S9(9) COMP-5.
       01 U PIC 9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 Y PIC 9 COMP-5.
       01 W PIC X(5).
       01 L PIC S9(9) COMP-5 VALUE 5.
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
           INVOKE D "asBag" RETURNING B
           MOVE 5 TO E
           INVOKE B "occurrencesOf" USING E RETURNING K
           DISPLAY K
           INVOKE B "copy" RETURNING T
           INVOKE T "capacity" RETURNING K
           DISPLAY K
           INVOKE D "asValueSet" RETURNING S
           INVOKE S "size" RETURNING K
           DISPLAY K
           INVOKE S "isIndexed" RETURNING Y
           DISPLAY Y
           INVOKE D "isCompatible" USING B RETURNING R
           DISPLAY R
           MOVE 9 TO E
           INVOKE D "indexOf" USING E RETURNING U
           DISPLAY U
           INVOKE D "asArray" RETURNING T
           INVOKE T "asOrderedCollection" RETURNING S
           INVOKE S "addAll" USING T
           INVOKE S "removeAll" USING D
           PERFORM SHOW-S
           MOVE 2 TO F
           INVOKE S "atNoGC" USING F RETURNING E
           DISPLAY E
           INVOKE T "grow"
           INVOKE T "capacity" RETURNING K
           DISPLAY K
           INVOKE OrderedCollection "ofReferences" USING N
               RETURNING S
           MOVE "alpha" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING C
           INVOKE S "add" USING C
           MOVE "beta" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING C
           INVOKE S "add" USING C
           INVOKE S "display"
           DISPLAY " "
           MOVE 1 TO F
           MOVE "+" TO W
           INVOKE CharacterArray "withLengthValue" USING F W
               RETURNING C
           INVOKE S "AsSeparatedString" USING C RETURNING B
           INVOKE B "display"
           DISPLAY " "
           INVOKE SortedCollection "ofValues" USING COBOLComp5 N
               RETURNING S
           MOVE 9 TO E
           INVOKE S "add" USING E
           MOVE 3 TO E
           INVOKE S "add" USING E
           MOVE 4 TO E
           INVOKE S "atAllPut" USING E
           PERFORM SHOW-S
           INVOKE S "finalize" RETURNING S
           INVOKE T "remove" USING E
           DISPLAY "not here"
           STOP RUN.
       SHOW-S.
           INVOKE S "size" RETURNING G
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > G
               INVOKE S "at" USING K RETURNING E
               DISPLAY E
           END-PERFORM.
