      * As returning-address-header-mf, and the item has no address
      * before the CALL: there is no storage for the item of the program
      * (HRLHLHDPF602), so the run ends before it is entered.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RETHDR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W2 PIC S9(9) COMP-5 VALUE 2.
       01 P USAGE POINTER.
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF W2.
           DISPLAY "A".
           CALL "SETADR" USING ADDRESS OF L P RETURNING L.
           DISPLAY "B".
           STOP RUN.
       END PROGRAM RETHDR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETADR.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A USAGE POINTER.
       01 B USAGE POINTER.
       01 R PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING A B RETURNING R.
           DISPLAY "CALLED".
           SET A TO B.
           MOVE 7 TO R.
           GOBACK.
       END PROGRAM SETADR.
