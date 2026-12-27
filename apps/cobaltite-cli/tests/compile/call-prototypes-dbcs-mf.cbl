      $SET DBCS"3"
      * PIC N and DBCS literals as arguments of a CALL with a call
      * prototype: they are of class alphanumeric (HRLHLHCLANU034),
      * and each character has 2 bytes (HRLHLHDPF602).
       PROGRAM-ID. DSUB IS EXTERNAL.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC N(2).
       PROCEDURE DIVISION USING L.
       END PROGRAM DSUB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. DMAIN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
         05 D PIC N(4).
       PROCEDURE DIVISION.
           MOVE X"82A082A282A482A6" TO G
           CALL 'DSUB' USING D
           CALL 'DSUB' USING D(3:)
           CALL 'DSUB' USING N"“ú–{"
           STOP RUN.
       END PROGRAM DMAIN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. DSUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4).
       LINKAGE SECTION.
       01 L PIC N(2).
       PROCEDURE DIVISION USING L.
           MOVE L TO X
           EVALUATE X
             WHEN X"82A082A2" DISPLAY 'first two'
             WHEN X"82A482A6" DISPLAY 'last two'
             WHEN X"93FA967B" DISPLAY 'literal'
             WHEN OTHER DISPLAY 'wrong'
           END-EVALUATE
           GOBACK.
       END PROGRAM DSUB.
