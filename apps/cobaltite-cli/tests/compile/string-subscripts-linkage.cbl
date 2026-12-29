       IDENTIFICATION DIVISION.
       PROGRAM-ID. M.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC X(6) VALUE "3,b;c,".
       01 A PIC 9 VALUE 0.
       01 R PIC X(6) VALUE "------".
       01 N PIC 9 VALUE 0.
       01 D PIC X VALUE ";".
       01 K PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN-PARAGRAPH.
           CALL "SUB" USING S A R N D K
           DISPLAY A R N K
           STOP RUN.
       END PROGRAM M.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUB.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       01 T VALUE "-;-".
          02 E PIC X OCCURS 3.
       LINKAGE SECTION.
       01 LS PIC X(6).
       01 LA PIC 9.
       01 LR PIC X(6).
       01 LN PIC 9.
       01 LD PIC X.
       01 LK PIC 9.
       PROCEDURE DIVISION USING LS LA LR LN LD LK.
       SUB-PARAGRAPH.
           INSPECT LS TALLYING LN FOR ALL "," LK FOR ALL LD
           STRING "1" DELIMITED BY SIZE
               "ab;" "cd;" DELIMITED BY E(I) INTO LR
           UNSTRING LS DELIMITED BY "," INTO LA E(I)
           DISPLAY T
           STRING E(I) "z" DELIMITED BY SIZE INTO LR
           EXIT PROGRAM.
       END PROGRAM SUB.
