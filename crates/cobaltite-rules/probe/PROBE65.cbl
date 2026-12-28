       IDENTIFICATION DIVISION.
       PROGRAM-ID. PROBE65.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01  X PIC X(3) JUSTIFIED RIGHT.
           88 XA VALUE 'A'.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           SET XA TO TRUE
           IF X = 'A  '
               DISPLAY 'RULE run.set-condition as-value'
           ELSE
               DISPLAY 'RULE run.set-condition as-move'.
           STOP RUN.
