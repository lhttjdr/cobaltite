       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAFOROPEN.
      * Pro*COBOL with a database, refused: FOR n OPEN with a
      * descriptor, which gives each bind variable of the query n
      * values; what the query does with them no guide tells, as FOR
      * in a SELECT is not allowed because "its meaning is unclear"
      * (G 7-13, 10-7).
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
       01 N PIC S9(9) COMP VALUE 2.
       01 CHARF-TYP PIC S9(9) COMP VALUE 96.
       01 ONE-LEN PIC S9(9) COMP VALUE 1.
       01 DUMMY-TAB.
          05 DUMMY-IN PIC X OCCURS 2 VALUE "X".
       01 DYN-STATEMENT PIC X(40)
          VALUE "SELECT DUMMY FROM DUAL WHERE DUMMY = :D".
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL FOR :N ALLOCATE DESCRIPTOR 'in' END-EXEC.
           EXEC SQL PREPARE S1 FROM :DYN-STATEMENT END-EXEC.
           EXEC SQL SET DESCRIPTOR 'in' COUNT = 1 END-EXEC.
           EXEC SQL SET DESCRIPTOR 'in' VALUE 1
             TYPE = :CHARF-TYP, LENGTH = :ONE-LEN END-EXEC.
           EXEC SQL FOR :N SET DESCRIPTOR 'in' VALUE 1
             DATA = :DUMMY-IN END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL FOR :N OPEN C1 USING DESCRIPTOR 'in' END-EXEC.
           DISPLAY SQLCODE.
           STOP RUN.
