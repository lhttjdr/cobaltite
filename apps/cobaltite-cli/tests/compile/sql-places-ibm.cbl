       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLPLACES.
      * Host variables which are where they are only when the statement
      * uses them: after a table which OCCURS DEPENDING ON an item
      * which the same FETCH sets before, where a pointer says, an array
      * of a rowset, of hexadecimal floating point, and a parameter of a
      * program around the one of the statement; at last that one is
      * called without it.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN.
             10 SQLWARN0 PIC X.
          05 SQLEXT.
             10 SQLSTATE PIC X(5).
       01 G.
          05 CNT PIC 9.
          05 E PIC X OCCURS 1 TO 5 DEPENDING ON CNT.
          05 AFTER PIC X(3).
       01 W PIC X(4) VALUE ALL '-'.
       01 ROWSET.
          05 ARR PIC X(2) OCCURS 3.
       01 F COMP-2.
       LINKAGE SECTION.
       01 L-REC PIC X(4).
       PROCEDURE DIVISION.
           MOVE 5 TO CNT
           MOVE '.....' TO G(2:5)
           EXEC SQL DECLARE C1 CURSOR FOR SELECT N, A FROM NUMBERED
             END-EXEC
           EXEC SQL OPEN C1 END-EXEC
           EXEC SQL FETCH C1 INTO :CNT, :AFTER END-EXEC
           DISPLAY '[' G ']'
           EXEC SQL FETCH C1 INTO :CNT, :AFTER END-EXEC
           DISPLAY '[' G ']' SQLCODE
           EXEC SQL SELECT A INTO :AFTER FROM TWO END-EXEC
           DISPLAY '[' G ']'
           SET ADDRESS OF L-REC TO ADDRESS OF W
           EXEC SQL SELECT A INTO :L-REC FROM THREE END-EXEC
           DISPLAY '[' W ']'
           EXEC SQL DECLARE C2 CURSOR WITH ROWSET POSITIONING
             FOR SELECT A FROM PAIRS END-EXEC
           EXEC SQL OPEN C2 END-EXEC
           EXEC SQL FETCH NEXT ROWSET FROM C2 FOR 3 ROWS INTO :ARR
             END-EXEC
           DISPLAY ROWSET '|' SQLERRD(3)
           EXEC SQL SELECT F INTO :F FROM FLOATS END-EXEC
           EXEC SQL INSERT INTO KEPT VALUES (:F) END-EXEC
           DISPLAY SQLCODE
           CALL 'OUTER' USING W
           DISPLAY 'BACK ' W
           CALL 'OUTER'
           STOP RUN.
       END PROGRAM SQLPLACES.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L GLOBAL PIC X(4).
       PROCEDURE DIVISION USING L.
           CALL 'INNER'
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
          05 SQLWARN.
             10 SQLWARN0 PIC X.
          05 SQLEXT.
             10 SQLSTATE PIC X(5).
       PROCEDURE DIVISION.
           EXEC SQL SELECT A INTO :L FROM OUTSIDE END-EXEC
           DISPLAY 'INNER ' L
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM OUTER.
