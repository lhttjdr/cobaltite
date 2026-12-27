      * CALL of a program prototype: an object of the class of the
      * header in an item of its superclass (HRLHLHPDF620S008), and
      * fewer arguments than parameters (HRLHLHPDF620S001): a
      * parameter without one ends the run where it is used.
       PROGRAM-ID. PMAKE IS PROTOTYPE.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE Dog.
       PROCEDURE DIVISION RETURNING L.
       END PROGRAM PMAKE.

       PROGRAM-ID. PTWO IS PROTOTYPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC XX.
       01 B PIC XX.
       PROCEDURE DIVISION USING A B.
       END PROGRAM PTWO.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINMISS.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       REPOSITORY.
           PROGRAM PMAKE
           PROGRAM PTWO.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE Animal.
       PROCEDURE DIVISION.
           CALL PMAKE RETURNING O
           IF O NOT = NULL DISPLAY 'object' END-IF
           CALL PTWO USING 'ab'
           DISPLAY 'back'
           CALL PTWO USING 'zz'
           DISPLAY 'never'
           STOP RUN.
       END PROGRAM MAINMISS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. PMAKE.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE Dog.
       PROCEDURE DIVISION RETURNING L.
           INVOKE Dog "new" RETURNING L
           GOBACK.
       END PROGRAM PMAKE.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. PTWO.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC XX.
       01 B PIC XX.
       PROCEDURE DIVISION USING A B.
           DISPLAY 'A ' A
           IF A = 'zz' DISPLAY 'B ' B END-IF
           GOBACK.
       END PROGRAM PTWO.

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
