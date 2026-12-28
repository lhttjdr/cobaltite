       IDENTIFICATION DIVISION.
       PROGRAM-ID. PST087.
      * PST087: a dynamic block with input and output in USING.
      * Expected: the outputs are assigned (G 10.2, 9-22).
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
       01 B PIC S9(4) COMP VALUE 0.
       01 X PIC X(6) VALUE SPACES.
       PROCEDURE DIVISION.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL PREPARE S1 FROM
             'BEGIN :B := :A * 2; :X := ''done''; END;' END-EXEC.
           EXEC SQL EXECUTE S1 USING :B, :A, :X END-EXEC.
           MOVE SQLCODE TO E1.
           DISPLAY "block" E1.
           MOVE B TO E1.
           DISPLAY "b" E1.
           DISPLAY X ".".
           GO TO FINISH.
       FINISH.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
