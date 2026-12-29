       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINP.
      * The STATIC items and the constants of level 78 of a class,
      * named by the class in its own methods (HRLHLHCLANU911,
      * GUID-CF8F85BD, HRLHLHCPRO01U992, GUID-AD6B1202).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           BANK IS CLASS "bank".
       PROCEDURE DIVISION.
           INVOKE BANK "show"
           INVOKE BANK "show"
           STOP RUN.
       END PROGRAM MAINP.
       CLASS-ID. BANK INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           BANK IS CLASS "bank"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1 STATIC.
       78 M VALUE 5.
       CLASS-OBJECT.
       METHOD-ID. "show".
       LOCAL-STORAGE SECTION.
       01 N PIC 9 VALUE 9.
       01 K PIC 9.
       PROCEDURE DIVISION.
           MOVE BANK::N TO K
           DISPLAY "local " N ", of the class " K
           ADD 1 TO BANK::N
           MOVE N OF BANK TO K
           DISPLAY "with OF " K
           MOVE BANK::M TO K
           DISPLAY "level 78 " K
           EXIT METHOD.
       END METHOD "show".
       END CLASS-OBJECT.
       END CLASS BANK.
