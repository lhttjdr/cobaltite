       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: a collection "sends one object
      * the "equal" message, passing it the other as a parameter" (OO
      * Programming with Object COBOL 7.1), "equal" of the class of
      * the object (clbase0t), as "isat" of collectn.cbl and
      * dynarray.cbl of Personal COBOL for Windows 1.1 sends it to the
      * element which it holds, with the one which it is given, as
      * many times and in the order of the source: "includes"
      * (clcoll0p) until one is true, "occurrencesOf" (clseqn0r) to
      * each, "lastIndexOf" (clseqn0p) backwards, "remove" (cldyar0l)
      * from the first; of an Array (clarry00) the same; and an
      * Association whose key is an object (associtn.cbl); and a
      * ValueSet and a Bag, which hash (clvalu00, clbagg00).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Association IS CLASS "associtn"
           OrderedCollection IS CLASS "ordrdcll"
           Array IS CLASS "array"
           Bag IS CLASS "bag"
           ValueSet IS CLASS "valueset".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 K1 OBJECT REFERENCE.
       01 K2 OBJECT REFERENCE.
       01 K3 OBJECT REFERENCE.
       01 K4 OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 3.
       01 V PIC S9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 W PIC 99.
       PROCEDURE DIVISION.
           INVOKE Item "new" RETURNING K1
           MOVE 1 TO V
           INVOKE K1 "setNumber" USING V
           INVOKE Item "new" RETURNING K3
           INVOKE K3 "setNumber" USING V
           INVOKE Item "new" RETURNING K4
           MOVE 17 TO V
           INVOKE K4 "setNumber" USING V
           INVOKE Item "new" RETURNING K2
           MOVE 4 TO V
           INVOKE K2 "setNumber" USING V
      * An OrderedCollection.
           INVOKE OrderedCollection "ofReferences" USING N
               RETURNING S
           INVOKE S "add" USING K4
           INVOKE S "add" USING K1
           INVOKE S "add" USING K2
           INVOKE S "includes" USING K3 RETURNING R
           DISPLAY R
           INVOKE S "occurrencesOf" USING K3 RETURNING V
           MOVE V TO W
           DISPLAY W
           MOVE 1 TO V
           MOVE 3 TO L
           INVOKE S "lastIndexOf" USING K3 V L RETURNING V
           MOVE V TO W
           DISPLAY W
           INVOKE S "remove" USING K3
           INVOKE S "size" RETURNING V
           MOVE V TO W
           DISPLAY W
           INVOKE S "includes" USING K3 RETURNING R
           DISPLAY R
      * An Array.
           INVOKE Array "ofReferences" USING N RETURNING S
           MOVE 1 TO V
           INVOKE S "atPut" USING V K2
           MOVE 2 TO V
           INVOKE S "atPut" USING V K3
           MOVE 3 TO V
           INVOKE S "atPut" USING V K4
           INVOKE S "includes" USING K1 RETURNING R
           DISPLAY R
      * An Association.
           INVOKE Association "key" USING K1 RETURNING A
           MOVE 4 TO V
           INVOKE A "equalbyLengthValue" USING V K3 RETURNING R
           DISPLAY R
      * A ValueSet sends "hash" and then "equal" in the places which
      * "findElement" probes, grows at seven tenths, and puts the
      * elements after a removed one in their places again
      * (valueset.cbl); a Bag keeps them in a Dictionary of the
      * elements and their counts (bag.cbl).
           INVOKE ValueSet "ofReferences" USING N RETURNING S
           INVOKE S "add" USING K4
           INVOKE S "add" USING K1
           INVOKE S "add" USING K3
           INVOKE S "includes" USING K3 RETURNING R
           DISPLAY R
           INVOKE S "add" USING K2
           INVOKE S "remove" USING K3
           INVOKE S "size" RETURNING V
           MOVE V TO W
           DISPLAY W
           INVOKE S "capacity" RETURNING V
           MOVE V TO W
           DISPLAY W
           INVOKE Bag "ofReferences" USING N RETURNING S
           INVOKE S "add" USING K4
           INVOKE S "add" USING K1
           INVOKE S "add" USING K3
           INVOKE S "occurrencesOf" USING K3 RETURNING V
           MOVE V TO W
           DISPLAY W
           INVOKE S "remove" USING K3
           INVOKE S "size" RETURNING V
           MOVE V TO W
           DISPLAY W
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Item INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Num PIC S9(9) COMP-5 VALUE 0.
       01 Shown PIC 99.
       01 Other PIC 99.
       METHOD-ID. "setNumber".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING L.
           MOVE L TO Num
           EXIT METHOD.
       END METHOD "setNumber".
       METHOD-ID. "number".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION RETURNING L.
           MOVE Num TO L
           EXIT METHOD.
       END METHOD "number".
       METHOD-ID. "hash".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION RETURNING L.
           MOVE Num TO Shown
           DISPLAY "hash " Shown
           MOVE Num TO L
           EXIT METHOD.
       END METHOD "hash".
       METHOD-ID. "equal".
       LOCAL-STORAGE SECTION.
       01 T PIC S9(9) COMP-5.
       LINKAGE SECTION.
       01 O OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING O RETURNING R.
           INVOKE O "number" RETURNING T
           MOVE Num TO Shown
           MOVE T TO Other
           DISPLAY "equal " Shown " " Other
           IF T = Num MOVE 1 TO R ELSE MOVE 0 TO R END-IF
           EXIT METHOD.
       END METHOD "equal".
       END OBJECT.
       END CLASS Item.
