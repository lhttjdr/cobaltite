      $SET NCHAR"2"
      * RETURNING of items of class NCHAR (HRLHLHEDBC0N), which are
      * the storage of the item of the CALL as any other
      * (HRLHLHDPF602, HRLHLHPDF307): one which the program does not
      * set, and one which it does.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NCHARS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 N PIC N(2) USAGE NCHAR.
       PROCEDURE DIVISION.
           MOVE X"82A082A2" TO G.
           CALL "KEEPN" RETURNING N.
           IF G = X"82A082A2" DISPLAY "kept" END-IF.
           CALL "SETN" RETURNING N.
           IF G = X"82A482A6" DISPLAY "set" END-IF.
           STOP RUN.
       END PROGRAM NCHARS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEEPN.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC N(2) USAGE NCHAR.
       PROCEDURE DIVISION RETURNING L.
           GOBACK.
       END PROGRAM KEEPN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETN.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(4) VALUE X"82A482A6".
       LINKAGE SECTION.
       01 L PIC N(2) USAGE NCHAR.
       PROCEDURE DIVISION RETURNING L.
           MOVE W TO L.
           GOBACK.
       END PROGRAM SETN.
