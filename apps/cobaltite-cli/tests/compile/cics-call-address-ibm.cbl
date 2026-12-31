       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADRA.
      * The address of an item which a parameter redefines, or which
      * redefines the COMMAREA, in programs for CICS.
      * CICS TS 5.3 Application Programming Guide SC34-7401-00,
      * pp. 30, 34, 89, 799; Enterprise COBOL 6.4 Language
      * Reference, pp. 225, 264, 443. CALLS-1137, CALLS-1173.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(4) VALUE 'abcd'.
       01 Y PIC X(4) VALUE '1234'.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS SYNCPOINT END-EXEC
           CALL 'ADRB' USING DFHEIBLK DFHCOMMAREA X Y
           DISPLAY 'A ' X ' ' Y
           CALL 'ADRE' USING DFHEIBLK DFHCOMMAREA X Y
           CALL 'ADRC' USING DFHEIBLK DFHCOMMAREA
           CALL 'ADRD' USING DFHEIBLK DFHCOMMAREA
           DISPLAY 'A ' DFHCOMMAREA
           EXEC CICS RETURN END-EXEC.
       END PROGRAM ADRA.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADRB.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       01 A PIC X(4).
       01 B REDEFINES A.
          05 B1 PIC XX.
          05 B2 PIC XX.
       01 C PIC X(4).
       PROCEDURE DIVISION USING B C.
           DISPLAY 'B ' B1
           EXEC CICS GETMAIN SET(ADDRESS OF A) FLENGTH(4) END-EXEC
           MOVE 'new' TO A
           DISPLAY 'B ' B1 ' ' C
           GOBACK.
       END PROGRAM ADRB.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADRC.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Q POINTER.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       01 A REDEFINES DFHCOMMAREA.
          05 A1 PIC XX.
          05 A2 PIC XX.
       01 Z PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS SYNCPOINT END-EXEC
           SET Q TO ADDRESS OF DFHCOMMAREA
           SET ADDRESS OF Z TO Q
           DISPLAY 'C ' Z ' ' DFHCOMMAREA ' ' A1 A2
           GOBACK.
       END PROGRAM ADRC.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADRD.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Q POINTER.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       01 A REDEFINES DFHCOMMAREA.
          05 A1 PIC XX.
          05 A2 PIC XX.
       01 Z PIC X(4).
       PROCEDURE DIVISION USING DFHCOMMAREA.
           EXEC CICS SYNCPOINT END-EXEC
           SET Q TO ADDRESS OF A
           SET ADDRESS OF Z TO Q
           DISPLAY 'D ' Z ' ' DFHCOMMAREA ' ' A1 A2
           MOVE 'last' TO Z
           GOBACK.
       END PROGRAM ADRD.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. ADRE.
      * CALLS-1194: the option of EXEC CICS gives an address to an item
      * with REDEFINES; CICS TS 5.3 Application Programming Guide
      * SC34-7401-00, pp. 30, 799; Enterprise COBOL 6.4 Language
      * Reference, p. 264.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       01 A PIC X(4).
       01 B REDEFINES A.
          05 B1 PIC XX.
          05 B2 PIC XX.
       01 C PIC X(4).
       PROCEDURE DIVISION USING B C.
           EXEC CICS GETMAIN SET(ADDRESS OF B) FLENGTH(4) END-EXEC
           MOVE 'new' TO B
           DISPLAY 'E ' B1
           GOBACK.
       END PROGRAM ADRE.
