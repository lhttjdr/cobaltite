      * ADDRESS OF two records passed to a program of another file, which gives both one address (HRLHLHPDF804): address.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. PASSED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X VALUE "A".
       LINKAGE SECTION.
       01 LK PIC X.
       01 LK2 PIC X.
       PROCEDURE DIVISION.
           CALL "GIVES" USING BY REFERENCE ADDRESS OF LK
              ADDRESS OF LK2.
           MOVE "Q" TO LK.
           DISPLAY LK2 A.
           STOP RUN.
