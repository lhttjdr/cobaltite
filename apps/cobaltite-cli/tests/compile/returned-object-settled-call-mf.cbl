      * RETURNING of a CALL into an occurrence whose subscript the
      * program changes: the object is in the occurrence which the CALL
      * had, and is checked there, against the class of the reference
      * (OBJECT REFERENCE, HRLHLHPDF620S008; HRLHLHDPF602).
       PROGRAM-ID. RETSETC.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 TAB OCCURS 3.
             10 T OBJECT REFERENCE Dog.
       01 I PIC 9(4) VALUE 1.
       PROCEDURE DIVISION.
           CALL "NEXTDOG" USING I RETURNING T (I)
             NOT ON EXCEPTION DISPLAY "after next " I
           END-CALL.
           IF T (1) NOT = NULL AND T (2) = NULL DISPLAY "the first".
           MOVE 2 TO I.
           CALL "NEXTANI" USING I RETURNING T (I).
           DISPLAY "not here".
           STOP RUN.
       END PROGRAM RETSETC.
       PROGRAM-ID. NEXTDOG.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog".
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4).
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING N RETURNING L.
           INVOKE Dog "new" RETURNING L.
           MOVE 4 TO N.
           GOBACK.
       END PROGRAM NEXTDOG.
       PROGRAM-ID. NEXTANI.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal".
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4).
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING N RETURNING L.
           INVOKE Animal "new" RETURNING L.
           MOVE 1 TO N.
           GOBACK.
       END PROGRAM NEXTANI.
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
