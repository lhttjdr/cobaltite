       IDENTIFICATION DIVISION.
       PROGRAM-ID. RADA.
      * A program at link level 1 calls one whose storage has an
      * address which was given at link level 0.
       PROCEDURE DIVISION.
           CALL 'RADU'
           EXEC CICS LINK PROGRAM('RADB') END-EXEC
           DISPLAY 'A after B'
           GOBACK.
       END PROGRAM RADA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. RADU.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(4) VALUE 'vvvv'.
       01 P POINTER.
       PROCEDURE DIVISION.
           SET P TO ADDRESS OF V
           DISPLAY 'U'
           GOBACK.
       END PROGRAM RADU.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. RADB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC X(4) VALUE 'rrrr'.
       PROCEDURE DIVISION.
           EXEC CICS ENQ RESOURCE(R) END-EXEC
           DISPLAY 'B'
           CALL 'RADU'
           GOBACK.
       END PROGRAM RADB.
