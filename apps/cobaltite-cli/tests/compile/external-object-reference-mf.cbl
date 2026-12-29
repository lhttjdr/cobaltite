      * An object reference of an EXTERNAL record is null when its
      * storage is allocated (HRLHLHPDF40R); a pointer has the bytes of
      * DEFAULTBYTE, as in other records.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXTOBJ.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 XO OBJECT REFERENCE EXTERNAL.
       01 G EXTERNAL.
          05 A PIC X(3).
          05 T OCCURS 2.
             10 B PIC X.
             10 O OBJECT REFERENCE.
          05 P POINTER.
          05 Z PIC X(2).
       PROCEDURE DIVISION.
           IF XO = NULL DISPLAY "XO NULL" END-IF.
           IF O(1) = NULL AND O(2) = NULL DISPLAY "O NULL" END-IF.
           IF A = SPACES AND B(1) = SPACE AND B(2) = SPACE
              AND Z = SPACES DISPLAY "SPACES" END-IF.
           IF P NOT = NULL DISPLAY "P NOT NULL" END-IF.
           CALL "LATER".
           STOP RUN.
       END PROGRAM EXTOBJ.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. LATER.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Y EXTERNAL.
          05 C PIC X.
          05 YO OBJECT REFERENCE.
       PROCEDURE DIVISION.
           IF YO = NULL AND C = SPACE DISPLAY "LATER" END-IF.
           GOBACK.
       END PROGRAM LATER.
