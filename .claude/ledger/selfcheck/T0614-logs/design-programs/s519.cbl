       IDENTIFICATION DIVISION.
       PROGRAM-ID. S519.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 TB. 02 E PIC X OCCURS 5 INDEXED BY I J.
       01 T2. 02 F PIC X(3) OCCURS 9 INDEXED BY K.
       01 V PIC 99 VALUE 10.
       PROCEDURE DIVISION.
       MAIN-P.
           MOVE "ABCDE" TO TB. MOVE "aaabbbcccdddeeefffggghhhiii" TO T2.
           SET I TO 2.
           SEARCH E VARYING V WHEN E(I) = "D" DISPLAY "V " V
             DISPLAY E(I) END-SEARCH.
           SET I TO 1. SET K TO 5.
           SEARCH E VARYING K WHEN E(I) = "C" DISPLAY "K " F(K)
             END-SEARCH.
           SET J TO 1. SET I TO 5.
           SEARCH E VARYING J WHEN E(J) = "B" DISPLAY "J " E(J) E(I)
             END-SEARCH.
           SET I TO 1. MOVE 10 TO V.
           SEARCH E VARYING V AT END DISPLAY "END " V
             WHEN E(I) = "X" DISPLAY "NO" END-SEARCH.
           STOP RUN.
