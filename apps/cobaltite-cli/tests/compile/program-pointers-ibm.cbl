       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
      * Pointers to programs for IBM: with NODYNAM SET with a literal
      * finds S in the same program object, which CANCEL does not
      * touch. A program which the description of the input tells of.
      * SET with an item would load S once more, which the run must
      * not mix with the other.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P USAGE PROCEDURE-POINTER.
       01 Q USAGE FUNCTION-POINTER.
       01 D USAGE PROCEDURE-POINTER.
       01 X PIC X(8) VALUE 'S'.
       01 V PIC X(4) VALUE SPACES.
       PROCEDURE DIVISION.
           SET P TO ENTRY 'S'.
           CALL P.
           CANCEL 'S'.
           CALL P.
           SET D TO ENTRY 'GIVEN'.
           CALL D USING V.
           DISPLAY 'GIVEN ' V ' ' RETURN-CODE.
           SET Q TO ENTRY X.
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
