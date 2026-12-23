      * The messages of `communication` in the description go to the
      * program in the bytes of Shift_JIS, the encoding of its source,
      * as its literals have them in character data (GUID-12D27CD2;
      * RECEIVE INTO, atcomm of Server Express 4.0 SP2): 日本語ソ表
      * has 10 bytes, with ソ X'835C' and 表 X'955C'.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MCSTEXT.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 X PIC X(20).
       COMMUNICATION SECTION.
       CD INQ FOR INPUT
           SYMBOLIC QUEUE IS IN-QUEUE
           TEXT LENGTH IS IN-LEN
           STATUS KEY IS IN-STATUS.
       PROCEDURE DIVISION.
           MOVE "ORDERS" TO IN-QUEUE.
           RECEIVE INQ MESSAGE INTO X.
           IF IN-LEN = 10 AND X(1:10) = "日本語ソ表"
               DISPLAY "MESSAGE 10"
           END-IF.
           STOP RUN.
