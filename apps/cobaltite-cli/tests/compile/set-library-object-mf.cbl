      * SET into references for objects of classes of the class
      * library: an object of the class, or of one which inherits from
      * it (OBJECT REFERENCE, HRLHLHPDF620S008), by "Superclass" on
      * the pages clchar00, clarry00, clcoll00 and cldepn00; a class
      * object is one of Behavior (clbeha00).
       PROGRAM-ID. SETLIB.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Base IS CLASS "base"
           Behavior IS CLASS "behavior"
           Dependent IS CLASS "dependnt"
           Collection IS CLASS "collectn"
           Array IS CLASS "array"
           CharacterArray IS CLASS "chararry"
           OrderedCollection IS CLASS "ordrdcll"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 ROOTS OBJECT REFERENCE Base.
       01 CLS OBJECT REFERENCE Behavior.
       01 DEPS OBJECT REFERENCE Dependent.
       01 COLL OBJECT REFERENCE Collection.
       01 ARR OBJECT REFERENCE Array.
       01 CHARS OBJECT REFERENCE CharacterArray.
       01 ORD OBJECT REFERENCE OrderedCollection.
       01 N PIC S9(9) COMP-5 VALUE 6.
       01 X PIC X(6) VALUE "banana".
       PROCEDURE DIVISION.
           INVOKE CharacterArray "withLengthValue" USING N X
             RETURNING CHARS
           INVOKE OrderedCollection "ofReferences" USING N
             RETURNING ORD
           INVOKE cobolpicx "newClass" USING N RETURNING CLS
           SET ARR TO CHARS
           SET COLL TO ARR
           SET DEPS TO COLL
           SET ROOTS TO DEPS
           IF ROOTS = CHARS DISPLAY "a CharacterArray is an Array"
           END-IF
           SET COLL TO ORD
           IF COLL = ORD DISPLAY "a list is a Collection" END-IF
           SET ROOTS TO CLS
           IF ROOTS = CLS DISPLAY "a class is an object" END-IF
           SET ORD TO CHARS
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM SETLIB.
