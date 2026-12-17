       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: the iterator methods of the
      * collections of the class library in a compiled program, which
      * pass each element to the method of a Callback (opfwcl): "do"
      * (clcoll0k, clseqn0b), "doWithOutCopy" (clseqn0c, clbagg05,
      * clvalu07), "reverseDo" (clseqn0y, clvalu0g), "keysAndDatado"
      * (clseqn0n), "withDo" (clseqn12), "select" (clcoll11,
      * clseqn10, cldyar0t), "reject" (clcoll0w, clseqn0u, cldyar0k),
      * "collect" (clcoll0b, clseqn03, cldyar0b), "detect" (clcoll0h),
      * "findFirst" and "findLast" (clseqn0e, clseqn0f),
      * "removeAllSuchThat" (cldyar0m) and "quitIteration" (clcoll0v).
      * At the end "detect" finds no element and raises exception 12
      * of collectn.cbl of Personal COBOL 1.1.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Doer IS CLASS "doer"
           Callback IS CLASS "callback"
           CharacterArray IS CLASS "chararry"
           Array IS CLASS "array"
           OrderedCollection IS CLASS "ordrdcll"
           SortedCollection IS CLASS "srtdclln"
           Bag IS CLASS "bag"
           ValueSet IS CLASS "valueset"
           COBOLComp5 IS CLASS "comp5".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 M OBJECT REFERENCE.
       01 Q OBJECT REFERENCE.
       01 X OBJECT REFERENCE.
       01 E PIC S9(9) COMP-5.
       01 G PIC S9(9) COMP-5.
       01 K PIC S9(9) COMP-5.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 L PIC S9(9) COMP-5 VALUE 5.
       01 W PIC X(5).
       PROCEDURE DIVISION.
           INVOKE Doer "new" RETURNING O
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
           INVOKE Callback "new" USING O "show" RETURNING M
           INVOKE D "do" USING M
           INVOKE D "doWithOutCopy" USING M
           INVOKE D "reverseDo" USING M
           INVOKE Callback "new" USING O "pair" RETURNING M
           INVOKE D "keysAndDatado" USING M
           INVOKE Callback "new" USING O "big" RETURNING M
           INVOKE D "select" USING M RETURNING S
           PERFORM SHOW-S
           INVOKE D "reject" USING M RETURNING S
           PERFORM SHOW-S
           INVOKE D "detect" USING M RETURNING E
           DISPLAY E
           INVOKE D "findFirst" USING M RETURNING K
           DISPLAY K
           INVOKE D "findLast" USING M RETURNING K
           DISPLAY K
           INVOKE D "asArray" RETURNING T
           INVOKE T "select" USING M RETURNING S
           PERFORM SHOW-S
           INVOKE Callback "new" USING O "double" RETURNING M
           INVOKE D "collect" USING M RETURNING S
           PERFORM SHOW-S
           INVOKE SortedCollection "ofValues" USING COBOLComp5 N
               RETURNING B
           MOVE 7 TO E
           INVOKE B "add" USING E
           MOVE 5 TO E
           INVOKE B "add" USING E
           INVOKE B "collect" USING M RETURNING S
           MOVE 1 TO E
           INVOKE S "addFirst" USING E
           PERFORM SHOW-S
      * "quitIteration" without an iteration does nothing.
           INVOKE D "quitIteration"
           INVOKE Callback "new" USING O "stop" D RETURNING Q
           INVOKE D "do" USING Q
           INVOKE Callback "new" USING O "grow" D RETURNING Q
           INVOKE D "do" USING Q
           INVOKE D "size" RETURNING K
           DISPLAY K
           INVOKE Callback "new" USING O "big" RETURNING M
           INVOKE D "removeAllSuchThat" USING M
           SET S TO D
           PERFORM SHOW-S
           INVOKE Callback "new" USING O "show" RETURNING M
           INVOKE Bag "ofValues" USING COBOLComp5 N RETURNING B
           MOVE 5 TO E
           INVOKE B "add" USING E
           INVOKE B "add" USING E
           INVOKE B "doWithOutCopy" USING M
           INVOKE ValueSet "ofValues" USING COBOLComp5 N RETURNING B
           MOVE 3 TO E
           INVOKE B "add" USING E
           INVOKE B "reverseDo" USING M
      * Objects: "withDo" and "collect".
           INVOKE OrderedCollection "ofReferences" USING N RETURNING D
           MOVE "apple" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE D "add" USING X
           MOVE "pear" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE D "add" USING X
           INVOKE OrderedCollection "ofReferences" USING N RETURNING B
           MOVE "green" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE B "add" USING X
           MOVE "brown" TO W
           INVOKE CharacterArray "withLengthValue" USING L W
               RETURNING X
           INVOKE B "add" USING X
           INVOKE Callback "new" USING O "both" RETURNING M
           INVOKE D "withDo" USING B M
           INVOKE Callback "new" USING O "same" RETURNING M
           INVOKE B "collect" USING M RETURNING S
           MOVE 2 TO K
           INVOKE S "at" USING K RETURNING X
           INVOKE X "display"
           DISPLAY "."
           INVOKE Callback "new" USING O "huge" RETURNING M
           INVOKE B "detect" USING M RETURNING X
           STOP RUN.
       SHOW-S.
           INVOKE S "size" RETURNING G
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > G
               INVOKE S "at" USING K RETURNING E
               DISPLAY E
           END-PERFORM.
       END PROGRAM SHOP.
       CLASS-ID. Doer INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Doer IS CLASS "doer"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "show".
       LINKAGE SECTION.
       01 V PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING V.
           DISPLAY V
           EXIT METHOD.
       END METHOD "show".
       METHOD-ID. "big".
       LINKAGE SECTION.
       01 V PIC S9(9) COMP-5.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING V RETURNING R.
           IF V > 5 MOVE 1 TO R ELSE MOVE 0 TO R END-IF
           EXIT METHOD.
       END METHOD "big".
       METHOD-ID. "huge".
       LINKAGE SECTION.
       01 V OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING V RETURNING R.
           MOVE 0 TO R
           EXIT METHOD.
       END METHOD "huge".
       METHOD-ID. "double".
       LINKAGE SECTION.
       01 V PIC S9(9) COMP-5.
       01 R PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING V RETURNING R.
           COMPUTE R = V * 2
           EXIT METHOD.
       END METHOD "double".
       METHOD-ID. "pair".
       LINKAGE SECTION.
       01 I PIC S9(9) COMP-5.
       01 V PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING I V.
           DISPLAY I " " V
           EXIT METHOD.
       END METHOD "pair".
       METHOD-ID. "both".
       LINKAGE SECTION.
       01 X OBJECT REFERENCE.
       01 Y OBJECT REFERENCE.
       PROCEDURE DIVISION USING X Y.
           INVOKE X "display"
           DISPLAY "-" WITH NO ADVANCING
           INVOKE Y "display"
           DISPLAY "."
           EXIT METHOD.
       END METHOD "both".
       METHOD-ID. "same".
       LINKAGE SECTION.
       01 X OBJECT REFERENCE.
       01 Y OBJECT REFERENCE.
       PROCEDURE DIVISION USING X RETURNING Y.
           SET Y TO X
           EXIT METHOD.
       END METHOD "same".
       METHOD-ID. "stop".
       LINKAGE SECTION.
       01 C OBJECT REFERENCE.
       01 V PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING C V.
           DISPLAY V
           IF V = 7 INVOKE C "quitIteration" END-IF
           EXIT METHOD.
       END METHOD "stop".
       METHOD-ID. "grow".
       LINKAGE SECTION.
       01 C OBJECT REFERENCE.
       01 V PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING C V.
           INVOKE C "add" USING V
           EXIT METHOD.
       END METHOD "grow".
       END OBJECT.
       END CLASS Doer.
