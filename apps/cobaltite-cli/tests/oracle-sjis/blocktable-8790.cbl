       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISBLK8.
      * A host table of texts into a block of PL/SQL and back: X'8790'
      * and X'ED40', whose codes the characters of JA16SJIS would not
      * keep (X'81E0', X'FA5C'), go in as their bytes, and the block
      * gives back in an element X'ED40' with X'4182' after it, which
      * Oracle concatenates as X'ED4041', without the first byte at
      * the end, as in block-4182, and leaves the others. The host
      * table is in the block three times. Pro*COBOL gets and gives
      * the bytes (Database Globalization Support Guide 19,
      * GUID-372A5104); Java has the table as a local table of the
      * wrap of the block, whose elements go in by
      * UTL_RAW.CAST_TO_VARCHAR2 (PL/SQL Packages and Types Reference
      * 19, UTL_RAW, GUID-E972F35F) and back by UTL_RAW.CAST_TO_RAW
      * (GUID-E837A246), as hexadecimal characters of their bytes
      * (T0358).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCAID PIC X(8).
          05 SQLCABC PIC S9(9) COMP-5.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRP PIC X(8).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN.
             10 SQLWARN0 PIC X.
             10 SQLWARN1 PIC X.
             10 SQLWARN2 PIC X.
             10 SQLWARN3 PIC X.
             10 SQLWARN4 PIC X.
             10 SQLWARN5 PIC X.
             10 SQLWARN6 PIC X.
             10 SQLWARN7 PIC X.
          05 SQLEXT PIC X(8).
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 SHOWN-N PIC -(8)9.
       01 SHOWN-B PIC ZZ9.
       01 ELEM PIC X(4) OCCURS 3 TIMES.
       01 HEX PIC X(8).
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE X"8790" TO ELEM(1).
           MOVE X"ED40" TO ELEM(2).
           MOVE "AB" TO ELEM(3).
           EXEC SQL EXECUTE
             BEGIN
               :HEX := RAWTOHEX(UTL_RAW.CAST_TO_RAW(:ELEM(1)
                 || :ELEM(2)));
               :ELEM(3) := :ELEM(2)
                 || UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182'));
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "HEX " HEX.
           MOVE ELEM(1) TO BYTES.
           DISPLAY "ELEMENT 1" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           MOVE ELEM(2) TO BYTES.
           DISPLAY "ELEMENT 2" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           MOVE ELEM(3) TO BYTES.
           DISPLAY "ELEMENT 3" WITH NO ADVANCING.
           PERFORM SHOW-BYTES.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           PERFORM SHOW-CODE.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
       SHOW-BYTES.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 4
             COMPUTE SHOWN-B = FUNCTION ORD(BYTES(I:1)) - 1
             DISPLAY " " SHOWN-B WITH NO ADVANCING
           END-PERFORM.
           DISPLAY " ".
