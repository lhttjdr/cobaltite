      * RETURNING of an INVOKE into a reference for objects of a class:
      * one of a class which inherits from it is taken, another one ends
      * the run (OBJECT REFERENCE, HRLHLHPDF620S008).
       PROGRAM-ID. RETOBJI.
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
           INVOKE Dog "new" RETURNING A.
           IF A NOT = NULL DISPLAY "a dog is an animal".
           INVOKE Animal "new" RETURNING D.
           DISPLAY "not here".
           STOP RUN.
       END PROGRAM RETOBJI.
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
