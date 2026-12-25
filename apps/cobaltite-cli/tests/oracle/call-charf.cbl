       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORACALLCHARF.
      * Pro*COBOL with a database: a static CALL whose OUT parameter
      * goes into a CHARF host variable (PICX=CHARF, the default), which
      * Pro*COBOL binds as a CHAR of the item's bytes, so that a shorter
      * value is padded with blanks (Programmer's Guide 19c, 4.1.2.2
      * GUID-C6E97CC3, 6.1.3.2 GUID-EDB24807; T0387). Java refuses it
      * before the CALL (REFUSED_IN_JAVA): the JDBC driver has no CHAR
      * bind of a size in bytes. The same with the answers of
      * call-charf.toml.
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
       01 USR PIC X(10) VALUE "COBALTITE".
       01 PWD PIC X(10) VALUE "COBALTITE".
       01 NM PIC X(4).
       01 STMT PIC X(200).
       01 SHOWN-N PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           MOVE SPACES TO STMT.
           STRING "CREATE OR REPLACE PROCEDURE CBL_CALLCHARF"
             "(X OUT CHAR, V VARCHAR2) IS BEGIN X := V; END;"
             DELIMITED BY SIZE INTO STMT.
           EXEC SQL EXECUTE IMMEDIATE :STMT END-EXEC.
           PERFORM SHOW-CODE.
           MOVE "AB" TO NM.
           EXEC SQL CALL CBL_CALLCHARF(:NM, 'Q') END-EXEC.
           PERFORM SHOW-CODE.
           DISPLAY "NM [" NM "]".
           EXEC SQL DROP PROCEDURE CBL_CALLCHARF END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
       SHOW-CODE.
           MOVE SQLCODE TO SHOWN-N.
           DISPLAY "SQLCODE" SHOWN-N.
           IF SQLERRML > 0
             DISPLAY SQLERRMC(1:SQLERRML)
           END-IF.
