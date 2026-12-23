       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEYSC.
      * No part of a character of Shift_JIS stays in an item typed
      * on the screen (GUID-12D27CD2): Delete at the end takes all of
      * 本, Backspace brings back all of 表 which x was typed over, and
      * an insert drops all of 表 which it pushes beyond the end.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(4).
       01 B PIC X(4) VALUE '表CD'.
       01 C PIC X(6) VALUE 'ABCD表'.
       PROCEDURE DIVISION.
           ACCEPT A AT 0101.
           ACCEPT B AT 0201.
           ACCEPT C AT 0301.
           IF A = '日' DISPLAY 'DELETE' AT 0401 END-IF.
           IF B = '表CD' DISPLAY 'BACKSPACE' AT 0501 END-IF.
           IF C = 'xABCD' DISPLAY 'INSERT' AT 0601 END-IF.
           STOP RUN.
