      * The item after RETURNING of a CALL with the call convention 1024
      * is a parameter which was omitted: the first argument is omitted
      * too (HHMXCHMIXL19), and the check of the object which came back
      * (HRLHLHPDF620S008) finds that the item is not there.
       PROGRAM-ID. OMI1024.
       PROCEDURE DIVISION.
           DISPLAY "start".
           CALL "PASSES" USING OMITTED.
           DISPLAY "not here".
           STOP RUN.
       END PROGRAM OMI1024.
       PROGRAM-ID. PASSES.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMCALL.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog".
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE Dog.
       PROCEDURE DIVISION USING L.
           CALL RMCALL "NOTHING" RETURNING L.
           DISPLAY "not here".
           GOBACK.
       END PROGRAM PASSES.
       PROGRAM-ID. NOTHING.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMCALL.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RMCALL RETURNING L.
           DISPLAY "called".
           GOBACK.
       END PROGRAM NOTHING.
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
