      * Drives event.cbl of the class library of Personal COBOL 1.1:
      * the methods which keep the id and the object of an event.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DRIVER.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Event IS CLASS "event".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 I PIC X(4) COMP-5.
       01 D PIC 9(4).
       PROCEDURE DIVISION.
           INVOKE Event "new" RETURNING E
           INVOKE E "getId" RETURNING I
           MOVE I TO D DISPLAY D
           INVOKE E "getObject" RETURNING A
           IF A = NULL DISPLAY "no object" END-IF
           MOVE 512 TO I
           INVOKE E "setId" USING I
           INVOKE E "setObject" USING E
           INVOKE E "getId" RETURNING I
           MOVE I TO D DISPLAY D
           INVOKE E "getObject" RETURNING A
           IF A = E DISPLAY "same" END-IF
           STOP RUN.
