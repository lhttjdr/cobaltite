      $SET ARITHMETIC"OSVS"
      * ARITHMETIC"OSVS" (HRLHLPDF603S005): the intermediate results of
      * IBM VS COBOL for OS/VS, GC26-3857-3 Appendix D, pp. 419-421.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. T.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9V99 VALUE 1.11.
       01 B PIC 9V99 VALUE 1.11.
       01 C PIC 9 VALUE 3.
       01 D PIC 9 VALUE 2.
       01 X PIC 99V99.
       01 Y PIC 9V99.
       01 L PIC 9(18) VALUE 123456789012345678.
       01 Z PIC 9(18).
       01 G PIC 9(9)V9(9) VALUE 0.000000001.
       01 H PIC 9(4)V9(9) VALUE 0.000000001.
       01 S PIC V9(18).
       01 CB PIC 9 COMP VALUE 3.
       01 DB PIC 9 COMP VALUE 2.
       01 YB PIC 9V99 COMP VALUE 0.
       01 RB PIC 9V99 COMP VALUE 0.
       01 DQ PIC 9V9(5) COMP VALUE 1.5.
       01 YP PIC 9(2)V9(16) COMP.
       01 P PIC S9(3)V9 COMP-3 VALUE -12.5.
       01 Q PIC S9(5)V99.
       PROCEDURE DIVISION.
      * p. 420: a quotient has dmax decimals.
           COMPUTE X = A * B / C * 100
           DISPLAY X
      * p. 420: a literal counts with its value.
           COMPUTE Z = L * 1
           DISPLAY Z
      * Figure 105 (p. 421) cuts the decimals of G * H to 17.
           IF G * H = 0
               DISPLAY "CUT"
           ELSE
               DISPLAY "KEPT"
           END-IF
      * The last operation stores into the receiver itself (p. 420).
           COMPUTE S = G * H
           DISPLAY S
           COMPUTE Y ROUNDED = D / C
           DISPLAY Y
           COMPUTE Y = D / C + 0
           DISPLAY Y
           COMPUTE X = A ** 2 + 1
           DISPLAY X
      * p. 419: a single pair into a COMP item under TRUNC.
           COMPUTE YB = DB / CB
           DISPLAY YB
           ADD DB TO YB
           DISPLAY YB
      * p. 419: DQ ** 3 is a single pair; p. 170: the remainder.
           COMPUTE YP = DQ ** 3
           DISPLAY YP
           DIVIDE DB BY CB GIVING YB REMAINDER RB
           DISPLAY YB " " RB
           ADD A B TO X
           DISPLAY X
           COMPUTE Q = P * A - D / C
           DISPLAY Q
           SUBTRACT A FROM P GIVING Q
           DISPLAY Q
           STOP RUN.
