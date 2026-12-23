      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. GENSQLCA.
      * T0325: GEN-SQLCA of OpenESQL with the program's own SQLCODE
      * and SQLSTATE, which get the values of the SQLCA after each
      * statement (BKDBDBESQLS015, GUID-F3AFCCF2).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       77 SQLSTATE PIC X(5).
       01 SQLCODE PIC S9(9) COMP-5.
       01 C PIC -(4)9.
       PROCEDURE DIVISION.
           MOVE 99 TO SQLCODE
           MOVE 'XXXXX' TO SQLSTATE
           EXEC SQL UPDATE T SET A = 1 END-EXEC
           MOVE SQLCODE TO C
           DISPLAY C '|' SQLSTATE '|' SQLCA(132:5)
           EXEC SQL DELETE FROM T END-EXEC
           MOVE SQLCODE TO C
           DISPLAY C '|' SQLSTATE '|' SQLCA(132:5)
           MOVE SQLERRD(3) TO C
           DISPLAY C
           STOP RUN.
