       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER-PARAMETERS.
      * A program in another one uses a parameter of that one, which is
      * GLOBAL, and so does a program which the description of the
      * input tells of. At last the other one is called without it.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(5) VALUE 'FIRST'.
       PROCEDURE DIVISION.
           CALL 'OUTER' USING A.
           DISPLAY 'BACK ' A.
           CALL 'OUTER'.
           STOP RUN.
       END PROGRAM OUTER-PARAMETERS.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L GLOBAL.
          05 L1 PIC X(3).
          05 L2 PIC X(2).
       PROCEDURE DIVISION USING L.
           CALL 'INNER'.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       PROCEDURE DIVISION.
           DISPLAY 'INNER ' L ' ' L2.
           MOVE 'SET' TO L1.
           CALL 'GIVEN' USING L.
           DISPLAY 'GIVEN ' L.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM OUTER.
