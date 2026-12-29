       IDENTIFICATION DIVISION.
       PROGRAM-ID. ORAHOSTLONGA.
      * Pro*COBOL with a database: a NUMBER of 39 or 40 digits in an
      * ANSI descriptor (Programmer's Guide 10.2, 4-5, 10-12).
      * PHV-222.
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
       01 USR PIC X(9) VALUE "COBALTITE".
       01 PWD PIC X(9) VALUE "COBALTITE".
       01 E PIC -(6)9.9(4).
       01 C-ED PIC -(6)9.
       01 B PIC S9(3)V9(4) COMP-3.
       01 N PIC S9(9) COMP.
       01 T3 PIC S9(9) COMP VALUE 3.
       01 L4 PIC S9(9) COMP VALUE 4.
       01 STMT PIC X(40) VALUE "SELECT 2 / 3, -12 / 7 FROM DUAL".
       PROCEDURE DIVISION.
       MAIN-P.
           EXEC SQL CONNECT :USR IDENTIFIED BY :PWD END-EXEC.
           EXEC SQL DELETE FROM (SELECT K, V FROM (SELECT 1 K, 1 V
             FROM DUAL) MODEL DIMENSION BY (K) MEASURES (V)
             RULES (V[2] = V[1])) END-EXEC.
      * 10-4, 10-12: the value stays in the descriptor, and GET gives it
      * to a DECIMAL and to an INTEGER, cut.
           EXEC SQL ALLOCATE DESCRIPTOR 'out' END-EXEC.
           EXEC SQL PREPARE S1 FROM :STMT END-EXEC.
           EXEC SQL DECLARE C1 CURSOR FOR S1 END-EXEC.
           EXEC SQL OPEN C1 END-EXEC.
           EXEC SQL DESCRIBE OUTPUT S1 USING DESCRIPTOR 'out' END-EXEC.
           EXEC SQL SET DESCRIPTOR 'out' VALUE 2 TYPE = :T3,
             LENGTH = :L4, DATA = :N END-EXEC.
           EXEC SQL FETCH C1 INTO DESCRIPTOR 'out' END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 1 :B = DATA END-EXEC.
           EXEC SQL GET DESCRIPTOR 'out' VALUE 2 :N = DATA END-EXEC.
           MOVE SQLCODE TO C-ED. DISPLAY "# " C-ED.
           MOVE B TO E. DISPLAY "#" E.
           MOVE N TO E. DISPLAY "#" E.
           EXEC SQL CLOSE C1 END-EXEC.
           EXEC SQL COMMIT WORK RELEASE END-EXEC.
           STOP RUN.
