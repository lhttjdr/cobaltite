      * The SCREEN SECTION by the rules of GnuCOBOL. The screens are
      * cases of the groups i, j, k, l and q of tools/screens/cases.txt:
      * FROM, TO and USING with their clauses, moving between fields
      * with the keys of the cursor, numbers typed, and a field which
      * is FROM one item and TO another.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SECTIONS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE 'abc'.
       01 N PIC 9(3) VALUE 7.
       01 B PIC X(3).
       01 D PIC X(3).
       01 V PIC 9(3)V99 VALUE 0.
       01 X2 PIC X(2) VALUE 'xy'.
       01 B2 PIC X(2) VALUE 'b1'.
       01 C2 PIC X(2) VALUE 'c1'.
       SCREEN SECTION.
       01 I1.
          05 VALUE 'Name' LINE 2 COLUMN 3.
          05 PIC X(5) USING A LINE 2 COLUMN 10.
          05 PIC ZZ9 FROM N LINE 3 COL 10.
          05 PIC X(4) TO A LINE 4 COL 10.
          05 VALUE 'end'.
       01 J1.
          05 PIC X(3) TO B LINE 6 COL 2.
          05 PIC X(3) USING B LINE 7 COL 2 SECURE.
          05 PIC 9(3) TO B LINE 8 COL 2.
          05 PIC X(3) FROM B LINE 9 COL 2.
       01 K1.
          05 PIC X(3) USING B LINE 11 COL 2.
          05 PIC X(3) USING B LINE 11 COL 12.
          05 PIC X(3) USING D LINE 13 COL 2.
          05 PIC X(3) USING D LINE 13 COL 12.
       01 L1.
          05 PIC 9(3)V99 USING V LINE 15 COL 2.
       01 Q1.
          05 PIC X(2) FROM B2 TO X2 LINE 17 COL 6.
          05 PIC X(2) FROM C2 TO X2 LINE 18 COL 6.
       PROCEDURE DIVISION.
           DISPLAY I1.
           ACCEPT I1. DISPLAY '[' A ']' UPON SYSERR.
           DISPLAY 'zzzzzzzz' AT 0601. DISPLAY 'zzzzzzzz' AT 0701.
           MOVE 'abc' TO B.
           DISPLAY J1.
           ACCEPT K1. DISPLAY '[' B D ']' UPON SYSERR.
           ACCEPT L1. DISPLAY '[' V ']' UPON SYSERR.
           ACCEPT Q1. DISPLAY '[' X2 ']' UPON SYSERR.
           STOP RUN.
