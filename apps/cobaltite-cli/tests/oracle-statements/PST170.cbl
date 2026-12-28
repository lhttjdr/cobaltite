       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST170.
      * PST170: indicators in a PL/SQL block: -1 in, NULL out, a value
      * out. Expected: NULL in the block; -1; 0 (G 10.2, 6-2).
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
       01 A PIC S9(4) COMP VALUE 5.
       01 IA PIC S9(4) COMP VALUE -1.
       01 B PIC S9(4) COMP VALUE 6.
       01 IB PIC S9(4) COMP VALUE 0.
       01 X PIC X(3) VALUE SPACES.
       01 IX PIC S9(4) COMP VALUE 9.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL EXECUTE BEGIN IF :A:IA IS NULL THEN :X:IX := 'abc';
             END IF; :B:IB := NULL; END; END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           DISPLAY X ".".
           MOVE IX TO E1.
           DISPLAY "value" E1.
           MOVE IB TO E1.
           DISPLAY "null" E1.
           GO TO FINISH.
       FINISH.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
