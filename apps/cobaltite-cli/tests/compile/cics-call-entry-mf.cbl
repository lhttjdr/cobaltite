       IDENTIFICATION DIVISION.
       PROGRAM-ID. ENTA.
      * CALL of an ENTRY of a program for CICS: the translator puts
      * DFHEIBLK and DFHCOMMAREA into the USING of the header only,
      * so an ENTRY without USING gets nothing (HRLHLHPDF902).
      * CALLS-1038, CALLS-1039.
       PROCEDURE DIVISION.
           EXEC CICS SYNCPOINT END-EXEC
           CALL "ENTB" USING DFHEIBLK DFHEIBLK
           CALL "ENTE"
           CALL "ENTF"
           DISPLAY "BACK"
           EXEC CICS RETURN END-EXEC.
       END PROGRAM ENTA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ENTB.
       PROCEDURE DIVISION.
           EXEC CICS SYNCPOINT END-EXEC
           DISPLAY "HEADER"
           GOBACK.
       ENTRY "ENTE".
           DISPLAY "ENTRY E " EIBTRNID
           GOBACK.
       ENTRY "ENTF".
           EXEC CICS SYNCPOINT END-EXEC
           DISPLAY "ENTRY F"
           GOBACK.
       END PROGRAM ENTB.
