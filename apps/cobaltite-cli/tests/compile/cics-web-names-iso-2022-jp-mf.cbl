       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSW.
      * In a program in ISO-2022-JP the names of headers and query
      * parameters are not case sensitive (dfhp4_webread), but the
      * letters among the bytes of a kanji are not folded: katakana TI
      * is ESC $ B %A ESC ( B and ME ESC $ B %a ESC ( B (WHATWG
      * Encoding Standard 12.2.1), so ME does not find TI, while
      * x-name finds X-Name. Only characters of ASCII separate the pairs
      * of the query string and escape: the kanji bytes 3& and %" of
      * KAI and katakana A are neither.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 V PIC X(20).
       01 VL PIC S9(8) COMP.
       01 R PIC S9(8) COMP.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           MOVE 20 TO VL
           EXEC CICS WEB READ HTTPHEADER('メ') NAMELENGTH(8)
               VALUE(V) VALUELENGTH(VL) RESP(R) END-EXEC
           IF R = 13 DISPLAY "HEADER NOTFND" END-IF
           MOVE 20 TO VL
           EXEC CICS WEB READ QUERYPARM('メ') NAMELENGTH(8)
               VALUE(V) VALUELENGTH(VL) RESP(R) END-EXEC
           IF R = 13 DISPLAY "QUERYPARM NOTFND" END-IF
           MOVE 20 TO VL
           EXEC CICS WEB READ HTTPHEADER('チ') NAMELENGTH(8)
               VALUE(V) VALUELENGTH(VL) END-EXEC
           DISPLAY "HEADER " V(1:VL)
           MOVE 20 TO VL
           EXEC CICS WEB READ QUERYPARM('界') NAMELENGTH(8)
               VALUE(V) VALUELENGTH(VL) END-EXEC
           DISPLAY "QUERYPARM " V(1:VL)
           MOVE 20 TO VL
           EXEC CICS WEB READ FORMFIELD('ア') NAMELENGTH(8)
               VALUE(V) VALUELENGTH(VL) END-EXEC
           DISPLAY "FORMFIELD " V(1:VL)
           MOVE 20 TO VL
           EXEC CICS WEB READ HTTPHEADER('x-name') NAMELENGTH(6)
               VALUE(V) VALUELENGTH(VL) END-EXEC
           DISPLAY "X-NAME " V(1:VL)
           EXEC CICS RETURN END-EXEC.
       END PROGRAM CICSW.
