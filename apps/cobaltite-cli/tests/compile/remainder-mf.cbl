      * REMAINDER"1", the default of Micro Focus, computes the remainder
      * with the quotient as its item has it (HRCDRHCDIR96), also when
      * compiled.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REMAINS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Q PIC 9.
       01 QS PIC S9.
       01 QE PIC Z.
       01 R PIC S999.
       PROCEDURE DIVISION.
           DIVIDE -7 BY 2 GIVING Q REMAINDER R
           DISPLAY Q " " R
           DIVIDE 100 BY 3 GIVING Q REMAINDER R
           DISPLAY Q " " R
           DIVIDE -100 BY 3 GIVING QS REMAINDER R
           DISPLAY QS " " R
           DIVIDE 100 BY 3 GIVING QE REMAINDER R
           DISPLAY QE " " R
           DIVIDE 20 BY 3 GIVING Q ROUNDED REMAINDER R
           DISPLAY Q " " R
           STOP RUN.
