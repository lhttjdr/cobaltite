      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLHOST.
      * SELECT INTO host tables of OpenESQL with more rows than the
      * elements it is for (SELECT INTO, ahi1742952516498 of Visual
      * COBOL 11.0/12.0): the first n rows, SQLCODE +1, SQLSTATE
      * 21000, SQLWARN4 W and SQLERRD(3) n (The SQLCA Data
      * Structure, iaf1742952518103 of Visual COBOL 12.0).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       77 SQLSTATE PIC X(5).
       01 SQLCODE PIC S9(9) COMP-5.
       01 NUMS.
          05 NUM PIC S9(4) COMP OCCURS 3.
       01 C PIC -(4)9.
       01 R PIC -(4)9.
       01 D1 PIC 9(4).
       01 D2 PIC 9(4).
       01 D3 PIC 9(4).
       PROCEDURE DIVISION.
           MOVE 9 TO NUM(3)
           EXEC SQL SELECT K INTO :NUM FROM T END-EXEC
           MOVE SQLCODE TO C
           MOVE SQLERRD(3) TO R
           MOVE NUM(1) TO D1
           MOVE NUM(2) TO D2
           MOVE NUM(3) TO D3
           DISPLAY 'OUT ' C ' ' SQLSTATE ' [' SQLWARN4 '] ' R
           DISPLAY 'NUM ' D1 ' ' D2 ' ' D3
           STOP RUN.
