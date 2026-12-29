      * The item after RETURNING is in the LINKAGE SECTION, and the
      * program sets its address: the value goes to where it is then, as
      * by a MOVE when the program has come back (Enterprise COBOL 6.4
      * Language Reference, pp. 323, 401).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RETADRI.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W1 PIC S9(9) COMP-5 VALUE 1.
       01 W2 PIC S9(9) COMP-5 VALUE 2.
       01 P USAGE POINTER.
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF W2.
           CALL "SETADRI" USING ADDRESS OF L P RETURNING L.
           DISPLAY W1 " " W2.
           MOVE 2 TO W2.
           SET ADDRESS OF L TO ADDRESS OF W1.
           CALL "SETADRI" USING ADDRESS OF L P RETURNING L.
           DISPLAY W1 " " W2.
           STOP RUN.
       END PROGRAM RETADRI.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETADRI.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A USAGE POINTER.
       01 B USAGE POINTER.
       01 V PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING A B RETURNING V.
           SET A TO B.
           MOVE 7 TO V.
           GOBACK.
       END PROGRAM SETADRI.
