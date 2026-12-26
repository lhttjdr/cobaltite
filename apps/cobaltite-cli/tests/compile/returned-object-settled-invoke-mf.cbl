      * RETURNING of an INVOKE into an occurrence whose subscript the
      * method changes: the object is in the occurrence which the INVOKE
      * had, and is checked there, against the class of the reference
      * (OBJECT REFERENCE, HRLHLHPDF620S008; HRLHLHDPF602).
       PROGRAM-ID. RETSETI.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Kennel IS CLASS "kennel"
           Dog IS CLASS "dog".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K OBJECT REFERENCE.
       01 G.
          05 TAB OCCURS 3.
             10 T OBJECT REFERENCE Dog.
       01 I PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           INVOKE Kennel "new" RETURNING K.
           INVOKE K "next" USING I RETURNING T (I).
           DISPLAY "after next " I.
           IF T (1) NOT = NULL AND T (2) = NULL DISPLAY "the first".
           MOVE 2 TO I.
           INVOKE K "other" USING I RETURNING T (I).
           DISPLAY "not here".
           STOP RUN.
       END PROGRAM RETSETI.
       CLASS-ID. Kennel INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Kennel IS CLASS "kennel"
           Animal IS CLASS "animal"
           Dog IS CLASS "dog"
           Base IS CLASS "base".
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       METHOD-ID. "next".
       LINKAGE SECTION.
       01 N PIC 9(4).
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING N RETURNING L.
           INVOKE Dog "new" RETURNING L
           MOVE 4 TO N
           EXIT METHOD.
       END METHOD "next".
       METHOD-ID. "other".
       LINKAGE SECTION.
       01 N PIC 9(4).
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING N RETURNING L.
           INVOKE Animal "new" RETURNING L
           MOVE 1 TO N
           EXIT METHOD.
       END METHOD "other".
       END OBJECT.
       END CLASS Kennel.
       CLASS-ID. Animal INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Base IS CLASS "base".
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Animal.
       CLASS-ID. Dog INHERITS FROM Animal.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog"
           Animal IS CLASS "animal".
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Dog.
