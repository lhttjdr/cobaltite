      * What has no address is passed as null, as cobc 3.2.0 does
      * (measured), also an item at the start of the record.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(8) VALUE "abcdefgh".
       LINKAGE SECTION.
       01 L.
          05 A PIC X(4).
          05 B PIC X(4).
       PROCEDURE DIVISION.
           SET ADDRESS OF L TO NULL
           CALL "S" USING L
           CALL "S" USING A
           SET ADDRESS OF L TO ADDRESS OF W
           CALL "S" USING L
           CALL "S" USING B
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. S.
       DATA DIVISION.
       LINKAGE SECTION.
       01 K PIC X(4).
       PROCEDURE DIVISION USING K.
           IF ADDRESS OF K = NULL DISPLAY "NONE" ELSE DISPLAY K END-IF
           GOBACK.
       END PROGRAM S.
