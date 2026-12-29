      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLDESC.
      * DESCRIBE CURSOR of OpenESQL with the answers of a description
      * (elf1742952514882 of Enterprise Developer 12.0): the columns
      * of the open cursor, before and after a FETCH; after GET NEXT
      * RESULT SET by an answer of its own; -19701 without a
      * connection.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCODE PIC S9(9) COMP-5.
       01 D PIC X(5).
       01 I PIC 99.
       01 SQLDA.
          05 SQLDAID PIC X(8).
          05 SQLDABC PIC S9(9) COMP-5.
          05 SQLN PIC S9(4) COMP-5 VALUE 5.
          05 SQLD PIC S9(4) COMP-5.
          05 SQLVAR OCCURS 5.
             10 SQLTYPE PIC S9(4) COMP-5.
             10 SQLLEN PIC S9(4) COMP-5.
             10 SQLDATA PIC S9(9) COMP-5.
             10 SQLIND PIC S9(9) COMP-5.
             10 SQLNAME.
                49 SQLNAMEL PIC S9(4) COMP-5.
                49 SQLNAMEC PIC X(30).
       PROCEDURE DIVISION.
           EXEC SQL DECLARE C1 CURSOR FOR
               SELECT A FROM T; SELECT B, C FROM U; END-EXEC
           EXEC SQL CONNECT TO 'D' AS A END-EXEC
           EXEC SQL OPEN C1 END-EXEC
           PERFORM DESCRIBED
           EXEC SQL FETCH C1 INTO :D END-EXEC
           DISPLAY D
           PERFORM DESCRIBED
           EXEC SQL GET NEXT RESULT SET FOR C1 END-EXEC
           PERFORM DESCRIBED
           EXEC SQL DISCONNECT ALL END-EXEC
           EXEC SQL DESCRIBE CURSOR C1 INTO :SQLDA END-EXEC
           IF SQLCODE = -19701 DISPLAY 'NO CONNECTION' END-IF
           STOP RUN.
       DESCRIBED.
           MOVE 0 TO SQLD
           EXEC SQL DESCRIBE CURSOR C1 INTO :SQLDA END-EXEC
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > SQLD
               DISPLAY SQLNAMEC(I)(1:1)
               IF SQLTYPE(I) = 453 DISPLAY 'TEXT' END-IF
               IF SQLTYPE(I) = 496 DISPLAY 'INTEGER' END-IF
           END-PERFORM.
