       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN2.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 Z PIC X(8) VALUE "--------".
       PROCEDURE DIVISION.
           CALL "INV" USING Z
           GOBACK.
       END PROGRAM MAIN2.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INV RECURSIVE.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Holder IS CLASS "holder".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       01 W PIC X(8) VALUE "ABCDEFGH".
       01 U PIC X(8) VALUE "12345678".
       01 D PIC 9 VALUE 0.
       LOCAL-STORAGE SECTION.
       01 N PIC 9.
       LINKAGE SECTION.
       01 P PIC X(8).
       PROCEDURE DIVISION USING P.
           ADD 1 TO D
           IF D = 1
              INVOKE Holder "new" RETURNING O
              INVOKE O "again" USING W
              DISPLAY "[" W "]"
           ELSE
              MOVE P(3:6) TO W(1:6)
           END-IF
           GOBACK.
       END PROGRAM INV.
       CLASS-ID. Holder INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Holder IS CLASS "holder"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 OD PIC X(8) VALUE "ABCDEFGH".
       METHOD-ID. "again".
       LINKAGE SECTION.
       01 L PIC X(8).
       PROCEDURE DIVISION USING L.
           CALL "INV" USING L
           EXIT METHOD.
       END METHOD "again".
       METHOD-ID. "own".
       PROCEDURE DIVISION.
           INVOKE SELF "take" USING OD
           DISPLAY "[" OD "]"
           EXIT METHOD.
       END METHOD "own".
       METHOD-ID. "take".
       LINKAGE SECTION.
       01 L PIC X(8).
       PROCEDURE DIVISION USING L.
           MOVE L(3:6) TO OD(1:6)
           EXIT METHOD.
       END METHOD "take".
       END OBJECT.
       END CLASS Holder.
