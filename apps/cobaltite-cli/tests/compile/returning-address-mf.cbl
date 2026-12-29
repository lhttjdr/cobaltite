      * The item after GIVING is in the LINKAGE SECTION, and the program
      * sets its address: the value goes to where it is then. Only
      * subscripts count as they were before the CALL (ANSI X3.23-1985,
      * 4.3.8, page IV-18).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RETADR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W1 PIC S9(9) COMP-5 VALUE 1.
       01 W2 PIC S9(9) COMP-5 VALUE 2.
       01 W3 PIC S9(9) COMP-5 VALUE 3.
       01 GA.
          05 TA PIC S9(9) COMP-5 OCCURS 3 VALUE 1.
       01 GB.
          05 TB PIC S9(9) COMP-5 OCCURS 3 VALUE 2.
       01 I PIC 9 VALUE 2.
       01 P USAGE POINTER.
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       01 M PIC S9(9) COMP-5 GLOBAL.
       01 LG.
          05 LT PIC S9(9) COMP-5 OCCURS 3.
       PROCEDURE DIVISION.
      *    It has no address before the CALL.
           SET P TO ADDRESS OF W2.
           CALL "SETADR" USING ADDRESS OF L P GIVING L.
           DISPLAY W1 " " W2.
      *    It has another address before the CALL.
           MOVE 2 TO W2.
           SET ADDRESS OF L TO ADDRESS OF W1.
           CALL "SETADR" USING ADDRESS OF L P GIVING L.
           DISPLAY W1 " " W2.
      *    A contained program sets it.
           CALL "SETGLOB" USING W3 GIVING M.
           DISPLAY W3.
      *    Both change: the subscript of before, the address of after.
           SET ADDRESS OF LG TO ADDRESS OF GA.
           SET P TO ADDRESS OF GB.
           CALL "SETBOTH" USING ADDRESS OF LG P I GIVING LT(I).
           DISPLAY TA(1) TA(2) TA(3) " " TB(1) TB(2) TB(3) " " I.
           STOP RUN.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETGLOB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING A.
           SET ADDRESS OF M TO ADDRESS OF A.
           GOBACK GIVING 7.
       END PROGRAM SETGLOB.
       END PROGRAM RETADR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETADR.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A USAGE POINTER.
       01 B USAGE POINTER.
       PROCEDURE DIVISION USING A B.
           SET A TO B.
           GOBACK GIVING 7.
       END PROGRAM SETADR.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETBOTH.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A USAGE POINTER.
       01 B USAGE POINTER.
       01 N PIC 9.
       PROCEDURE DIVISION USING A B N.
           SET A TO B.
           MOVE 3 TO N.
           GOBACK GIVING 7.
       END PROGRAM SETBOTH.
