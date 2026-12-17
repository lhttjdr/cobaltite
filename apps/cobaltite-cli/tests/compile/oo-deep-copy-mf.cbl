       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEEP.
      * Native OO COBOL of Micro Focus: "deepCopy" of a collection
      * whose elements are written in COBOL, "a copy of this
      * collection, with a copy of all the elements in the
      * collection" (clcoll0g, clseqn0a, cldyar0h), which sends "copy"
      * to each element (collectn.cbl, sequence.cbl and dynarray.cbl
      * of Personal COBOL 1.1): the "copy" of the class of the
      * element, or "copy" of Base, "a shallow copy of the receiver"
      * (clbase0d), of one without it.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Plain IS CLASS "plain"
           OrderedCollection IS CLASS "ordrdcll"
           ValueSet IS CLASS "valueset".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 I PIC S9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 K PIC 9(4).
       PROCEDURE DIVISION.
           INVOKE OrderedCollection "ofReferences" USING N RETURNING D
           MOVE 10 TO K
           INVOKE Item "new" RETURNING A
           INVOKE A "setKey" USING K
           INVOKE D "add" USING A
           MOVE 20 TO K
           INVOKE Plain "new" RETURNING A
           INVOKE A "setKey" USING K
           INVOKE D "add" USING A
           MOVE 30 TO K
           INVOKE Item "new" RETURNING A
           INVOKE A "setKey" USING K
           INVOKE D "add" USING A
           INVOKE D "deepCopy" RETURNING S
           INVOKE S "size" RETURNING L
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > L
               INVOKE S "at" USING I RETURNING A
               INVOKE A "show"
           END-PERFORM
      * The copy of Base is another object, with the data of the
      * element.
           MOVE 2 TO I
           INVOKE D "at" USING I RETURNING A
           INVOKE S "at" USING I RETURNING B
           IF A = B DISPLAY "same" ELSE DISPLAY "other" END-IF
           MOVE 25 TO K
           INVOKE B "setKey" USING K
           INVOKE A "show"
           INVOKE B "show"
      * A ValueSet, whose copy "add" gets the copies.
           INVOKE ValueSet "ofReferences" USING N RETURNING D
           MOVE 40 TO K
           INVOKE Item "new" RETURNING A
           INVOKE A "setKey" USING K
           INVOKE D "add" USING A
           INVOKE D "deepCopy" RETURNING S
           INVOKE S "size" RETURNING L
           DISPLAY L
           STOP RUN.
       END PROGRAM DEEP.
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
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY Key
           EXIT METHOD.
       END METHOD "show".
       METHOD-ID. "copy".
       LOCAL-STORAGE SECTION.
       01 K2 PIC 9(4).
       LINKAGE SECTION.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING R.
      * The key goes through K2: compiled code passes Key of SELF to
      * another Item as the Key of that Item (todo.md).
           DISPLAY "copy " Key
           MOVE Key TO K2
           INVOKE Item "new" RETURNING R
           INVOKE R "setKey" USING K2
           EXIT METHOD.
       END METHOD "copy".
       END OBJECT.
       END CLASS Item.
       CLASS-ID. Plain INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Plain IS CLASS "plain"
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
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY Key
           EXIT METHOD.
       END METHOD "show".
       END OBJECT.
       END CLASS Plain.
