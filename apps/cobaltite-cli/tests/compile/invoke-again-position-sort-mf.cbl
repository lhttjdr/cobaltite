      * An error of an INVOKE which goes on after a method of an element
      * has the position of the INVOKE, not of the end of that
      * method (opfwcl).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           SortedCollection IS CLASS "srtdclln".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 K PIC S9(9) COMP-5 VALUE 2.
       PROCEDURE DIVISION.
           INVOKE SortedCollection "ofReferences" USING N RETURNING D
           INVOKE Item "new" RETURNING A
           INVOKE D "add" USING A
           INVOKE Item "new" RETURNING A
           DISPLAY "A"
           INVOKE D "add" USING A
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Item INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "lessThanOrEqual".
       LINKAGE SECTION.
       01 O OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING O RETURNING R.
           DISPLAY "asked"
           MOVE 2 TO R
           EXIT METHOD.
       END METHOD "lessThanOrEqual".
       END OBJECT.
       END CLASS Item.
