       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE31.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  N PIC 9(2) VALUE 5.
       01  T VALUE 'ABCD'.
           05  C PIC X OCCURS 4 INDEXED BY I.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           SET I TO 1.
           SEARCH C VARYING N
               AT END
                   DISPLAY 'NOT FOUND, WHICH IS WRONG'
               WHEN C (I) = 'C'
                   NEXT SENTENCE.
           IF N = 7
               DISPLAY 'RULE run.search-varying by-one'
           ELSE
               IF N = 3
                   DISPLAY 'RULE run.search-varying as-index'
               ELSE
                   DISPLAY 'RULE run.search-varying other'.
           STOP RUN.
