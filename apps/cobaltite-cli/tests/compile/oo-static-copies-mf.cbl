       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINP.
      * STATIC on items of which each object (HRLHLHPDF305) or each
      * call (HRLHLHPDF306, HRLHLHPDFX02) has a copy of its own:
      * UDT065. With unguaranteed each copy stays one.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           BANK IS CLASS "bank".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE BANK "new" RETURNING A
           INVOKE BANK "new" RETURNING B
           INVOKE A "bump"
           INVOKE A "bump"
           INVOKE B "bump"
           CALL "SUBL"
           CALL "SUBL"
           CALL "SUBI"
           CALL "SUBI"
           CALL "SUBW"
           CALL "SUBW"
           STOP RUN.
       END PROGRAM MAINP.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBL.
       DATA DIVISION.
       LOCAL-STORAGE SECTION.
       01 L PIC 9 VALUE 1 STATIC.
       PROCEDURE DIVISION.
           ADD 1 TO L
           DISPLAY "local " L
           EXIT PROGRAM.
       END PROGRAM SUBL.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBI IS INITIAL.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 VALUE 1 STATIC.
       PROCEDURE DIVISION.
           ADD 1 TO I
           DISPLAY "initial " I
           EXIT PROGRAM.
       END PROGRAM SUBI.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUBW.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC 9 VALUE 1 STATIC.
       PROCEDURE DIVISION.
           ADD 1 TO W
           DISPLAY "one " W
           EXIT PROGRAM.
       END PROGRAM SUBW.
       CLASS-ID. BANK INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           BANK IS CLASS "bank"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 C PIC 9 VALUE 1 STATIC.
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 N PIC 9 VALUE 1 STATIC.
       METHOD-ID. "bump".
       LOCAL-STORAGE SECTION.
       01 K PIC 9 VALUE 1 STATIC.
       PROCEDURE DIVISION.
           ADD 1 TO N
           ADD 1 TO K
           ADD 1 TO C
           DISPLAY "object " N " method " K " class " C
           EXIT METHOD.
       END METHOD "bump".
       END OBJECT.
       END CLASS BANK.
