       IDENTIFICATION DIVISION.
       PROGRAM-ID. DESCL.
      * The length of parm counts the bytes of Shift_JIS, the
      * encoding of the source (GUID-12D27CD2): 11000 kanji have 22000
      * bytes, and fit into a halfword, though they have 33000 in
      * UTF-8.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P.
          05 L PIC S9(4) COMP.
          05 T PIC X(22000).
       PROCEDURE DIVISION USING P.
           IF L = 22000 AND T(21999:2) = "“ú"
               DISPLAY "PARM 22000"
           END-IF
           STOP RUN.
