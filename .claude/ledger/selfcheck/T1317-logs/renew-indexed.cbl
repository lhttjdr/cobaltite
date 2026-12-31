       IDENTIFICATION DIVISION.
       PROGRAM-ID. RENEW.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RAW-FILE ASSIGN TO "old.dat" FILE STATUS RAW-STATUS.
           SELECT OLD-FILE ASSIGN TO "old.dat"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY OLD-RECORD FILE STATUS OLD-STATUS.
           SELECT NEW-FILE ASSIGN TO "data.dat"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY NEW-RECORD FILE STATUS NEW-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD RAW-FILE RECORD CONTAINS 1.
       01 RAW-BYTE PIC X.
       FD OLD-FILE RECORD VARYING DEPENDING ON OLD-LENGTH.
       01 OLD-RECORD PIC X(4).
       78 REC-LEN VALUE 4.
       FD NEW-FILE RECORD CONTAINS REC-LEN.
       01 NEW-RECORD PIC X(4).
       WORKING-STORAGE SECTION.
      * The dialect: MF, IBM, ISO or GC.
       01 DIALECT PIC X(3) VALUE "MF".
      * The length of OLD-RECORD.
       01 LONGEST PIC 9(5) VALUE 4.
       01 RAW-STATUS PIC XX.
       01 OLD-STATUS PIC XX.
       01 NEW-STATUS PIC XX.
       01 OLD-LENGTH PIC 9(5).
       01 HAS-LENGTHS PIC X VALUE "Y".
       01 FILE-SIZE PIC 9(15) VALUE 0.
       01 WHOLE-RECORDS PIC 9(15).
       01 ODD-BYTES PIC 9(5).
       01 DATA-LEFT PIC 9(8) VALUE 0.
       01 PLACE PIC 9 VALUE 0.
       01 PREFIX PIC X(4).
       01 NUMBER-BYTES PIC X(4).
       01 PREFIX-NUMBER REDEFINES NUMBER-BYTES PIC 9(8) COMP.
       PROCEDURE DIVISION.
       MAIN-PART.
           OPEN INPUT NEW-FILE
           IF NEW-STATUS NOT = "35"
              DISPLAY "data.dat is there already, nothing is done"
              STOP RUN
           END-IF
           IF DIALECT NOT = "MF"
              PERFORM LOOK-AT-FILE
           END-IF
           OPEN INPUT OLD-FILE
           IF OLD-STATUS NOT = "00"
              DISPLAY "old.dat: status " OLD-STATUS
                 ", nothing is done"
              STOP RUN
           END-IF
           OPEN OUTPUT NEW-FILE
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END
                    MOVE OLD-RECORD (1:OLD-LENGTH) TO NEW-RECORD
                    WRITE NEW-RECORD
              END-READ
           END-PERFORM
           CLOSE OLD-FILE NEW-FILE
           STOP RUN.
      * Are there lengths before all records? OPEN tells it for MF.
       LOOK-AT-FILE.
           OPEN INPUT RAW-FILE
           IF RAW-STATUS NOT = "00"
              DISPLAY "old.dat: status " RAW-STATUS
                 ", nothing is done"
              STOP RUN
           END-IF
           PERFORM UNTIL RAW-STATUS NOT = "00"
              READ RAW-FILE
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-BYTE
              END-READ
           END-PERFORM
           CLOSE RAW-FILE
           IF DATA-LEFT > 0 OR PLACE > 0 OR FILE-SIZE = 0
              MOVE "N" TO HAS-LENGTHS
           END-IF
           DIVIDE FILE-SIZE BY LONGEST GIVING WHOLE-RECORDS
              REMAINDER ODD-BYTES
           IF DIALECT = "GC" AND HAS-LENGTHS = "N"
                 AND ODD-BYTES = 0 AND FILE-SIZE > 0
              CONTINUE
           ELSE
              IF DIALECT = "GC" OR HAS-LENGTHS = "N"
                 DISPLAY "old.dat is not such a file, "
                    "nothing is done"
                 STOP RUN
              END-IF
           END-IF.
       LOOK-AT-BYTE.
           ADD 1 TO FILE-SIZE
           IF HAS-LENGTHS = "Y"
              IF DATA-LEFT > 0
                 SUBTRACT 1 FROM DATA-LEFT
              ELSE
                 ADD 1 TO PLACE
                 MOVE RAW-BYTE TO PREFIX (PLACE:1)
                 IF PLACE = 4
                    PERFORM LOOK-AT-PREFIX
                 END-IF
              END-IF
           END-IF.
       LOOK-AT-PREFIX.
           MOVE 0 TO PLACE
           MOVE LOW-VALUES TO NUMBER-BYTES
           MOVE PREFIX (1:2) TO NUMBER-BYTES (3:2)
           MOVE PREFIX-NUMBER TO DATA-LEFT
           IF DIALECT = "IBM" AND DATA-LEFT > 3
              SUBTRACT 4 FROM DATA-LEFT
           END-IF
           IF PREFIX (3:2) NOT = LOW-VALUES OR DATA-LEFT = 0
                 OR DATA-LEFT > LONGEST
              MOVE "N" TO HAS-LENGTHS
           END-IF.
