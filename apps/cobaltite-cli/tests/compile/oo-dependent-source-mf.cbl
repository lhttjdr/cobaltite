       IDENTIFICATION DIVISION.
       PROGRAM-ID. SOURCED.
      * Dependent of the class library is executed from its pages
      * (cldepn00) unless its source is in the run, as dependnt.cbl of
      * Personal COBOL for Windows 1.1: then that is the class of the
      * file "dependnt" and a class which inherits from it gets its
      * methods.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Model IS CLASS "model".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 M OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE Model "new" RETURNING M
           INVOKE M "changed" USING M
           DISPLAY "end"
           STOP RUN.
