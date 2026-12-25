       IDENTIFICATION DIVISION.
       PROGRAM-ID. DESCP.
      * A program in EUC-JP gets the values of `parameters` in the
      * bytes of EUC-JP, as its literals (GUID-12D27CD2): 日本語 fills
      * PIC X(6), and so does the value for ACCEPT (HRLHLHPDF801).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(6).
       LINKAGE SECTION.
       01 P.
          05 T PIC X(6).
          05 U PIC X(4).
       01 Q PIC X(4).
       PROCEDURE DIVISION USING P Q.
           IF T = "日本語" AND U = SPACES AND Q = "日本"
               DISPLAY "PARAMETERS"
           END-IF
           ACCEPT A
           IF A = "日本語" DISPLAY "ACCEPT" END-IF
           STOP RUN.
