      * The program has RETURNING in its header: its item is the storage
      * of the item after RETURNING of the CALL, taken at the CALL
      * (HRLHLHDPF602). The address which the program sets then does
      * not count for the value.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RETHDR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W1 PIC S9(9) COMP-5 VALUE 1.
       01 W2 PIC S9(9) COMP-5 VALUE 2.
       01 P USAGE POINTER.
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           SET ADDRESS OF L TO ADDRESS OF W1.
           SET P TO ADDRESS OF W2.
           CALL "SETADR" USING ADDRESS OF L P RETURNING L.
           DISPLAY W1 " " W2.
      *    L is where the program has set it.
           DISPLAY L.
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
           SET A TO B.
           MOVE 7 TO R.
           GOBACK.
       END PROGRAM SETADR.
