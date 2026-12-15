       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
      * With an item SET loads S, and CANCEL takes it away with its
      * address.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P USAGE PROCEDURE-POINTER.
       01 X PIC X(8) VALUE 'S'.
       PROCEDURE DIVISION.
           SET P TO ENTRY X.
           CALL P.
           CANCEL X.
           CALL P.
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           ADD 1 TO C.
           DISPLAY 'S' C.
           GOBACK.
       END PROGRAM S.
