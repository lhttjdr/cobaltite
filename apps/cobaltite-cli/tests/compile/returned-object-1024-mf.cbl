      * RETURNING of a CALL with the call convention 1024 into a
      * reference for objects of a class: the item is the first
      * argument (HHMXCHMIXL19), and is checked there against its class
      * (OBJECT REFERENCE, HRLHLHPDF620S008), also if the program
      * changes the subscript. Before the first INVOKE too, when no
      * object came back yet.
       PROGRAM-ID. RET1024.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMCALL.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE Dog.
       01 X OBJECT REFERENCE.
       01 Y OBJECT REFERENCE.
       01 G.
          05 TAB OCCURS 3.
             10 T OBJECT REFERENCE Dog.
       01 I PIC 9(4) VALUE 1.
       01 NAM PIC X(8) VALUE "NEXTONE".
       PROCEDURE DIVISION.
           SET X TO NULL.
           CALL RMCALL "NEXTONE" USING I X RETURNING D.
           IF D = NULL DISPLAY "none came " I.
           INVOKE Dog "new" RETURNING X.
           INVOKE Animal "new" RETURNING Y.
           MOVE 1 TO I.
           CALL RMCALL "NEXTONE" USING I X RETURNING T (I)
             NOT ON EXCEPTION DISPLAY "after next " I
           END-CALL.
           IF T (1) = X AND T (2) = NULL DISPLAY "the first".
           MOVE 2 TO I.
           CALL RMCALL NAM USING I X RETURNING T (I).
           IF T (2) = X AND T (3) = NULL DISPLAY "the second".
           MOVE 3 TO I.
           CALL RMCALL "NEXTONE" USING I Y RETURNING T (I).
           DISPLAY "not here".
           STOP RUN.
       END PROGRAM RET1024.
       PROGRAM-ID. NEXTONE.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMCALL.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4).
       01 O OBJECT REFERENCE.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION RMCALL USING N O RETURNING L.
           SET L TO O.
           MOVE 4 TO N.
           GOBACK.
       END PROGRAM NEXTONE.
       CLASS-ID. Animal INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Base IS CLASS "base".
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Animal.
       CLASS-ID. Dog INHERITS FROM Animal.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog"
           Animal IS CLASS "animal".
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Dog.
