       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICST.
      * A program in Shift_JIS gets what CICS puts into its data in
      * the bytes of Shift_JIS: the texts of the description (the
      * COMMAREA, dfhp4_link; RECEIVE, dfhp4_receive; RETRIEVE,
      * dfhp4_retrieve; a record and its key, dfhp4_read) and the
      * name of the program which ASSIGN PROGRAM gives (dfhp4_assign,
      * as CALL has it, HRLHLHPDF902); EIBTRNID and EIBTRMID, the
      * transaction and terminal of the description, which have each
      * 4 bytes in Shift_JIS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(10).
       01 L PIC S9(4) COMP.
       01 K PIC X(4) VALUE "日本".
       01 F PIC X(8).
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           IF EIBTRNID = "取引" AND EIBTRMID = "端末"
               DISPLAY "EIB 4 4"
           END-IF
           IF DFHCOMMAREA = "日本" AND EIBCALEN = 4
               DISPLAY "COMMAREA 4"
           END-IF
           MOVE 10 TO L
           EXEC CICS RECEIVE INTO(R) LENGTH(L) END-EXEC
           IF R(1:4) = "日本" AND L = 4 DISPLAY "RECEIVE 4" END-IF
           MOVE 10 TO L
           EXEC CICS RETRIEVE INTO(R) LENGTH(L) END-EXEC
           IF R(1:6) = "日本語" AND L = 6 DISPLAY "RETRIEVE 6"
           END-IF
           EXEC CICS READ FILE('F') INTO(F) RIDFLD(K) END-EXEC
           IF F = "日本ABCD" DISPLAY "READ" END-IF
           EXEC CICS LINK PROGRAM("日本語") END-EXEC
           EXEC CICS RETURN END-EXEC.
       END PROGRAM CICST.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. "日本語".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P PIC X(8).
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS ASSIGN PROGRAM(P) END-EXEC
           IF P = "日本語" DISPLAY "PROGRAM" END-IF
           EXEC CICS RETURN END-EXEC.
       END PROGRAM "日本語".
