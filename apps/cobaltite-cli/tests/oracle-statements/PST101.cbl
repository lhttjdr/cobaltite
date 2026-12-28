       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST101.
      * PST101: DESCRIBE OUTPUT: COUNT, NAME, TYPE, LENGTH, PRECISION,
      * SCALE, NULLABLE; an item beyond COUNT. Expected: those of the
      * columns with the codes of Oracle; no data found (G 10.2, 10-11,
      * 10-12).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
           EXEC SQL INCLUDE SQLCA END-EXEC.
           EXEC SQL BEGIN DECLARE SECTION END-EXEC.
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 ROWCNT PIC S9(9) COMP.
           EXEC SQL END DECLARE SECTION END-EXEC.
       01 E1 PIC -(8)9.
       01 E2 PIC -(8)9.
       01 CNT PIC S9(9) COMP.
       01 TYP PIC S9(9) COMP.
       01 LEN PIC S9(9) COMP.
       01 PRC PIC S9(9) COMP.
       01 SCA PIC S9(9) COMP.
       01 NUL PIC S9(9) COMP.
       01 NAM PIC X(10).
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS101'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS101 (AMOUNT NUMBER(7, 2) NOT
             NULL, NAME VARCHAR2(12)) END-EXEC.
           EXEC SQL ALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL PREPARE S FROM 'SELECT AMOUNT, NAME FROM CBL_PS101'
             END-EXEC.
           EXEC SQL DESCRIBE OUTPUT S USING DESCRIPTOR 'out' END-EXEC.
           EXEC SQL GET DESCRIPTOR 'out' :CNT = COUNT END-EXEC.
           MOVE CNT TO E1.
           DISPLAY "count" E1.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 1 :NAM = NAME, :TYP =
             TYPE, :PRC = PRECISION, :SCA = SCALE, :NUL = NULLABLE
             END-EXEC.
           DISPLAY NAM ".".
           MOVE TYP TO E1.
           DISPLAY "type" E1.
           MOVE PRC TO E1.
           DISPLAY "precision" E1.
           MOVE SCA TO E1.
           DISPLAY "scale" E1.
           MOVE NUL TO E1.
           DISPLAY "nullable" E1.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 2 :NAM = NAME, :TYP =
             TYPE, :LEN = LENGTH, :NUL = NULLABLE END-EXEC.
           DISPLAY NAM ".".
           MOVE TYP TO E1.
           DISPLAY "type" E1.
           MOVE LEN TO E1.
           DISPLAY "length" E1.
           MOVE NUL TO E1.
           DISPLAY "nullable" E1.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 3 :TYP = TYPE END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "beyond" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS101 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
