       IDENTIFICATION DIVISION.
       PROGRAM-ID. SJISBLKT.
      * A host table of texts which a block of PL/SQL gives back, one
      * element set by SELECT INTO to X'4182' of JA16SJIS, a first
      * byte at the end.
      * Pro*COBOL gets the bytes (Database Globalization Support Guide
      * 19, GUID-372A5104). Java has the table as a local table of the
      * wrap of the block, whose elements go in and out as hexadecimal
      * characters of their bytes (UTL_RAW.CAST_TO_RAW, PL/SQL Packages
      * and Types Reference 19, GUID-E837A246; T0358), as the driver
      * gives the elements of a PL/SQL table only as characters
      * (getPlsqlIndexTable), from which the server drops X'82' at the
      * end (GUID-B53EF51C).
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
       01 ELEM PIC X(4) OCCURS 2 TIMES.
       01 BYTES PIC X(4).
       01 I PIC 9(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           PERFORM SHOW-CODE.
           MOVE SPACES TO ELEM(1).
           MOVE "CD" TO ELEM(2).
           EXEC SQL EXECUTE
             BEGIN
               SELECT UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182'))
                 INTO :ELEM(1) FROM DUAL;
             END;
           END-EXEC.
           PERFORM SHOW-CODE.
           MOVE ELEM(1) TO BYTES.
           DISPLAY "ELEMENT 1" WITH NO ADVANCING.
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
