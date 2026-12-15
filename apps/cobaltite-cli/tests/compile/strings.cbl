       IDENTIFICATION DIVISION.
       PROGRAM-ID. STRINGS.
      * STRING, UNSTRING and INSPECT, with items which are found as
      * the statement goes on.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TARGET     PIC X(20).
       01 SHORT      PIC X(6).
       01 PTR        PIC 99.
       01 TALLIED    PIC 99.
       01 FIRST-NAME PIC X(10) VALUE "JOHN".
       01 LAST-NAME  PIC X(10) VALUE "SMITH".
       01 SOURCE-1   PIC X(30) VALUE "AB,CD,,EF;GHI JK".
       01 SOURCE-2   PIC X(8) VALUE "AB CDE F".
       01 SOURCE-3   PIC X(8) VALUE "12345678".
       01 TABLE-1.
          05 PIECE   PIC X(4) OCCURS 6.
          05 ENDS    PIC X(2) OCCURS 6.
          05 SIZES   PIC 9    OCCURS 6.
       01 I          PIC 9 VALUE 1.
       01 NUM        PIC 9(5).
       01 SIGNED-N   PIC S9(6) VALUE -123400.
       01 COUNTS.
          05 C       PIC 99 OCCURS 4.
       01 TEXT-1     PIC X(24) VALUE "THE CAT SAT ON THE MAT".
       01 WORD       PIC X(3) VALUE "THE".
       PROCEDURE DIVISION.
           MOVE SPACES TO TARGET
           STRING FIRST-NAME DELIMITED BY SPACE
                  " " DELIMITED BY SIZE
                  LAST-NAME DELIMITED BY "  "
                  INTO TARGET
           END-STRING
           DISPLAY "1 [" TARGET "]"
           MOVE 3 TO PTR
           MOVE ALL "*" TO SHORT
           STRING "ABC" "DEFGH" DELIMITED BY SIZE INTO SHORT
               WITH POINTER PTR
               ON OVERFLOW DISPLAY "2 OVERFLOW " PTR " [" SHORT "]"
               NOT ON OVERFLOW DISPLAY "2 NO OVERFLOW"
           END-STRING
           MOVE 9 TO PTR
           STRING "X" DELIMITED BY SIZE INTO SHORT WITH POINTER PTR
               ON OVERFLOW DISPLAY "3 OVERFLOW " PTR
           END-STRING
           MOVE 1 TO PTR
           MOVE 0 TO TALLIED
           MOVE SPACES TO TABLE-1
           UNSTRING SOURCE-1 DELIMITED BY ALL "," OR ";" OR " "
               INTO PIECE(1) DELIMITER IN ENDS(1) COUNT IN SIZES(1)
                    PIECE(2) DELIMITER IN ENDS(2) COUNT IN SIZES(2)
                    PIECE(3) DELIMITER IN ENDS(3) COUNT IN SIZES(3)
                    PIECE(4) DELIMITER IN ENDS(4) COUNT IN SIZES(4)
               WITH POINTER PTR
               TALLYING IN TALLIED
               ON OVERFLOW DISPLAY "4 OVERFLOW"
           END-UNSTRING
           DISPLAY "4 [" TABLE-1 "] " PTR " " TALLIED
      * The subscript of the next field is the count of the last.
           MOVE SPACES TO TABLE-1
           MOVE 1 TO I
           UNSTRING SOURCE-2 DELIMITED BY " "
               INTO PIECE(1) COUNT IN I
                    PIECE(I) COUNT IN I
                    PIECE(I)
           END-UNSTRING
           DISPLAY "5 [" TABLE-1 "] " I
           UNSTRING SOURCE-3 INTO NUM SHORT
           DISPLAY "6 " NUM " [" SHORT "]"
           MOVE ZERO TO COUNTS
           INSPECT TEXT-1 TALLYING C(1) FOR ALL "T"
                                   C(2) FOR LEADING "T"
                                   C(3) FOR CHARACTERS BEFORE "CAT"
                                   C(4) FOR ALL WORD AFTER "CAT"
           DISPLAY "7 " COUNTS
           INSPECT TEXT-1 REPLACING ALL "AT" BY "OG"
                                    FIRST "THE" BY "A  " AFTER "ON"
           DISPLAY "8 [" TEXT-1 "]"
           INSPECT TEXT-1 CONVERTING "ABCDEFGHIJKLMNOPQRSTUVWXYZ"
                                  TO "abcdefghijklmnopqrstuvwxyz"
                                  AFTER "S" BEFORE "M"
           DISPLAY "9 [" TEXT-1 "]"
           INSPECT TEXT-1 REPLACING CHARACTERS BY "-" BEFORE INITIAL " "
           DISPLAY "10 [" TEXT-1 "]"
           INSPECT SIGNED-N REPLACING ALL "0" BY "9"
           DISPLAY "11 " SIGNED-N
           MOVE 0 TO TALLIED
           INSPECT SIGNED-N TALLYING TALLIED FOR ALL "9"
           DISPLAY "12 " TALLIED
           INSPECT TEXT-1 REPLACING ALL SPACES BY ZERO
           DISPLAY "13 [" TEXT-1 "]"
           STOP RUN.
