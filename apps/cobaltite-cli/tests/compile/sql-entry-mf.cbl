      $SET SQL
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLENA.
      * A host variable which is a parameter of an ENTRY statement:
      * the row goes to the argument of the CALL (HRLHLHPDF902).
      * CALLS-1014.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(2) VALUE "--".
       01 Y PIC X(2) VALUE "--".
       PROCEDURE DIVISION.
           CALL "SQLENB" USING X
           CALL "SQLENE" USING Y
           DISPLAY "X " X " Y " Y
           STOP RUN.
       END PROGRAM SQLENA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLENB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       LINKAGE SECTION.
       01 A PIC X(2).
       01 B PIC X(2).
       PROCEDURE DIVISION USING A.
           EXEC SQL SELECT C INTO :A FROM T1 END-EXEC
           GOBACK.
       ENTRY "SQLENE" USING B.
           EXEC SQL SELECT C INTO :B FROM T2 END-EXEC
           GOBACK.
       END PROGRAM SQLENB.
