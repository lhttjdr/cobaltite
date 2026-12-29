      * An address which is passed beside its item.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTA.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC 9 VALUE 1.
       PROCEDURE DIVISION.
           CALL "MIDA" USING X.
           STOP RUN.
       END PROGRAM OUTA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MIDA.
       DATA DIVISION.
       LINKAGE SECTION.
       01 LX PIC 9.
       PROCEDURE DIVISION USING LX.
           CALL "S" USING LX ADDRESS OF LX.
           GOBACK.
       END PROGRAM MIDA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC 9.
       01 P POINTER.
       PROCEDURE DIVISION USING L P.
           ADD 1 TO L.
           SET P TO NULL.
           GOBACK.
       END PROGRAM S.
