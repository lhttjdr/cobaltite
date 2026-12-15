       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
      * Pointers to programs: SET TO ENTRY with a literal and with an
      * item, CALL through them, CANCEL, which leaves their addresses
      * for GnuCOBOL, and a program which is not there, which is NULL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P USAGE PROCEDURE-POINTER.
       01 Q USAGE PROGRAM-POINTER.
       01 PS. 05 R USAGE PROCEDURE-POINTER OCCURS 2.
       01 I PIC 9 VALUE 2.
       01 X PIC X(8) VALUE 'S'.
       01 N PIC 9 VALUE 7.
       PROCEDURE DIVISION.
           SET P TO ENTRY 'S'.
           CALL P USING N.
           SET Q TO ENTRY X.
           CALL Q USING N.
           IF P = Q DISPLAY 'SAME' END-IF.
           SET R(I) TO P.
           CALL R(I) USING BY CONTENT I.
           CANCEL 'S'.
           CALL P USING N.
           MOVE 'NOPE' TO X.
           SET Q TO ENTRY X.
           IF Q = NULL DISPLAY 'NULL' END-IF.
           SET P TO ENTRY 'NOPE'.
           CALL P ON EXCEPTION DISPLAY 'NOT THERE' END-CALL.
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C PIC 9 VALUE 0.
       LINKAGE SECTION.
       01 M PIC 9.
       PROCEDURE DIVISION USING M.
           ADD 1 TO C.
           DISPLAY 'S' C ' ' M.
           GOBACK.
       END PROGRAM S.
