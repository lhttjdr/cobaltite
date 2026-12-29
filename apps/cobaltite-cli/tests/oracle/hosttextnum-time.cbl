       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTTEXTTIME.
      * Pro*COBOL with a database: a TIMESTAMP and an INTERVAL fetched
      * into a number, which Oracle does not convert (Programmer's Guide
      * 10.2, 4-31). Row PHV-252 of design/cases/procobol-host-
      * variables.tsv. Only the database decides whether it can delete
      * from the first query: without it the program is refused there.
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
          05 SQLWARN PIC X(8).
          05 SQLEXT PIC X(8).
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 B PIC S9(4) COMP VALUE 7.
       01 S-ED PIC -(5)9.
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
           EXEC SQL SELECT TIMESTAMP'2026-12-29 01:02:03' INTO :B
             FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT INTERVAL '5' DAY INTO :B FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT SYSTIMESTAMP
             INTO :B FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT INTERVAL '2' YEAR
             INTO :B FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL SELECT CAST(SYSTIMESTAMP
             AS TIMESTAMP WITH LOCAL TIME ZONE)
             INTO :B FROM DUAL END-EXEC.
           PERFORM SHOW.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW.
           MOVE SQLCODE TO S-ED. DISPLAY "# " S-ED WITH NO ADVANCING.
           MOVE B TO S-ED. DISPLAY " " S-ED.
           DISPLAY "# " SQLERRMC(1:SQLERRML).
