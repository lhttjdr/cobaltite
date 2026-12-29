      * An error of an INVOKE which goes on after a class is initialized
      * has the position of the INVOKE, not of the end of that
      * PROCEDURE DIVISION (11.4.2).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Late IS CLASS "late".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9.
       PROCEDURE DIVISION.
           DISPLAY "A"
           INVOKE Late "missing" RETURNING N
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Late INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Late IS CLASS "late"
           Base IS CLASS "base".
       PROCEDURE DIVISION.
           DISPLAY "initialized"
           EXIT PROGRAM.
       OBJECT.
       END OBJECT.
       END CLASS Late.
