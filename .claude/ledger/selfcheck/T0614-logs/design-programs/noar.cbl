       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOAR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(15)V9(3) VALUE 2. 01 B PIC 9(15)V9(3) VALUE 3.
       01 R PIC 9(9)V99. 01 D PIC 99.
       PROCEDURE DIVISION.
       MAIN-P.
           COMPUTE R = (A + B - 1) * 2. 
           COMPUTE R = A * B.
           COMPUTE R = A / B.
           DIVIDE A BY B GIVING R REMAINDER D.
           COMPUTE R = B ** 2.
           STOP RUN.
