       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSI.
      * A program in ISO-2022-JP sends a map of a mapset in ISO-2022-JP
      * (dfhp3cf): its kanji are bytes of ASCII after ESC $ B (WHATWG
      * Encoding Standard 12.2.1), which the screen shows as kanji,
      * also where ESC $ B is at the end of line 1 and the kanji are on
      * line 2; the escape sequences are blanks.
       DATA DIVISION.
       LINKAGE SECTION.
       01 DFHCOMMAREA PIC X(4).
       PROCEDURE DIVISION.
           EXEC CICS SEND MAP('M1') MAPSET('S') MAPONLY ERASE END-EXEC
           EXEC CICS RETURN END-EXEC.
       END PROGRAM CICSI.
