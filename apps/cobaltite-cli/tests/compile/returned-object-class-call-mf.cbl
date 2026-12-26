      * RETURNING of a CALL into a reference for objects of a class:
      * one of a class which inherits from it is taken, another one ends
      * the run before the statements of NOT ON EXCEPTION
      * (OBJECT REFERENCE, HRLHLHPDF620S008).
       PROGRAM-ID. RETOBJC.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE Animal.
       01 D OBJECT REFERENCE Dog.
       PROCEDURE DIVISION.
           CALL "MAKEDOG" RETURNING A
             NOT ON EXCEPTION DISPLAY "a dog came"
           END-CALL.
           IF A NOT = NULL DISPLAY "a dog is an animal".
           CALL "MAKEANI" RETURNING D
             ON EXCEPTION DISPLAY "not here"
             NOT ON EXCEPTION DISPLAY "not here"
           END-CALL.
           DISPLAY "not here".
           STOP RUN.
       END PROGRAM RETOBJC.
       PROGRAM-ID. MAKEDOG.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING L.
           INVOKE Dog "new" RETURNING L.
           GOBACK.
       END PROGRAM MAKEDOG.
       PROGRAM-ID. MAKEANI.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING L.
           INVOKE Animal "new" RETURNING L.
           GOBACK.
       END PROGRAM MAKEANI.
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
