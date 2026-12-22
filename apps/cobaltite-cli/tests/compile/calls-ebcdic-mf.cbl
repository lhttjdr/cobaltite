      $SET CHARSET"EBCDIC"
      * CHARSET"EBCDIC" of Micro Focus (HRCDRHCDIR1T): what the
      * description of the input gives, `parm` and what a program which
      * is not there sets, is EBCDIC as all data (prnals 8.11 of Server
      * Express 2.0): texts converted, zoned digits F0-F9 with the sign
      * of IBM, packed and binary numbers as they are.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CALLSE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(4).
       01 N PIC S9(3).
       01 NX REDEFINES N PIC X(3).
       01 P PIC S9(3) COMP-3.
       01 PX REDEFINES P PIC X(2).
       01 B PIC S9(4) COMP.
       01 BX REDEFINES B PIC X(2).
       01 G.
          05 G1 PIC X(2).
          05 G2 PIC 9(2).
       01 E PIC ZZ9.
       01 EX REDEFINES E PIC X(3).
       LINKAGE SECTION.
       01 L.
          05 LL PIC S9(4) COMP.
          05 LC PIC X(10).
       PROCEDURE DIVISION USING L.
           IF LL = 4 AND LC(1:4) = X'C16BF4F2' DISPLAY 'PARM' END-IF
           DISPLAY LC(1:LL)
           CALL 'SUB' USING A N P B G E
           IF A = X'C1C24040' DISPLAY 'TEXT' END-IF
           IF NX = X'F0F1D2' DISPLAY 'ZONED' END-IF
           IF PX = X'012D' DISPLAY 'PACKED' END-IF
           IF BX = X'0102' DISPLAY 'BINARY' END-IF
           IF G = X'E7E8F1F2' AND G2 = 12 DISPLAY 'GROUP' END-IF
           IF EX = X'40F4F2' DISPLAY 'EDITED' END-IF
           IF RETURN-CODE = 4 DISPLAY 'CODE' END-IF
           DISPLAY A '|' G '|' E
           MOVE 0 TO RETURN-CODE
           STOP RUN.
