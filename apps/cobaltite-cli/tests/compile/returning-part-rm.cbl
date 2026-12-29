      * RM/COBOL: the item after GIVING is as one after USING, so it can
      * be a part (Language Reference 12, pp. 281-283), set from where
      * it started before the CALL.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PARTRM.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T PIC X(8) VALUE ALL "-".
       01 J PIC 9 VALUE 3.
       PROCEDURE DIVISION.
           CALL "SUBPART" USING J GIVING T(J:4).
           DISPLAY T " " J.
           STOP RUN.
       END PROGRAM PARTRM.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBPART.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9.
       01 LV PIC X(4).
       PROCEDURE DIVISION USING N GIVING LV.
           MOVE 5 TO N.
           MOVE "wxyz" TO LV.
           EXIT PROGRAM.
       END PROGRAM SUBPART.
