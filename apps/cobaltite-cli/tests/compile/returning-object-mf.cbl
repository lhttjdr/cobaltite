      * RETURNING of a CALL into an object reference, with the standard
      * call convention (HRLHLHPDF620S008).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OBJMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E OBJECT REFERENCE.
       01 G OBJECT REFERENCE.
       PROCEDURE DIVISION.
           CALL "MAKER" RETURNING E.
           DISPLAY "made".
           INVOKE E "invoke" USING G.
           STOP RUN.
       END PROGRAM OBJMAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAKER.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           entryCallback IS CLASS "entrycll".
       DATA DIVISION.
       LINKAGE SECTION.
       01 LE OBJECT REFERENCE.
       PROCEDURE DIVISION RETURNING LE.
           INVOKE entryCallback "new" USING "show" RETURNING LE.
           GOBACK.
       END PROGRAM MAKER.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. show.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           DISPLAY "shown".
           GOBACK.
       END PROGRAM show.
