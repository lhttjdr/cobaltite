       IDENTIFICATION DIVISION.
       PROGRAM-ID. SOURCED.
      * Methods of Base and Behavior of the class library of Micro Focus
      * which the source of the class library in Personal COBOL for
      * Windows 1.1 settles where the pages of Server Express 4.0 SP2
      * fall short: "size" and "sizeInBytes" (clbase20, clbase21),
      * "containsCharacters" (clbase0c) and "containsDBCSCharacters"
      * (clbase08), "displayRecursion" (clbase0n), "description"
      * (clbase0j) and "display" of a class object, "implements"
      * (clbeha0b), "malloc" (clbase1m), "dealloc" (clbase0f) and
      * "CompatibilityError" (clbase09).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog"
           Callback IS CLASS "callback"
           ExceptionManager IS CLASS "exptnmgr"
           CharacterArray IS CLASS "chararry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 R OBJECT REFERENCE.
       01 B PIC 99 COMP-5.
       01 N PIC 9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 X PIC X(10).
       01 P POINTER.
       01 Q POINTER.
       LINKAGE SECTION.
       01 M PIC X(8).
       PROCEDURE DIVISION.
           INVOKE Dog "new" RETURNING D
           INVOKE D "size" RETURNING N
           DISPLAY "size " N
           INVOKE Dog "sizeInBytes" RETURNING N
           DISPLAY "sizeInBytes of the class " N
           INVOKE D "containsCharacters" RETURNING B
           DISPLAY "containsCharacters " B
           INVOKE D "containsDBCSCharacters" RETURNING B
           DISPLAY "containsDBCSCharacters " B
           INVOKE D "displayRecursion"
           DISPLAY "|"
           INVOKE Dog "display"
           DISPLAY "|"
           INVOKE Dog "description" RETURNING S
           INVOKE S "display"
           DISPLAY "|"
           MOVE "bark" TO X
           MOVE 4 TO L
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING T
           INVOKE Dog "implements" USING T RETURNING B
           DISPLAY "a dog implements bark " B
           MOVE "BARK" TO X
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING T
           INVOKE Dog "implements" USING T RETURNING B
           DISPLAY "and BARK " B
           MOVE "eat" TO X
           MOVE 3 TO L
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING T
           INVOKE Dog "implements" USING T RETURNING B
           DISPLAY "a dog implements eat " B
           INVOKE Animal "implements" USING T RETURNING B
           DISPLAY "an animal implements eat " B
           MOVE "make" TO X
           MOVE 4 TO L
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING T
           INVOKE Dog "implements" USING T RETURNING B
           DISPLAY "a dog implements make " B
           MOVE 8 TO N
           INVOKE D "malloc" USING N RETURNING P
           SET ADDRESS OF M TO P
           MOVE "allotted" TO M
           DISPLAY M
           INVOKE D "dealloc" USING P
           MOVE 0 TO N
           INVOKE D "malloc" USING N RETURNING Q
           IF Q NOT = NULL DISPLAY "one byte for none" END-IF
           INVOKE D "dealloc" USING Q
           INVOKE Callback "new" USING D "onError" RETURNING C
           INVOKE ExceptionManager "register" USING D C
           INVOKE D "CompatibilityError" RETURNING R
           IF R = D DISPLAY "returned" END-IF
           STOP RUN.
       END PROGRAM SOURCED.
       CLASS-ID. Animal INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "eat".
       PROCEDURE DIVISION.
           EXIT METHOD.
       END METHOD "eat".
       END OBJECT.
       END CLASS Animal.
       CLASS-ID. Dog INHERITS FROM Animal.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog"
           Animal IS CLASS "animal".
       CLASS-OBJECT.
       METHOD-ID. "make".
       PROCEDURE DIVISION.
           EXIT METHOD.
       END METHOD "make".
       END CLASS-OBJECT.
       OBJECT.
       METHOD-ID. "bark".
       PROCEDURE DIVISION.
           EXIT METHOD.
       END METHOD "bark".
       METHOD-ID. "onError".
       LINKAGE SECTION.
       01 O OBJECT REFERENCE.
       01 N PIC X(4) COMP-5.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION USING O N RETURNING R.
           DISPLAY "error " N
           SET R TO O
           EXIT METHOD.
       END METHOD "onError".
       END OBJECT.
       END CLASS Dog.
