       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: the methods of the sequenced
      * collections which make a new collection of their species,
      * in a compiled program: "copyFromTo" (clseqn05, cldyar0c),
      * "copyReplace" (clseqn06, cldyar0d), "copyReplaceAll"
      * (clseqn07, cldyar0e), "copyWith" (clseqn08, cldyar0f),
      * "copyWithOut" (clseqn09, cldyar0g), "reverse" (clseqn0x,
      * cldyar0q), "insertAllAfter" (clseqn0l, clordc0c), "concat"
      * (clseqn04), "copyEmpty" and "copyEmptyWithSize" (clcoll0e,
      * clcoll0f), and "replaceSubCollection" (clseqn0z), of
      * objects and of values. Too few elements for
      * "replaceSubCollection" raise exception 4 of sequence.cbl of
      * Personal COBOL 1.1, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Array IS CLASS "array"
           OrderedCollection IS CLASS "ordrdcll"
           SortedCollection IS CLASS "srtdclln"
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
       01 W PIC X(5).
       01 L PIC S9(9) COMP-5 VALUE 5.
       PROCEDURE DIVISION.
           INVOKE OrderedCollection "ofReferences" USING N
               RETURNING D
           MOVE "alpha" TO W
           PERFORM ADD-W
           MOVE "beta" TO W
           PERFORM ADD-W
           MOVE "gamma" TO W
           PERFORM ADD-W
           MOVE "beta" TO W
           PERFORM ADD-W
           INVOKE D "reverse" RETURNING S
           PERFORM SHOW-S
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING C
           INVOKE D "copyWithOut" USING C RETURNING S
           PERFORM SHOW-S
           MOVE 2 TO N
           INVOKE Array "ofReferences" USING N RETURNING B
           MOVE 1 TO K
           INVOKE B "atPut" USING K C
           MOVE 2 TO K
           INVOKE B "atPut" USING K C
           INVOKE D "concat" USING B RETURNING S
           PERFORM SHOW-S
           MOVE 2 TO F
           MOVE 3 TO G
           INVOKE D "copyReplace" USING F G B RETURNING S
           PERFORM SHOW-S
           INVOKE OrderedCollection "ofValues" USING COBOLComp5 N
               RETURNING T
           MOVE 9 TO E
           INVOKE T "add" USING E
           MOVE 5 TO E
           INVOKE T "add" USING E
           MOVE 9 TO E
           INVOKE T "add" USING E
           MOVE 7 TO E
           INVOKE T "add" USING E
           MOVE 1 TO F
           INVOKE T "copyFromTo" USING F F RETURNING B
           INVOKE T "copyReplaceAll" USING B B RETURNING S
           PERFORM SHOW-VALUES
           MOVE 4 TO E
           INVOKE T "copyWith" USING E RETURNING S
           PERFORM SHOW-VALUES
           MOVE 2 TO F
           INVOKE T "insertAllAfter" USING F B RETURNING S
           PERFORM SHOW-VALUES
           INVOKE T "copyEmpty" RETURNING S
           INVOKE S "capacity" RETURNING K
           DISPLAY K
           MOVE 3 TO F
           INVOKE Array "ofValues" USING COBOLComp5 F RETURNING S
           MOVE 1 TO F
           MOVE 3 TO G
           MOVE 2 TO K
           INVOKE S "replaceSubCollection" USING F G T K
           PERFORM SHOW-VALUES
           MOVE 3 TO K
           INVOKE S "replaceSubCollection" USING F G T K
           DISPLAY "not here"
           STOP RUN.
       ADD-W.
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING C
           INVOKE D "add" USING C.
       SHOW-S.
           INVOKE S "size" RETURNING G
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > G
               INVOKE S "at" USING K RETURNING C
               INVOKE C "display"
           END-PERFORM
           DISPLAY " ".
       SHOW-VALUES.
           INVOKE S "size" RETURNING G
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > G
               INVOKE S "at" USING K RETURNING E
               DISPLAY E
           END-PERFORM.
