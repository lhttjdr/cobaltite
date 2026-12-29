       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST367.
      * PST367: DESCRIBE BIND VARIABLES of a statement with one
      * place-holder, with SQLDNUM 3.
      * Expected: the types of all three are 0, and the lengths of the
      * names are 5, 0 and 0: DESCRIBE sets the tables as far as SQLDNUM
      * (Programmer's Guide 10.2, 11-11, Figure 11-5 on 11-23).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
       01 DBN PIC X(10).
       01 N PIC S9(4) COMP.
       01 BNDDSC.
          05 SQLDNUM PIC S9(9) COMP.
          05 SQLDFND PIC S9(9) COMP.
          05 BNDDVAR OCCURS 3 TIMES.
             10 BNDDV PIC S9(9) COMP.
             10 BNDDFMT PIC S9(9) COMP.
             10 BNDDVLN PIC S9(9) COMP.
             10 BNDDFMTL PIC S9(4) COMP.
             10 BNDDVTYP PIC S9(4) COMP.
             10 BNDDI PIC S9(9) COMP.
             10 BNDDH-VNAME PIC S9(9) COMP.
             10 BNDDH-MAX-VNAMEL PIC S9(4) COMP.
             10 BNDDH-CUR-VNAMEL PIC S9(4) COMP.
             10 BNDDI-VNAME PIC S9(9) COMP.
             10 BNDDI-MAX-VNAMEL PIC S9(4) COMP.
             10 BNDDI-CUR-VNAMEL PIC S9(4) COMP.
             10 BNDDFCLP PIC S9(9) COMP.
             10 BNDDFCRCP PIC S9(9) COMP.
       01 XV.
          05 BND-DH-VNAME OCCURS 3 TIMES PIC X(10).
       01 XI.
          05 BND-DI-VNAME OCCURS 3 TIMES PIC X(10).
       01 J PIC S9(4) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS367'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS367 (K NUMBER, V VARCHAR2(10))
             END-EXEC.
           MOVE 3 TO SQLDNUM.
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3
           MOVE 10 TO BNDDH-MAX-VNAMEL(J)
           MOVE 10 TO BNDDI-MAX-VNAMEL(J)
           MOVE 9 TO BNDDVTYP(J)
           MOVE 9 TO BNDDH-CUR-VNAMEL(J)
           MOVE 9 TO BNDDI-CUR-VNAMEL(J)
           CALL "SQLADR" USING BND-DH-VNAME(J)
           BNDDH-VNAME(J)
           CALL "SQLADR" USING BND-DI-VNAME(J)
           BNDDI-VNAME(J)
           END-PERFORM.
           EXEC SQL PREPARE S1 FROM
             'DELETE FROM CBL_PS367 WHERE K < :BONUS' END-EXEC.
           EXEC SQL DESCRIBE BIND VARIABLES FOR S1 INTO BNDDSC END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "describe" E1.
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > 3
           MOVE BNDDVTYP(J) TO E1
           DISPLAY "type" E1
           MOVE BNDDH-CUR-VNAMEL(J) TO E1
           DISPLAY "name" E1
           MOVE BNDDI-CUR-VNAMEL(J) TO E1
           DISPLAY "indicator" E1
           END-PERFORM.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS367 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
