       IDENTIFICATION DIVISION.
       PROGRAM-ID. RENEW.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RAW-FILE ASSIGN TO "old.dat" FILE STATUS RAW-STATUS.
           SELECT OLD-FILE ASSIGN TO "old.dat" FILE STATUS OLD-STATUS.
           SELECT NEW-FILE ASSIGN TO "new.dat" FILE STATUS NEW-STATUS.
       DATA DIVISION.
       FILE SECTION.
       FD RAW-FILE RECORD CONTAINS 1.
       01 RAW-BYTE PIC X.
      * The length of your longest record, and that of the clause.
       78 LONGEST VALUE 4.
       78 REC-LEN VALUE 4.
       FD OLD-FILE RECORD VARYING DEPENDING ON OLD-LENGTH.
       01 OLD-RECORD PIC X(LONGEST).
       FD NEW-FILE RECORD CONTAINS REC-LEN.
       01 NEW-RECORD PIC X(LONGEST).
       WORKING-STORAGE SECTION.
      * The dialect: MF, IBM, ISO or GC. Without it nothing is done.
       01 DIALECT PIC X(3) VALUE SPACES.
       01 RAW-STATUS PIC XX VALUE SPACES.
       01 OLD-STATUS PIC XX VALUE SPACES.
       01 NEW-STATUS PIC XX VALUE SPACES.
       01 OLD-LENGTH PIC 9(5) VALUE 0.
       01 IS-SUCH-A-FILE PIC X VALUE "Y".
       01 HAS-LENGTHS PIC X VALUE "Y".
       01 IS-INDEXED PIC X VALUE "N".
       01 FILE-SIZE PIC 9(15) VALUE 0.
       01 BYTES-READ PIC 9(15) VALUE 0.
       01 RECORDS-READ PIC 9(8) VALUE 0.
       01 RECORDS-MADE PIC 9(8) VALUE 0.
       01 RECORDS-THERE PIC 9(8) VALUE 0.
       01 WHOLE-PARTS PIC 9(15) VALUE 0.
       01 ODD-BYTES PIC 9(5) VALUE 0.
       01 BLOCK-SIZE PIC 9(8) VALUE 0.
       01 DATA-LEFT PIC 9(8) VALUE 0.
       01 PLACE PIC 9 VALUE 0.
       01 PREFIX PIC X(4) VALUE SPACES.
       01 FIRST-BYTES PIC X(4) VALUE SPACES.
       01 NUMBER-BYTES PIC X(4).
       01 PREFIX-NUMBER REDEFINES NUMBER-BYTES PIC 9(8) COMP.
       PROCEDURE DIVISION.
       MAIN-PART.
           IF DIALECT NOT = "MF" AND DIALECT NOT = "IBM"
                 AND DIALECT NOT = "ISO" AND DIALECT NOT = "GC"
              DISPLAY "set DIALECT to MF, IBM, ISO or GC, "
                 "nothing is done"
              PERFORM GIVE-UP
           END-IF
           OPEN INPUT NEW-FILE
           IF NEW-STATUS NOT = "35"
              DISPLAY "new.dat is there already, nothing is done"
              PERFORM GIVE-UP
           END-IF
           PERFORM LOOK-AT-BYTES
           PERFORM LOOK-AT-RECORDS
           PERFORM MAKE-NEW-FILE
           DISPLAY "new.dat is complete, records: " RECORDS-MADE
           STOP RUN.
      * Each byte: how many there are, and the lengths before records.
       LOOK-AT-BYTES.
           OPEN INPUT RAW-FILE
           PERFORM UNTIL RAW-STATUS (1:1) NOT = "0"
              READ RAW-FILE
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-BYTE
              END-READ
           END-PERFORM
           IF DIALECT = "MF" AND RAW-STATUS = "39"
      * An indexed file: it is looked at in LOOK-AT-RECORDS.
              MOVE "Y" TO IS-INDEXED
           ELSE
              IF RAW-STATUS NOT = "10"
                 DISPLAY "old.dat: status " RAW-STATUS
                    ", nothing is done"
                 PERFORM GIVE-UP
              END-IF
              CLOSE RAW-FILE
           END-IF
           IF DATA-LEFT > 0 OR PLACE > 0 OR FILE-SIZE = 0
              MOVE "N" TO HAS-LENGTHS
           END-IF
           DIVIDE FILE-SIZE BY LONGEST GIVING WHOLE-PARTS
              REMAINDER ODD-BYTES
           EVALUATE DIALECT
              WHEN "MF"
                 IF FIRST-BYTES NOT = X"307E0000"
                       AND FIRST-BYTES NOT = X"3000007C"
                       AND IS-INDEXED = "N"
                    MOVE "N" TO IS-SUCH-A-FILE
                 END-IF
              WHEN "GC"
                 IF HAS-LENGTHS = "Y" OR ODD-BYTES > 0
                       OR FIRST-BYTES = X"307E0000"
                       OR FIRST-BYTES = X"3000007C"
                    MOVE "N" TO IS-SUCH-A-FILE
                 END-IF
              WHEN OTHER
                 MOVE HAS-LENGTHS TO IS-SUCH-A-FILE
           END-EVALUATE
           PERFORM REFUSE-OTHER-FILES.
       LOOK-AT-BYTE.
           ADD 1 TO FILE-SIZE
           IF FILE-SIZE < 5
              MOVE RAW-BYTE TO FIRST-BYTES (FILE-SIZE:1)
           END-IF
           IF HAS-LENGTHS = "Y" AND DIALECT NOT = "MF"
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
      * Each record, to the end, before anything is written.
       LOOK-AT-RECORDS.
           IF DIALECT = "MF"
              MOVE 128 TO BYTES-READ
           END-IF
           OPEN INPUT OLD-FILE
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END PERFORM LOOK-AT-RECORD
              END-READ
           END-PERFORM
           IF OLD-STATUS NOT = "10"
              DISPLAY "old.dat: status " OLD-STATUS
                 " behind record " RECORDS-READ ", nothing is done"
              PERFORM GIVE-UP
           END-IF
           CLOSE OLD-FILE
           IF BYTES-READ NOT = FILE-SIZE AND IS-INDEXED = "N"
              MOVE "N" TO IS-SUCH-A-FILE
           END-IF
           PERFORM REFUSE-OTHER-FILES
           IF RECORDS-READ = 0
              DISPLAY "old.dat has no record, nothing is done"
              PERFORM GIVE-UP
           END-IF.
       LOOK-AT-RECORD.
           ADD 1 TO RECORDS-READ
           IF OLD-LENGTH = 0 OR OLD-LENGTH > LONGEST
              MOVE "N" TO IS-SUCH-A-FILE
           END-IF
           EVALUATE DIALECT
              WHEN "MF"
                 ADD 2 OLD-LENGTH GIVING BLOCK-SIZE
                 IF LONGEST > 4094
                    ADD 2 TO BLOCK-SIZE
                 END-IF
                 DIVIDE BLOCK-SIZE BY 4 GIVING WHOLE-PARTS
                    REMAINDER ODD-BYTES
                 IF ODD-BYTES > 0
                    COMPUTE BLOCK-SIZE = BLOCK-SIZE + 4 - ODD-BYTES
                 END-IF
                 IF BLOCK-SIZE < 8
                    MOVE 8 TO BLOCK-SIZE
                 END-IF
              WHEN "GC"
                 MOVE OLD-LENGTH TO BLOCK-SIZE
              WHEN OTHER
                 ADD 4 OLD-LENGTH GIVING BLOCK-SIZE
           END-EVALUATE
           ADD BLOCK-SIZE TO BYTES-READ.
       REFUSE-OTHER-FILES.
           IF IS-SUCH-A-FILE = "N"
              DISPLAY "old.dat is not such a file, "
                 "nothing is done"
              PERFORM GIVE-UP
           END-IF.
       MAKE-NEW-FILE.
           OPEN INPUT OLD-FILE
           OPEN OUTPUT NEW-FILE
           PERFORM CHECK-NEW-STATUS
           PERFORM UNTIL OLD-STATUS (1:1) NOT = "0"
              READ OLD-FILE NEXT
                 AT END CONTINUE
                 NOT AT END
                    MOVE OLD-RECORD (1:OLD-LENGTH) TO NEW-RECORD
                    WRITE NEW-RECORD
                    PERFORM CHECK-NEW-STATUS
                    ADD 1 TO RECORDS-MADE
              END-READ
           END-PERFORM
           CLOSE OLD-FILE
           CLOSE NEW-FILE
           PERFORM CHECK-NEW-STATUS
      * What is there now is read and counted.
           OPEN INPUT NEW-FILE
           PERFORM UNTIL NEW-STATUS (1:1) NOT = "0"
              READ NEW-FILE NEXT
                 AT END CONTINUE
                 NOT AT END ADD 1 TO RECORDS-THERE
              END-READ
           END-PERFORM
           IF NEW-STATUS NOT = "10" OR RECORDS-MADE NOT = RECORDS-READ
                 OR RECORDS-THERE NOT = RECORDS-READ
              PERFORM NOT-COMPLETE
           END-IF
           CLOSE NEW-FILE.
       CHECK-NEW-STATUS.
           IF NEW-STATUS (1:1) NOT = "0"
              PERFORM NOT-COMPLETE
           END-IF.
       NOT-COMPLETE.
           DISPLAY "new.dat: status " NEW-STATUS
              ", not complete, delete it"
           PERFORM GIVE-UP.
       GIVE-UP.
           MOVE 1 TO RETURN-CODE
           STOP RUN.
