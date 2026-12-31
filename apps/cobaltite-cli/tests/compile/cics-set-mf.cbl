       IDENTIFICATION DIVISION.
       PROGRAM-ID. SETS.
      * SET of two index-names, the first of which is the subscript of
      * what is sent, and SET of a pointer to the one which redefines
      * it (SHS-215 and SHS-080 of design/cases/shared-storage.tsv).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 NT VALUE "13542".
          05 N PIC 9 OCCURS 5 INDEXED BY IA IB.
       01 I PIC S9(4) COMP.
       01 J PIC 9.
       01 K PIC 9.
       01 BUFFER-1 PIC X(8) VALUE "ABCDEFGH".
       01 WHERE-IT-IS USAGE POINTER.
       01 WHERE-TO-GO REDEFINES WHERE-IT-IS USAGE POINTER.
       PROCEDURE DIVISION.
           EXEC CICS WRITEQ TS QNAME("Q1") FROM(BUFFER-1) ITEM(I)
               END-EXEC
           ADD 1 TO I
           SET IA TO I
           SET IA IB TO N(IA)
           SET J TO IA
           SET K TO IB
           DISPLAY "BOTH " J K
           SET WHERE-IT-IS TO ADDRESS OF BUFFER-1
           SET WHERE-TO-GO TO WHERE-IT-IS
           DISPLAY "NOT HERE"
           GOBACK.
