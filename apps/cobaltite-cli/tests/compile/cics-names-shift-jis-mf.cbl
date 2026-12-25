       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSJ.
      * EXEC CICS in a source in Shift_JIS: LINK finds the program
      * with a Japanese PROGRAM-ID by the characters of the literal
      * and of an item (HRLHLHPDF902), and SEND MAP shows the INITIAL
      * of a mapset in Shift_JIS (dfhp3cf).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC X(8) VALUE "日本語".
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS LINK PROGRAM("日本語") END-EXEC
           EXEC CICS LINK PROGRAM(N) END-EXEC
           EXEC CICS SEND MAP('M1') MAPSET('S') MAPONLY ERASE END-EXEC
           EXEC CICS RETURN END-EXEC.
       END PROGRAM CICSJ.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. "日本語".
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY "IN"
           EXEC CICS RETURN END-EXEC.
       END PROGRAM "日本語".
