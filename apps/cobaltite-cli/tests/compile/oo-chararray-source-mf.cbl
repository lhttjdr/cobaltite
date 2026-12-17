       IDENTIFICATION DIVISION.
       PROGRAM-ID. STRINGS.
      * Native OO COBOL of Micro Focus: what the pages of CharacterArray
      * do not tell, as chararry.cbl of Personal COBOL for Windows 1.1
      * (1996) does it, in a compiled program. "compareTo", "lessThan",
      * "greaterThanOrEqual" (clchar0e, clchar0z, clchar0t) and "equal"
      * (clchar0l) compare as alphanumeric items, the shorter with
      * spaces after it; "lessThanbyLengthValue" (clchar11) and
      * "equalsIgnoreCasebyLengthValue" (clchar17); "hash" (clchar0x);
      * "description" (clchar0j); "isCompatible" (clchar0y);
      * "withSpaceTerminator" (clchar1j); "ofValues" (clchar16);
      * "growTo" (clchar0u) of SequencedCollection; "asPicX" and
      * "asCOMP5Object" (clchar08, clchar03); "concat" with cobolpicx
      * (clchar0f); ByteArray where picx.cbl does the same (clbyar00,
      * clbyar0d); "setPath" of Filename with a CharacterArray
      * (clflnm0w). "getValueWithSizeAtPosition" ends the run, as its
      * page does not tell where it counts from (clchar0w).
      * With run.dbcs-environment = false, as rules/oo-chararray-source
      * -mf.toml has it, as "withSpaceTerminator" asks
      * dbcsEnvironmentStatus (chararry.cbl, line 157).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           ByteArray IS CLASS "bytearry"
           cobolpicx IS CLASS "picx"
           COBOLComp5 IS CLASS "comp5"
           Filename IS CLASS "filename".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 U OBJECT REFERENCE.
       01 V OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 H PIC S9(9) COMP-5.
       01 K PIC 9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 C PIC X.
       01 G PIC X(3).
       01 X PIC X(12).
       01 Y PIC X(24).
       PROCEDURE DIVISION.
           MOVE 5 TO N
           MOVE "apple" TO X
           INVOKE CharacterArray "withLengthValue" USING N X
               RETURNING S
           MOVE 6 TO N
           MOVE "banana" TO X
           INVOKE CharacterArray "withLengthValue" USING N X
               RETURNING T
           MOVE 7 TO N
           MOVE "apple" TO X
           INVOKE CharacterArray "withLengthValue" USING N X
               RETURNING U
           INVOKE S "compareTo" USING T RETURNING L
           DISPLAY L
           INVOKE T "compareTo" USING S RETURNING L
           DISPLAY L
           INVOKE S "lessThan" USING T RETURNING R
           DISPLAY R
           INVOKE S "greaterThanOrEqual" USING U RETURNING R
           DISPLAY R
           INVOKE S "equal" USING U RETURNING R
           DISPLAY R
           MOVE "apricot" TO Y
           MOVE 3 TO N
           INVOKE S "lessThanbyLengthValue" USING N Y RETURNING R
           DISPLAY R
           MOVE "APPLEX" TO Y
           MOVE 5 TO N
           INVOKE S "equalsIgnoreCasebyLengthValue" USING N Y
               RETURNING R
           DISPLAY R
           MOVE 4 TO N
           MOVE "ab" TO X
           INVOKE CharacterArray "withLengthValue" USING N X
               RETURNING V
           INVOKE V "hash" RETURNING H
           DISPLAY H
           INVOKE V "description" RETURNING T
           INVOKE T "display"
           DISPLAY "."
           INVOKE V "isCompatible" USING S RETURNING R
           DISPLAY R
           MOVE "pear tree" TO X
           INVOKE CharacterArray "withSpaceTerminator" USING X
               RETURNING T
           INVOKE T "display"
           DISPLAY "."
           MOVE 5 TO N
           INVOKE CharacterArray "ofValues" USING V N RETURNING T
           INVOKE T "size" RETURNING L
           DISPLAY L
           MOVE 6 TO N
           INVOKE V "growTo" USING N RETURNING T
           IF T = V
               DISPLAY "self"
           END-IF
           INVOKE V "at" USING N RETURNING C
           IF C = LOW-VALUE
               DISPLAY "low"
           END-IF
           MOVE 1 TO N
           INVOKE V "growTo" USING N
           INVOKE V "display"
           DISPLAY "."
           INVOKE S "asPicX" RETURNING U
           INVOKE U "size" RETURNING L
           DISPLAY L
           INVOKE S "concat" USING U RETURNING T
           INVOKE T "display"
           DISPLAY "."
           INVOKE S "compareTo" USING U RETURNING L
           DISPLAY L
           MOVE 2 TO N
           MOVE "42" TO X
           INVOKE ByteArray "withLengthValue" USING N X RETURNING T
           INVOKE T "asCOMP5Object" RETURNING U
           INVOKE U "getValue" RETURNING K
           DISPLAY K
           MOVE 3 TO N
           MOVE "43" TO X
           INVOKE ByteArray "withLengthValue" USING N X RETURNING U
           INVOKE T "compareTo" USING U RETURNING L
           DISPLAY L
           INVOKE T "hash" RETURNING H
           DISPLAY H
           MOVE 15 TO N
           MOVE "c:\dos\fred.txt" TO Y
           INVOKE Filename "withLengthValue" USING N Y RETURNING U
           MOVE 3 TO N
           MOVE "d:\" TO X
           INVOKE CharacterArray "withLengthValue" USING N X
               RETURNING T
           INVOKE U "setPath" USING T
           MOVE SPACES TO Y
           INVOKE U "getValue" RETURNING Y
           DISPLAY Y
           MOVE 1 TO N
           INVOKE S "getValueWithSizeAtPosition" USING N N
               RETURNING G
           DISPLAY "not here"
           STOP RUN.
