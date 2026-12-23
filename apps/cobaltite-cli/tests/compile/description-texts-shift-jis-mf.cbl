       IDENTIFICATION DIVISION.
       PROGRAM-ID. DESCT.
      * A program in Shift_JIS gets the texts of the description in
      * the bytes of Shift_JIS, as its literals (GUID-12D27CD2): parm,
      * whose length counts them; the values for ACCEPT (HRLHLHPDF801);
      * an environment variable (HRLHLHPDF80D); what a program which
      * is not there sets (HRLHLHPDF902); an argument (HRLHLHPDF801).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(6).
       01 V PIC X(6).
       01 W PIC X(6).
       01 X PIC X(4).
       01 G PIC X(6).
       LINKAGE SECTION.
       01 P.
          05 L PIC S9(4) COMP.
          05 T PIC X(10).
       PROCEDURE DIVISION USING P.
           IF L = 6 AND T(1:6) = "日本語" DISPLAY "PARM 6" END-IF
           ACCEPT A
           IF A = "日本語" DISPLAY "ACCEPT" END-IF
           DISPLAY "NAME" UPON ENVIRONMENT-NAME
           ACCEPT V FROM ENVIRONMENT-VALUE
           IF V = "日本語" DISPLAY "ENVIRONMENT" END-IF
           CALL "SUB" USING W X
           IF W = "日本語" AND X = "日本" DISPLAY "CALL" END-IF
           ACCEPT G FROM ARGUMENT-VALUE
           IF G = "日本語" DISPLAY "ARGUMENT" END-IF
           STOP RUN.
