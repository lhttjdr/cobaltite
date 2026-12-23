       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEYSJ.
      * The keys typed for ACCEPT on the screen go into the item in
      * the bytes of Shift_JIS, the encoding of the source, as its
      * literals (GUID-12D27CD2, HRLHLHPDF801): Left goes back over
      * all of •\, X'955C', and x typed there replaces all of it.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(4).
       01 B PIC X(4).
       PROCEDURE DIVISION.
           ACCEPT A AT 0101.
           ACCEPT B AT 0201.
           IF A = "x" DISPLAY "LEFT" AT 0301 END-IF.
           IF B = "“ú–{" DISPLAY "KEYS" AT 0401 END-IF.
           STOP RUN.
