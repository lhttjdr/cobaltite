      * The item after RETURNING of an INVOKE is found once, before
      * the class library asks "hash" and before a class is
      * initialized, which change its subscripts
      * (ANSI X3.23-1985, 4.3.8, page IV-18).
      $SET OOCTRL(-W)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASKER.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Late IS CLASS "late"
           Association IS CLASS "associtn"
           Dictionary IS CLASS "dictinry"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       01 J PIC 9 EXTERNAL.
       01 D OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 K1 OBJECT REFERENCE.
       01 NUL OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 3.
       01 V PIC X(3) VALUE "abc".
       01 G VALUE ALL "-".
          05 E PIC X(3) OCCURS 4.
       01 FF.
          05 F PIC X COMP-5 VALUE 7 OCCURS 4.
       01 OO.
          05 O OBJECT REFERENCE OCCURS 4.
       PROCEDURE DIVISION.
           MOVE 1 TO I
           MOVE 3 TO J
           INVOKE Item "new" RETURNING K1
           INVOKE cobolpicx "newClass" USING N RETURNING T
           SET NUL TO NULL
           INVOKE Association "newClass" USING NUL T RETURNING C
           INVOKE Dictionary "ofValues" USING C N RETURNING D
           INVOKE D "atPut" USING K1 V

           MOVE 1 TO I
           INVOKE D "at" USING K1 RETURNING E(I)
           DISPLAY "whole  " G " " I

           MOVE ALL "-" TO G
           MOVE 2 TO I
           INVOKE D "at" USING K1 RETURNING G(I:3)
           DISPLAY "start  " G " " I

           MOVE ALL "-" TO G
           MOVE 4 TO I
           MOVE 3 TO J
           INVOKE D "at" USING K1 RETURNING G(I:J)
           DISPLAY "length " G " " I J

           MOVE 1 TO I
           INVOKE D "includesKey" USING K1 RETURNING F(I)
           DISPLAY "number " F(1) " " F(2) " " F(3) " " F(4)

           SET O(1) O(2) O(3) O(4) TO NULL
           MOVE 2 TO I
           INVOKE Late "new" RETURNING O(I)
           DISPLAY "class  " I
           IF O(2) = NULL DISPLAY "2 null" END-IF
           IF O(3) = NULL DISPLAY "3 null" END-IF
           STOP RUN.
       END PROGRAM ASKER.
       CLASS-ID. Item INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Item IS CLASS "item"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "hash".
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       01 J PIC 9 EXTERNAL.
       01 H.
          05 HN PIC S9(9) COMP-5 VALUE 0 OCCURS 3.
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION RETURNING L.
           INVOKE SELF "one" RETURNING HN(3)
           ADD HN(3) TO I
           MOVE 1 TO J
           MOVE 1 TO L
           EXIT METHOD.
       END METHOD "hash".
       METHOD-ID. "one".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       PROCEDURE DIVISION RETURNING L.
           MOVE 1 TO L
           EXIT METHOD.
       END METHOD "one".
       METHOD-ID. "equal".
       LINKAGE SECTION.
       01 O OBJECT REFERENCE.
       01 R PIC X COMP-5.
       PROCEDURE DIVISION USING O RETURNING R.
           MOVE 1 TO R
           EXIT METHOD.
       END METHOD "equal".
       END OBJECT.
       END CLASS Item.
       CLASS-ID. Late INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Late IS CLASS "late"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 I PIC 9 EXTERNAL.
       PROCEDURE DIVISION.
           DISPLAY "initialized"
           ADD 1 TO I
           EXIT PROGRAM.
       OBJECT.
       END OBJECT.
       END CLASS Late.
