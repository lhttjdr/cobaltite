      * Drives recurset.cbl of the class library of Personal COBOL 1.1,
      * whose class methods keep an IdentitySet (cliset00): add (clcoll01),
      * includes (clcoll0p) and remove (clcoll0x).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DRIVER.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           RecursiveSet IS CLASS "recurset"
           OrderedCollection IS CLASS "ordrdcll".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 N PIC X(4) COMP-5 VALUE 5.
       01 F PIC X COMP-5.
       01 D PIC 9.
       PROCEDURE DIVISION.
           INVOKE OrderedCollection "ofReferences" USING N RETURNING A
           INVOKE OrderedCollection "ofReferences" USING N RETURNING B
           INVOKE RecursiveSet "add" USING A
           INVOKE RecursiveSet "includes" USING A RETURNING F
           MOVE F TO D DISPLAY D
           INVOKE RecursiveSet "includes" USING B RETURNING F
           MOVE F TO D DISPLAY D
           INVOKE RecursiveSet "remove" USING A
           INVOKE RecursiveSet "includes" USING A RETURNING F
           MOVE F TO D DISPLAY D
           STOP RUN.
