       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: "removeFirstandFinalize" and
      * "removeLastandFinalize" of an OrderedCollection, "Remove and
      * destroy the first aNumber of elements" (cldyar0r), "the
      * last" (cldyar0s). As dynarray.cbl of Personal COBOL 1.1,
      * each element of a collection of objects gets "finalize",
      * from the first or from the last: a method written in COBOL,
      * or that of Base. A message to the collection from such a
      * method is not executed, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           OrderedCollection IS CLASS "ordrdcll"
           Item IS CLASS "item"
           Thing IS CLASS "thing".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 5.
       01 K PIC S9(9) COMP-5.
       01 S PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           INVOKE OrderedCollection "ofReferences" USING N
               RETURNING D
           INVOKE Item "new" RETURNING A
           INVOKE A "name" USING "alpha"
           INVOKE D "add" USING A
           INVOKE Item "new" RETURNING A
           INVOKE A "name" USING "beta "
           INVOKE D "add" USING A
           INVOKE Thing "new" RETURNING T
           INVOKE D "add" USING T
           INVOKE Item "new" RETURNING A
           INVOKE A "name" USING "gamma"
           INVOKE D "add" USING A
           INVOKE Item "new" RETURNING A
           INVOKE A "name" USING "delta"
           INVOKE D "add" USING A
           MOVE 2 TO K
           INVOKE D "removeFirstandFinalize" USING K
           INVOKE D "size" RETURNING S
           DISPLAY S
           INVOKE D "removeLastandFinalize" USING K
           INVOKE D "size" RETURNING S
           DISPLAY S
           INVOKE Item "new" RETURNING A
           INVOKE A "name" USING "omega"
           INVOKE A "owner" USING D
           INVOKE D "add" USING A
           MOVE 1 TO K
           INVOKE D "removeLastandFinalize" USING K
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Item INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Nm PIC X(5).
       01 Ow OBJECT REFERENCE.
       METHOD-ID. "name".
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           MOVE L TO Nm
           EXIT METHOD.
       END METHOD "name".
       METHOD-ID. "owner".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           SET Ow TO L
           EXIT METHOD.
       END METHOD "owner".
       METHOD-ID. "finalize".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING L.
           DISPLAY "finalize " Nm
           IF Ow NOT = NULL
               INVOKE Ow "add" USING SELF
           END-IF
           INVOKE SUPER "finalize" RETURNING L
           EXIT METHOD.
       END METHOD "finalize".
       END OBJECT.
       END CLASS Item.
       CLASS-ID. Thing INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Thing IS CLASS "thing"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY "thing"
           EXIT METHOD.
       END METHOD "show".
       END OBJECT.
       END CLASS Thing.
