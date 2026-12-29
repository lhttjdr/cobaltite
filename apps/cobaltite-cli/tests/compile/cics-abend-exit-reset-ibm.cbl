       IDENTIFICATION DIVISION.
       PROGRAM-ID. CXPA.
      * CICS deactivates the exit upon entry to the exit program, and
      * HANDLE ABEND RESET there makes it active again for its level
      * (SC34-7401-00, p. 372).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STEP PIC X(4) VALUE 'main'.
       01 CODE-OF-ABEND PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS LINK PROGRAM('CXPB') COMMAREA(STEP) END-EXEC
           DISPLAY 'back ' STEP
           EXEC CICS HANDLE ABEND LABEL(EXIT-1) END-EXEC
           EXEC CICS LINK PROGRAM('CXPE') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       EXIT-1.
           EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
           DISPLAY 'CXPA after ' CODE-OF-ABEND
           EXEC CICS HANDLE ABEND PROGRAM('CXPD') END-EXEC
           EXEC CICS ABEND ABCODE('TOP1') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM CXPA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CXPB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS HANDLE ABEND PROGRAM('CXPC') END-EXEC
           EXEC CICS ABEND ABCODE('ONE1') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM CXPB.

      * The exit of CXPB: its own RESET brings the next abend here.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CXPC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-OF-ABEND PIC X(4).
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
           DISPLAY 'CXPC ' CODE-OF-ABEND ' ' DFHCOMMAREA
           IF CODE-OF-ABEND = 'ONE1'
               MOVE 'once' TO DFHCOMMAREA
               EXEC CICS HANDLE ABEND RESET END-EXEC
               EXEC CICS ABEND ABCODE('TWO2') END-EXEC
           END-IF
           MOVE 'done' TO DFHCOMMAREA
           EXEC CICS RETURN END-EXEC.
       END PROGRAM CXPC.

      * The same at the top level; without RESET the task ends.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CXPD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 CODE-OF-ABEND PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS ASSIGN ABCODE(CODE-OF-ABEND) END-EXEC
           DISPLAY 'CXPD ' CODE-OF-ABEND
           IF CODE-OF-ABEND = 'TOP1'
               EXEC CICS HANDLE ABEND RESET END-EXEC
               EXEC CICS ABEND ABCODE('TOP2') END-EXEC
           END-IF
           EXEC CICS ABEND ABCODE('LAST') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
       END PROGRAM CXPD.

      * An exit to which an abend went is none for a contained program:
      * the abend goes to the level above.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CXPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS HANDLE ABEND LABEL(EXIT-2) END-EXEC
           EXEC CICS ABEND ABCODE('USED') END-EXEC
           GOBACK.
       EXIT-2.
           DISPLAY 'CXPE calls'
           CALL 'CXPN' USING DFHEIBLK DFHCOMMAREA
           DISPLAY 'not after the abend'
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CXPN.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS ABEND ABCODE('SUBX') END-EXEC
           GOBACK.
       END PROGRAM CXPN.
       END PROGRAM CXPE.
