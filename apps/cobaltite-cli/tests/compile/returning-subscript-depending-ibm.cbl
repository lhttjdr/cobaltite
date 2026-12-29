      * The table after RETURNING has an OCCURS DEPENDING ON in each
      * element, so that its elements are nearer to each other. The
      * value goes into it as by a MOVE: "Any length evaluation,
      * subscripting, or reference-modification associated with a
      * receiving field is evaluated immediately before the data is
      * moved" (Enterprise COBOL 6.4 Language Reference, pp. 323, 401),
      * so when the program has changed the subscript, and the number
      * of occurrences too.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RSUBDEP.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 G.
          05 T OCCURS 3.
             10 N PIC 9.
             10 C PIC X OCCURS 1 TO 3 DEPENDING ON K.
       01 R REDEFINES G PIC X(12).
       01 K PIC 9.
       01 L PIC 9.
       01 I PIC 9.
       PROCEDURE DIVISION.
           MOVE ALL "-" TO R MOVE 2 TO I MOVE 1 TO K.
           CALL "RDEPA" USING I RETURNING T(I).
           DISPLAY R " " I.
           MOVE ALL "-" TO R MOVE 2 TO I MOVE 3 TO K.
           CALL "RDEPA" USING I RETURNING T(I).
           DISPLAY R " " I.
           MOVE ALL "-" TO R MOVE 2 TO I MOVE 1 TO K MOVE 3 TO L.
           CALL "RDEPK" USING K L RETURNING T(I).
           DISPLAY R " " I K.
           MOVE ALL "-" TO R MOVE 2 TO I MOVE 3 TO K MOVE 2 TO L.
           CALL "RDEPK" USING K L RETURNING T(I).
           DISPLAY R " " I K.
           STOP RUN.
       END PROGRAM RSUBDEP.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RDEPA.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC 9.
       01 V PIC X(4).
       PROCEDURE DIVISION USING A RETURNING V.
           MOVE 3 TO A.
           MOVE "7abc" TO V.
           GOBACK.
       END PROGRAM RDEPA.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RDEPK.
       DATA DIVISION.
       LINKAGE SECTION.
       01 A PIC 9.
       01 B PIC 9.
       01 V PIC X(4).
       PROCEDURE DIVISION USING A B RETURNING V.
           MOVE B TO A.
           MOVE "7abc" TO V.
           GOBACK.
       END PROGRAM RDEPK.
