       IDENTIFICATION DIVISION.
       PROGRAM-ID. SEPAR.
      * On UNIX a file name in ISO-2022-JP whose kanji has the byte
      * X'2F', the separator of folders (ATSUI is ESC $ B 0/ ESC ( B,
      * WHATWG Encoding Standard 12.2.1), is refused when OPEN maps it
      * (BKFHFHNAMEU002): the point UFI015, which no level accepts.
      * Refused by run and by the compiled program alike, before the
      * file is opened. On Windows the name is the UTF-8 of its
      * characters, and the file is written.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO "渥.dat"
               ORGANIZATION LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY "BEFORE"
           OPEN OUTPUT F
           DISPLAY "OPENED"
           CLOSE F
           STOP RUN.
