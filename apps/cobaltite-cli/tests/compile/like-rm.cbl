      * RM/COBOL: the LIKE condition, a regular expression of XML
      * Schema (Language Reference Manual, pp. 209-217).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LIKES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(8) VALUE "  Ab12  ".
       01 P PIC X(12) VALUE "Ab\d+".
       01 W PIC X(10) VALUE "PRE".
       PROCEDURE DIVISION.
           IF "ABC" LIKE "A.C" DISPLAY "1" END-IF.
           IF S LIKE "Ab12" DISPLAY "no" ELSE DISPLAY "2" END-IF.
           IF S LIKE TRIMMED "Ab[0-9]+" DISPLAY "3" END-IF.
           IF S LIKE TRIMMED LEFT "Ab12 *" DISPLAY "4" END-IF.
           IF S NOT LIKE TRIMMED RIGHT "Ab12" DISPLAY "5" END-IF.
           IF S LIKE TRIMMED CASE-INSENSITIVE "AB12" DISPLAY "6"
           END-IF.
           IF S LIKE TRIMMED P DISPLAY "7" END-IF.
           IF W LIKE TRIMMED "PRE|PER" DISPLAY "8" END-IF.
           MOVE "PEE" TO W.
           IF W LIKE TRIMMED "PRE|PER" DISPLAY "no" ELSE DISPLAY "9"
           END-IF.
           MOVE "(A" TO P.
           IF S LIKE P DISPLAY "no" ELSE DISPLAY "10" END-IF.
           MOVE "[\p{P}-[;:]]" TO P.
           MOVE "." TO W.
           IF W LIKE TRIMMED P DISPLAY "11" END-IF.
           MOVE ";" TO W.
           IF W LIKE TRIMMED P DISPLAY "no" ELSE DISPLAY "12" END-IF.
           STOP RUN.
