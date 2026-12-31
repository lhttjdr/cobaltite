      * One member copied in by COPY and twice by EXEC SQL INCLUDE:
      * each text is a site of its own (CPT-032).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TWICE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 0.
       PROCEDURE DIVISION.
           COPY COUNTED.
           EXEC SQL INCLUDE COUNTED END-EXEC.
           EXEC SQL INCLUDE COUNTED END-EXEC.
           STOP RUN.
