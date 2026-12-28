       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST106.
      * PST106: TYPE_CODE=ANSI: TYPE of NUMBER, VARCHAR2, CHAR, DATE
      * columns. Expected: refused where it runs: Table 10-1 has codes
      * for the ANSI types, no page says which of them a column of
      * Oracle gets (G 10.2, 10-3, 10-12; searched:
      * docs/using/input/databases.md (G 10.2 to 26, Pro*C 19)).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 SQLCODE PIC S9(9) COMP.
       01 TYP PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS106'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS106 (A NUMBER(5), B VARCHAR2(9),
             C CHAR(3), D DATE) END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL PREPARE S FROM 'SELECT A, B, C, D FROM CBL_PS106'
             END-EXEC.
           EXEC SQL DESCRIBE OUTPUT S USING DESCRIPTOR 'out' END-EXEC.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 2 :TYP = TYPE END-EXEC.
           MOVE TYP TO E1.
           DISPLAY "varchar2" E1.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 3 :TYP = TYPE END-EXEC.
           MOVE TYP TO E1.
           DISPLAY "char" E1.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 4 :TYP = TYPE END-EXEC.
           MOVE TYP TO E1.
           DISPLAY "date" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS106 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
