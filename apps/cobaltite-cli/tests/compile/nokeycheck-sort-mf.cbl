      $SET NOKEYCHECK
      * NOKEYCHECK (HRCDRHCDIR3Z) and SORT USING: F1 and F2 describe the
      * same indexed file with other keys. SORT USING F1, whose keys
      * match, sorts; SORT USING F2, whose open gives 39 with KEYCHECK,
      * is refused at its first READ, as the page does not tell what I/O
      * does which uses another record key without naming it; compiled as
      * with run.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NOKEYS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F1 ASSIGN TO "NOKEYS.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K1.
           SELECT F2 ASSIGN TO "NOKEYS.IDX"
               ORGANIZATION INDEXED ACCESS DYNAMIC
               RECORD KEY IS K2.
           SELECT W ASSIGN TO "SORTWK".
       DATA DIVISION.
       FILE SECTION.
       FD F1.
       01 R1.
          02 K1 PIC XX.
          02 X1 PIC X.
       FD F2.
       01 R2.
          02 X2 PIC XX.
          02 K2 PIC X.
       SD W.
       01 RW PIC XXX.
       WORKING-STORAGE SECTION.
       01 E PIC X.
       PROCEDURE DIVISION.
       MAIN-PARA.
           OPEN OUTPUT F1
           MOVE "AAX" TO R1
           WRITE R1
           MOVE "BBX" TO R1
           WRITE R1
           CLOSE F1
           MOVE "N" TO E
           SORT W ON DESCENDING KEY RW USING F1
               OUTPUT PROCEDURE SHOW-IT
           DISPLAY "F1 SORTED"
           MOVE "N" TO E
           SORT W ON DESCENDING KEY RW USING F2
               OUTPUT PROCEDURE SHOW-IT
           DISPLAY "F2 SORTED"
           STOP RUN.
       SHOW-IT.
           PERFORM UNTIL E = "Y"
               RETURN W
                   AT END MOVE "Y" TO E
                   NOT AT END DISPLAY RW
               END-RETURN
           END-PERFORM.
