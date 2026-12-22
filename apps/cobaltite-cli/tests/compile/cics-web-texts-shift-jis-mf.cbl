       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSW.
      * A program in Shift_JIS gets what a program which is not there
      * sets by LINK (dfhp4_link) and the request of `cics.web` which
      * WEB EXTRACT (dfhp4_webextract, HRRHCAPISE0I) and WEB READ give
      * in the bytes of Shift_JIS, with their lengths in them.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C PIC X(6).
       01 T PIC X(20).
       01 PL PIC S9(8) COMP.
       01 QS PIC X(20).
       01 QL PIC S9(8) COMP.
       01 V PIC X(20).
       01 VL PIC S9(8) COMP.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS LINK PROGRAM('SUB') COMMAREA(C) END-EXEC
           IF C = "日本語" DISPLAY "LINK" END-IF
           MOVE 20 TO PL
           MOVE 20 TO QL
           EXEC CICS WEB EXTRACT PATH(T) PATHLENGTH(PL)
               QUERYSTRING(QS) QUERYSTRLEN(QL) END-EXEC
           IF PL = 5 AND T(1:5) = "/日本" AND QL = 6
               AND QS(1:6) = "a=日本"
               DISPLAY "EXTRACT 5 6"
           END-IF
           MOVE 20 TO VL
           EXEC CICS WEB READ HTTPHEADER('X-Name') NAMELENGTH(6)
               VALUE(V) VALUELENGTH(VL) END-EXEC
           IF VL = 6 AND V(1:6) = "日本語" DISPLAY "HEADER 6" END-IF
           EXEC CICS RETURN END-EXEC.
