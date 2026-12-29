       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST236.
      * PST236: WHENEVER DO PERFORM of a section with a GO TO in it,
      * which the program performs too. Expected: both run the section
      * as PERFORM does, and go on after the statement (Programmer's
      * Guide 10.2, 8-12, 8-13).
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
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN EXECUTE IMMEDIATE
             'DROP TABLE CBL_PS236'; EXCEPTION WHEN OTHERS THEN NULL;
             END; END-EXEC.
           EXEC SQL CREATE TABLE CBL_PS236 (K NUMBER PRIMARY KEY, V
             VARCHAR2(10)) END-EXEC.
           EXEC SQL WHENEVER SQLERROR DO PERFORM ERR-PART END-EXEC.
           EXEC SQL INSERT INTO CBL_PS236 VALUES (NULL, 'b') END-EXEC.
           DISPLAY "after one".
           PERFORM ERR-PART.
           DISPLAY "after two".
           EXEC SQL INSERT INTO CBL_PS236 VALUES (NULL, 'c') END-EXEC.
           DISPLAY "after three".
           GO TO FINISH.
           ERR-PART SECTION.
           PART-ONE.
           DISPLAY "one".
           GO TO PART-THREE.
           PART-TWO.
           DISPLAY "two".
           PART-THREE.
           DISPLAY "three".
           LAST-PART SECTION.
           GO TO FINISH.
       FINISH.
           EXEC SQL ROLLBACK END-EXEC.
           EXEC SQL DROP TABLE CBL_PS236 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
