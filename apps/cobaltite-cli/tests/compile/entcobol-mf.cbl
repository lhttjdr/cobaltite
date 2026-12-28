      * The dialect of Enterprise COBOL (HRCDRHCDIRB5): EBCDIC data, a
      * file whose record area is cleared (HRCDRHCDIR35), CALL, and the signs of DISPSIGN"COMPAT"
      * (GUID-D16C5A95).
      $SET DIALECT"ENTCOBOL"
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "f.dat" FILE STATUS S.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R.
          05 RT PIC X(3).
          05 RN PIC S9(3).
       WORKING-STORAGE SECTION.
       01 S PIC XX.
       01 A PIC S9(3).
       01 N PIC S9(4) COMP VALUE -1234.
       01 P PIC S9(5)V99 COMP-3 VALUE -12.34.
       01 L PIC S9(3) SIGN LEADING SEPARATE VALUE 5.
       PROCEDURE DIVISION.
           OPEN OUTPUT F
           MOVE "abc" TO RT
           MOVE -12 TO A RN
           WRITE R
           IF R = LOW-VALUES DISPLAY "CLEARED" UPON CONSOLE END-IF
           MOVE "xyz" TO RT
           CALL "U" USING A
           MOVE A TO RN
           WRITE R
           CLOSE F
           OPEN INPUT F
           PERFORM 2 TIMES
               READ F
               DISPLAY RT " " RN " " S UPON CONSOLE
           END-PERFORM
           IF RT < "1" DISPLAY "LETTERS FIRST" UPON CONSOLE END-IF
           CLOSE F
           DISPLAY N " " P " " L UPON CONSOLE
           STOP RUN.
       END PROGRAM T.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. U.
       DATA DIVISION.
       LINKAGE SECTION.
       01 Q PIC S9(3).
       PROCEDURE DIVISION USING Q.
           ADD 20 TO Q
           GOBACK.
       END PROGRAM U.
