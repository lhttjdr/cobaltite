      * Drives text.cbl of the class library of Personal COBOL 1.1:
      * copy of a CharacterArray (clbase0d) and of NULL (clnill03).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DRIVER.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           TextObject IS CLASS "text"
           CharacterArray IS CLASS "chararry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       01 S2 OBJECT REFERENCE.
       01 F OBJECT REFERENCE VALUE NULL.
       01 T OBJECT REFERENCE.
       01 T2 OBJECT REFERENCE.
       01 X PIC X(4) COMP-5 VALUE 10.
       01 Y PIC X(4) COMP-5 VALUE 20.
       01 M PIC X(4) COMP-5 VALUE 3.
       01 L PIC X(5) VALUE "hello".
       01 Z PIC X(4) COMP-5 VALUE 5.
       01 E PIC X COMP-5.
       01 D PIC 9(4).
       PROCEDURE DIVISION.
           INVOKE CharacterArray "withLengthValue" USING Z L
               RETURNING S
           INVOKE TextObject "new" USING S X Y F M RETURNING T
           INVOKE T "getx" RETURNING X
           MOVE X TO D DISPLAY D
           INVOKE T "gety" RETURNING Y
           MOVE Y TO D DISPLAY D
           MOVE 0 TO X Y M
           INVOKE T "getAttributes" USING S2 X Y F M
           INVOKE S2 "display"
           DISPLAY " "
           MOVE M TO D DISPLAY D
           IF S2 NOT = S AND F = NULL DISPLAY "copied" END-IF
           MOVE 10 TO X MOVE 20 TO Y
           INVOKE TextObject "new" USING S X Y F M RETURNING T2
           INVOKE T "equal" USING T2 RETURNING E
           MOVE E TO D DISPLAY D
           MOVE 21 TO Y
           INVOKE TextObject "new" USING S X Y F M RETURNING T2
           INVOKE T "equal" USING T2 RETURNING E
           MOVE E TO D DISPLAY D
           STOP RUN.
