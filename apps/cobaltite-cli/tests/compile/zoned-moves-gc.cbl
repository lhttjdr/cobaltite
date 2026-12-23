      * run.zoned-moves of GnuCOBOL: the characters of DISPLAY numbers which are not
      * digits, as cobc 3.2 moves them (measured 2026-12-23), compiled as run does it.
      * The lines of zoned-moves-gc.shows are those of cobc 3.2.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ZMOVES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X3 PIC X(3).
       01 U3 REDEFINES X3 PIC 999.
       01 XS PIC X(3).
       01 S3 REDEFINES XS PIC S999.
       01 XV PIC X(3).
       01 UV REDEFINES XV PIC 9V99.
       01 XL PIC X(4).
       01 LS REDEFINES XL PIC S999 SIGN LEADING SEPARATE.
       01 T1 PIC X(4).
       01 A4 REDEFINES T1 PIC 9999.
       01 T2 PIC X(2).
       01 A2 REDEFINES T2 PIC 99.
       01 T3 PIC X(4).
       01 S4 REDEFINES T3 PIC S9999.
       01 T4 PIC X(5).
       01 L4 REDEFINES T4 PIC S9999 SIGN LEADING SEPARATE.
       01 T5 PIC X(5).
       01 R4 REDEFINES T5 PIC S9999 SIGN TRAILING SEPARATE.
       01 T6 PIC X(4).
       01 O4 REDEFINES T6 PIC S9999 SIGN LEADING.
       01 T7 PIC X(4).
       01 V4 REDEFINES T7 PIC 99V99.
       01 T8 PIC X(3).
       01 A3 REDEFINES T8 PIC 999.
       01 B4 PIC 9(4) BINARY.
       01 T9 PIC X(3).
       01 S9 REDEFINES T9 PIC S999.
       01 T0 PIC X(3).
       01 O3 REDEFINES T0 PIC S999 SIGN LEADING.
       01 XE PIC XBXXX.
       01 TB.
         02 ZT PIC X(3) OCCURS 3.
       01 TR REDEFINES TB.
         02 ZS PIC S999 OCCURS 3.
       01 I PIC 9.
       PROCEDURE DIVISION.
           MOVE '12A' TO X3.
           MOVE U3 TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           MOVE ' 1 ' TO X3.
           MOVE U3 TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           MOVE '-12' TO X3.
           MOVE U3 TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           MOVE '12y' TO X3.
           MOVE U3 TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           MOVE '12y' TO XS.
           MOVE S3 TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           DISPLAY XS.
           MOVE '12:' TO XS.
           MOVE S3 TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           DISPLAY XS.
           MOVE '1A2' TO XS.
           MOVE S3 TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           DISPLAY XS.
           MOVE ' 1 ' TO XS.
           MOVE S3 TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           DISPLAY XS.
           MOVE '-1A2' TO XL.
           MOVE LS TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           DISPLAY XL.
           MOVE '*012' TO XL.
           MOVE LS TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           DISPLAY XL.
           MOVE '1A2' TO XV.
           MOVE UV TO A4 A2 S4 L4 R4 O4 V4 A3 B4.
           DISPLAY T1
             ' ' T2
             ' ' T3
             ' ' T4
             ' ' T5
             ' ' T6
             ' ' T7
             ' ' T8
             ' ' B4.
           MOVE '-12A' TO XL.
           MOVE LS TO S9 O3.
           DISPLAY T9 ' ' T0.
           MOVE '-12 ' TO XL.
           MOVE LS TO S9 O3.
           DISPLAY T9 ' ' T0.
           MOVE '-A12' TO XL.
           MOVE LS TO S9 O3.
           DISPLAY T9 ' ' T0.
           MOVE '-000' TO XL.
           MOVE LS TO S9 O3.
           DISPLAY T9 ' ' T0.
           MOVE '12:' TO XS.
           MOVE S3 TO S9.
           DISPLAY T9 ' ' XS.
           MOVE ' 1 ' TO X3.
           MOVE U3 TO A3.
           DISPLAY '[' T8 ']'.
           MOVE '12:' TO XS.
           MOVE S3 TO XE.
           DISPLAY XE ' ' XS.
           MOVE '12:45:78:' TO TB.
           MOVE 2 TO I.
           MOVE ZS(I) TO A4.
           DISPLAY TB ' ' T1.
           STOP RUN.
