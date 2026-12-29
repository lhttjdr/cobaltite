      * An error of an INVOKE which goes on after "finalize"
      * has the position of the INVOKE, not of the end of that
      * method (cldyar0r).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           OrderedCollection IS CLASS "ordrdcll".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 K PIC S9(9) COMP-5 VALUE 2.
       PROCEDURE DIVISION.
           INVOKE OrderedCollection "ofReferences" USING N RETURNING D
           INVOKE Item "new" RETURNING A
           INVOKE D "add" USING A
           SET A TO Item
           INVOKE D "add" USING A
           DISPLAY "A"
           INVOKE D "removeFirstandFinalize" USING K
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Item INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "finalize".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING L.
           DISPLAY "finalize"
           SET L TO NULL
           EXIT METHOD.
       END METHOD "finalize".
       END OBJECT.
       END CLASS Item.
