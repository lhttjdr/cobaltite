       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAPICND.
      * A PIC N item for a bind variable of type NUMBER (2) of an ANSI
      * descriptor is refused, as NUMBER is for PIC X(n) (Table 11-2
      * on 11-12), before its characters would go (T0282).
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
       01 BDSC PIC X(6) VALUE "BNDDSC".
       01 STMT PIC X(40) VALUE "SELECT 1 FROM DUAL WHERE :X = 1".
       01 NUMTYP PIC S9(4) COMP VALUE 2.
       01 LEN PIC S9(4) COMP VALUE 4.
       01 NV PIC N(2).
       01 NV-HEX REDEFINES NV PIC X(4).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
      * e-acute and a space.
           MOVE X'00E90020' TO NV-HEX.
           EXEC SQL ALLOCATE DESCRIPTOR :BDSC WITH MAX 1 END-EXEC.
           EXEC SQL PREPARE S FROM :STMT END-EXEC.
           EXEC SQL DECLARE C CURSOR FOR S END-EXEC.
           EXEC SQL SET DESCRIPTOR :BDSC COUNT = 1 END-EXEC.
           EXEC SQL SET DESCRIPTOR :BDSC VALUE 1
               TYPE = :NUMTYP, LENGTH = :LEN, DATA = :NV
           END-EXEC.
           EXEC SQL OPEN C USING DESCRIPTOR :BDSC END-EXEC.
           DISPLAY "NOT REFUSED".
           STOP RUN.
