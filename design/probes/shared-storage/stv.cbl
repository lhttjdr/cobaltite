       IDENTIFICATION DIVISION.
       PROGRAM-ID. STV.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 T. 05 E PIC X OCCURS 9 INDEXED BY IX.
       01 S PIC X VALUE "N".
          88 S-YES VALUE "Y".
       01 I1 USAGE INDEX.
       01 N PIC 9 VALUE 2.
       01 M PIC 9.
       PROCEDURE DIVISION.
           SET IX TO 1
           SET IX UP BY 1
           SET IX UP BY N
           SET IX DOWN BY 1
           SET IX TO IX
           SET I1 TO IX
           SET I1 TO I1
           SET IX TO I1
           SET S-YES TO TRUE
           SET M TO IX
           DISPLAY S M
           GOBACK.
