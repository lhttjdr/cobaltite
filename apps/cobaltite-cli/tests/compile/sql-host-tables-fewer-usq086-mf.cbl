      $SET SQL(GEN-SQLCA)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SQLFEWER.
      * SELECT INTO host tables of OpenESQL with fewer rows than the
      * elements it is for: USQ086, refused at the default, 0 and
      * 00000 with no warning at unguaranteed, SQLERRD(3) the rows
      * given, and the later elements keep what they had (SELECT
      * INTO, HRDBRHESQL0T of Visual COBOL 11.0).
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
