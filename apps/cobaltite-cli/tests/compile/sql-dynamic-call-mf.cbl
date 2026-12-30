      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLDYNC.
      * A call of a stored procedure in dynamic SQL of OpenESQL with
      * the answers of a description (cdz1742952471651 of Visual COBOL
      * 12.0): OUT at EXECUTE, and at CLOSE of its cursor
      * (HRDBRHESQL0L of 11.0).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 STMT PIC X(40).
       01 N PIC S9(4) COMP-5 VALUE 4.
       01 D PIC X(5) VALUE 'OLD'.
       PROCEDURE DIVISION.
           MOVE '{call P(?, ? out)}' TO STMT
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC
           EXEC SQL EXECUTE S1 USING :N, :D END-EXEC
           DISPLAY D
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC
           MOVE 5 TO N
           EXEC SQL OPEN C1 USING :N, :D END-EXEC
           DISPLAY D
           EXEC SQL CLOSE C1 END-EXEC
           DISPLAY D
           STOP RUN.
