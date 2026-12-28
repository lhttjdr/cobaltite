      * COPYDIR (nge1742953117033 of Visual COBOL 11.0): its folder is
      * searched before those of COBCPY, which are still searched.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. COPYDIRS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY BOOK.
       COPY REST.
       PROCEDURE DIVISION.
           DISPLAY '[' BOOK-ITEM '|' REST-ITEM ']'
           STOP RUN.
