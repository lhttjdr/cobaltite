       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
      $REGION Data items
       01 B PIC X.
      $REGION
       01 C PIC X.
      $END-REGION
      $END-REGION
       PROCEDURE DIVISION.
           DISPLAY B C.
           STOP RUN.
