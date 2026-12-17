       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: what Base and Behavior give
      * and take as CharacterArrays in a compiled program. "className"
      * (clbase06) and "description" (clbase0j, 17.4.1) of an object,
      * "Name" (clbeha0i) of a class object, "respondsTo" (clbeha0m)
      * of a method of the class, of Behavior and of none, and
      * "basicnew" (clbeha05). "className" of a class object is not
      * told by the class library reference, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           CharacterArray IS CLASS "chararry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 L PIC S9(9) COMP-5.
       01 X PIC X(10).
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE A "className" RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE A "description" RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE A "display"
           DISPLAY "|"
           INVOKE Account "Name" RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           MOVE "deposit" TO X
           MOVE 7 TO L
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING T
           INVOKE Account "respondsTo" USING T RETURNING R
           DISPLAY R
           MOVE "NEW" TO X
           MOVE 3 TO L
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING T
           INVOKE Account "respondsTo" USING T RETURNING R
           DISPLAY R
           MOVE "what" TO X
           MOVE 4 TO L
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING T
           INVOKE Account "respondsTo" USING T RETURNING R
           DISPLAY R
           INVOKE Account "basicnew" RETURNING A
           INVOKE A "deposit"
           INVOKE Account "className" RETURNING T
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "deposit".
       PROCEDURE DIVISION.
           DISPLAY "deposit"
           EXIT METHOD.
       END METHOD "deposit".
       END OBJECT.
       END CLASS Account.
