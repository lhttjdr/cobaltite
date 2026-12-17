       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEXTS.
      * Native OO COBOL of Micro Focus: CharacterArray and ByteArray of
      * the class library in a compiled program. "withLengthValue"
      * (clchar1f), "withValue" (clchar1g), "display" (clchar0k),
      * "getValue", "sizeInBytes", "equal", "setValue", "finalize";
      * of ByteArray "trimBlanks" (clbyar1b), "asUppercase"
      * (clbyar0a), "asArrayOfSubStrings" (clbyar1a), "concat"
      * (clbyar0e), "indexOfSubCollection" (clbyar12), "copyFromTo"
      * (clbyar0h), "atPut" (clbyar0b), "at" (clarry01), "reverse"
      * (clseqn0x) and "asCOMP5" (clbyar02); "fromBuffer" (clchar0n),
      * "withSpaceOrNullTerminator" (clchar1i), "withAll" (clchar1d),
      * "equalsIgnoreCase" (clchar0m), "moveValue" (clchar12),
      * "resetValue" (clchar18), "growTo" (clchar0u) and
      * "asInternalFilename" (clchar05). "ofReferences" of ByteArray
      * raises an exception, which ends the run.
      * With run.dbcs-environment = false, as rules/oo-characters-mf
      * .toml has it, as "withValue" and "withSpaceOrNullTerminator"
      * ask dbcsEnvironmentStatus (chararry.cbl, lines 130 and 185).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           ByteArray IS CLASS "bytearry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 U OBJECT REFERENCE.
       01 I PIC S9(9) COMP-5 VALUE 6.
       01 L PIC S9(9) COMP-5.
       01 X PIC X(10) VALUE "banana".
       01 Z.
           05 FILLER PIC X(5) VALUE "apple".
           05 FILLER PIC X VALUE LOW-VALUE.
       01 G PIC X(10) VALUE ALL "*".
       01 C PIC X.
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE CharacterArray "withLengthValue" USING I X
               RETURNING S
           INVOKE S "display"
           DISPLAY "|"
           INVOKE S "getValue" RETURNING G
           DISPLAY G
           INVOKE S "sizeInBytes" RETURNING L
           DISPLAY L
           INVOKE CharacterArray "withValue" USING Z RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE CharacterArray "WithLengthValue" USING I X
               RETURNING U
           INVOKE S "equal" USING U RETURNING R
           DISPLAY R
           MOVE "cherry" TO X
           INVOKE U "setValue" USING X
           INVOKE S "equal" USING U RETURNING R
           DISPLAY R
           INVOKE U "finalize" RETURNING U
           IF U = NULL DISPLAY "gone" END-IF
           MOVE " a bc d" TO X
           MOVE 10 TO L
           INVOKE ByteArray "withLengthValue" USING L X RETURNING S
           INVOKE S "trimBlanks" RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE T "asUppercase" RETURNING U
           INVOKE U "display"
           DISPLAY "|"
           INVOKE S "asArrayOfSubStrings" RETURNING A
           INVOKE A "size" RETURNING L
           DISPLAY L
           INVOKE T "concat" USING U RETURNING D
           INVOKE D "display"
           DISPLAY "|"
           INVOKE D "indexOfSubCollection" USING U I RETURNING L
           DISPLAY L
           MOVE 2 TO L
           MOVE 4 TO I
           INVOKE D "copyFromTo" USING L I RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           MOVE 1 TO L
           MOVE "z" TO C
           INVOKE U "atPut" USING L C
           MOVE SPACE TO C
           INVOKE U "at" USING L RETURNING C
           DISPLAY C
           INVOKE U "getValue" RETURNING G
           DISPLAY G
           INVOKE U "reverse" RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           MOVE "0042" TO X
           MOVE 4 TO L
           INVOKE ByteArray "withLengthValue" USING L X RETURNING S
           INVOKE S "asCOMP5" RETURNING L
           DISPLAY L
           MOVE "banana" TO X
           MOVE 10 TO L
           INVOKE CharacterArray "fromBuffer" USING L X RETURNING S
           INVOKE S "sizeInBytes" RETURNING L
           DISPLAY L
           INVOKE CharacterArray "withSpaceOrNullTerminator" USING Z
               RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE CharacterArray "withAll" USING T RETURNING U
           INVOKE U "equalsIgnoreCase" USING T RETURNING R
           DISPLAY R
           MOVE "APPLE" TO X
           MOVE 5 TO L
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING D
           INVOKE D "equalsIgnoreCase" USING T RETURNING R
           DISPLAY R
           INVOKE D "equal" USING T RETURNING R
           DISPLAY R
           INVOKE D "moveValue" USING S
           INVOKE D "display"
           DISPLAY "|"
           INVOKE D "resetValue" USING S
           INVOKE D "sizeInBytes" RETURNING L
           DISPLAY L
           MOVE 3 TO L
           INVOKE S "growTo" USING L
           INVOKE S "display"
           DISPLAY "|"
           MOVE '"a.b"' TO X
           MOVE 5 TO L
           INVOKE CharacterArray "withLengthValue" USING L X RETURNING S
           INVOKE S "asInternalFilename" RETURNING S
           INVOKE S "display"
           DISPLAY "|"
           INVOKE ByteArray "ofReferences" USING I RETURNING D
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM TEXTS.
