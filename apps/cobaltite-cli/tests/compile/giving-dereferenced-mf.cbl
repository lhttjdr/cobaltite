      * The item at the address in a pointer (6fVuN8Enwj7ZJXsKAYELdw): read
      * in a called program and for the status of the run, and not by EXIT
      * PROGRAM of the program which runs first (HRLHLHPDF907).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEREFM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TD TYPEDEF.
          03 F1 PIC S9(9) COMP-5.
       01 N1 TD.
       01 P1 POINTER TD.
       01 E PIC 9(4).
       PROCEDURE DIVISION.
           SET P1 TO NULL.
           EXIT PROGRAM GIVING P1::F1.
           DISPLAY "ON".
           CALL "DEREFS".
           MOVE RETURN-CODE TO E.
           DISPLAY E.
           MOVE 33 TO F1 OF N1.
           SET P1 TO ADDRESS OF N1.
           GOBACK GIVING P1::F1.
       END PROGRAM DEREFM.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DEREFS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TD TYPEDEF.
          03 F1 PIC S9(9) COMP-5.
       01 N1 TD.
       01 P1 POINTER TD.
       PROCEDURE DIVISION.
           MOVE 31 TO F1 OF N1.
           SET P1 TO ADDRESS OF N1.
           EXIT PROGRAM GIVING P1::F1.
       END PROGRAM DEREFS.
