       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINP.
      * STATIC items by TYPE and the name of the class and with a
      * subscript (GUID-CF8F85BD, HRLHLHCPRO01U992), and items of the
      * object by SELF, also as a literal (GUID-C5989ABA). Each
      * method has an N of its own.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           BANK IS CLASS "bank".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE BANK "show"
           INVOKE BANK "new" RETURNING A
           INVOKE BANK "new" RETURNING B
           INVOKE A "bump"
           INVOKE A "bump"
           INVOKE B "bump"
           STOP RUN.
       END PROGRAM MAINP.
       CLASS-ID. BANK INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           BANK IS CLASS "bank"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 N PIC 9 VALUE 1 STATIC.
          88 C1 VALUE 2.
       01 G STATIC.
          05 T PIC 9 OCCURS 4 VALUE 0.
          05 E OCCURS 2.
             10 X PIC 9 VALUE 3.
       01 S PIC X(5) VALUE "abcde" STATIC.
       78 M VALUE 5.
       CLASS-OBJECT.
       METHOD-ID. "show".
       LOCAL-STORAGE SECTION.
       01 N PIC 9 VALUE 9.
       01 I PIC 9 VALUE 2.
       01 K PIC 9.
       PROCEDURE DIVISION.
           MOVE TYPE BANK::N TO K
           DISPLAY "type " K " local " N
           ADD 1 TO TYPE BANK::N
           IF C1 DISPLAY "condition" END-IF
           IF TYPE BANK::N = 2 DISPLAY "two" END-IF
           COMPUTE K = TYPE BANK::N * 2 + TYPE BANK::M - 1
           DISPLAY "computed " K
           MOVE 4 TO BANK::T(2)
           MOVE 5 TO BANK::T(I + 1)
           MOVE 6 TO TYPE BANK::T(4)
           MOVE BANK::T(I) TO K
           DISPLAY "element " K " " BANK::T(3) TYPE BANK::T(4)
           DISPLAY "all " BANK::T(1) BANK::T(2) BANK::T(3) BANK::T(4)
           MOVE 7 TO BANK::G::X(2)
           DISPLAY "group " BANK::G::X(1) TYPE BANK::G::X(I)
           DISPLAY "part " S(2:3)
           EXIT METHOD.
       END METHOD "show".
       END CLASS-OBJECT.
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 N PIC 9 VALUE 1.
          88 C1 VALUE 3.
       01 T PIC 9 OCCURS 3 VALUE 0.
       METHOD-ID. "bump".
       LOCAL-STORAGE SECTION.
       01 N PIC 9 VALUE 9.
       01 T PIC 9 OCCURS 3 VALUE 8.
       PROCEDURE DIVISION.
           ADD 1 TO SELF::N
           ADD 2 TO SELF::T(2)
           DISPLAY "object " SELF::N SELF::T(2) " method " N T(2)
           DISPLAY "as a literal " SELF::"N"
           IF C1 DISPLAY "three" END-IF
           EXIT METHOD.
       END METHOD "bump".
       END OBJECT.
       END CLASS BANK.
