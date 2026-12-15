       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTIONS.
      * Intrinsic functions: of numbers, of characters, with ALL, with
      * reference modification, in conditions and in arguments of
      * others. Only what does not depend on the time is shown.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TBL.
          05 V     PIC S9(3)V9 OCCURS 5 VALUE 0.
       01 N        PIC 9 VALUE 5.
       01 WORDS.
          05 W     PIC X(5) OCCURS 3.
       01 TXT      PIC X(12) VALUE "  Hello COB ".
       01 AMOUNT   PIC X(10) VALUE " $1,234.50".
       01 NUM      PIC S9(9)V9(4).
       01 RES      PIC X(30).
       01 D8       PIC 9(8).
       01 I        PIC 99 VALUE 2.
       01 NOW      PIC X(21).
       PROCEDURE DIVISION.
           MOVE 1.5 TO V(1) MOVE -2 TO V(2) MOVE 10.25 TO V(3)
           MOVE 4 TO V(4) MOVE 0.5 TO V(5)
           MOVE "PEAR" TO W(1) MOVE "APPLE" TO W(2) MOVE "PLUM" TO W(3)
           COMPUTE NUM = FUNCTION SUM(V(ALL))
           DISPLAY "SUM " NUM
           COMPUTE NUM = FUNCTION MAX(V(ALL)) + FUNCTION MIN(V(ALL))
           DISPLAY "MAX+MIN " NUM
           COMPUTE NUM = FUNCTION ORD-MAX(V(1) V(2) V(3))
           DISPLAY "ORD-MAX " NUM
           COMPUTE NUM = FUNCTION MEAN(1 2 3 4)
           DISPLAY "MEAN " NUM
           COMPUTE NUM = FUNCTION MEDIAN(V(ALL))
           DISPLAY "MEDIAN " NUM
           COMPUTE NUM = FUNCTION RANGE(V(ALL))
           DISPLAY "RANGE " NUM
           COMPUTE NUM = FUNCTION MOD(-11 4) + FUNCTION REM(-11 4)
           DISPLAY "MOD+REM " NUM
           COMPUTE NUM = FUNCTION INTEGER(-3.5) * 10
                       + FUNCTION INTEGER-PART(-3.5)
           DISPLAY "INTEGER " NUM
           COMPUTE NUM = FUNCTION SQRT(2)
           DISPLAY "SQRT " NUM
           COMPUTE NUM = FUNCTION FACTORIAL(I + 3)
           DISPLAY "FACTORIAL " NUM
           COMPUTE D8 = FUNCTION DATE-OF-INTEGER(
                        FUNCTION INTEGER-OF-DATE(20240229) + 1)
           DISPLAY "DATE " D8
           COMPUTE NUM = FUNCTION NUMVAL(" -12.5 ")
           DISPLAY "NUMVAL " NUM
           COMPUTE NUM = FUNCTION NUMVAL-C(AMOUNT)
           DISPLAY "NUMVAL-C " NUM
           COMPUTE NUM = FUNCTION LENGTH(TXT) + FUNCTION LENGTH(WORDS)
           DISPLAY "LENGTH " NUM
           COMPUTE NUM = FUNCTION LENGTH(FUNCTION TRIM(TXT))
           DISPLAY "LENGTH TRIM " NUM
           COMPUTE NUM = FUNCTION ORD("A")
           DISPLAY "ORD " NUM
           COMPUTE NUM = FUNCTION RANDOM(7) * 1000
           DISPLAY "RANDOM " NUM
           COMPUTE NUM = FUNCTION RANDOM * 1000
           DISPLAY "RANDOM " NUM
           MOVE FUNCTION UPPER-CASE(TXT) TO RES
           DISPLAY "[" RES "]"
           MOVE FUNCTION LOWER-CASE(FUNCTION TRIM(TXT LEADING)) TO RES
           DISPLAY "[" RES "]"
           DISPLAY "[" FUNCTION REVERSE(TXT) "]"
           DISPLAY "[" FUNCTION TRIM(TXT) "]"
           DISPLAY "[" FUNCTION MAX(W(ALL)) "] ["
                   FUNCTION MIN(W(ALL)) "]"
           DISPLAY "[" FUNCTION CHAR(66) "]"
           DISPLAY "[" FUNCTION CONCATENATE(W(1) "-" W(I)) "]"
           DISPLAY "[" FUNCTION UPPER-CASE(TXT)(3:5) "]"
           DISPLAY "[" FUNCTION TRIM(TXT)(I:) "]"
           IF FUNCTION UPPER-CASE(W(2)) = "APPLE"
               DISPLAY "UPPER EQUAL"
           END-IF
           IF FUNCTION ABS(V(2)) > 1 DISPLAY "ABS > 1" END-IF
           MOVE FUNCTION CURRENT-DATE TO NOW
           COMPUTE NUM = FUNCTION LENGTH(FUNCTION CURRENT-DATE)
           DISPLAY "CURRENT-DATE " NUM
           IF NOW(1:2) = "20" DISPLAY "CENTURY" END-IF
           COMPUTE NUM = FUNCTION LENGTH(FUNCTION WHEN-COMPILED)
           DISPLAY "WHEN-COMPILED " NUM
           DISPLAY FUNCTION MODULE-ID
           DISPLAY FUNCTION SQRT(2)
           DISPLAY FUNCTION DATE-OF-INTEGER(1)
           DISPLAY FUNCTION RANDOM(3)
           COMPUTE NUM = FUNCTION FACTORIAL(I - 3)
           STOP RUN.
