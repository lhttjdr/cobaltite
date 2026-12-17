       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEXTS.
      * Native OO COBOL of Micro Focus: CharacterArray by the rule
      * run.dbcs-environment, in a compiled program. chararry.cbl of
      * Personal COBOL for Windows 1.1 asks DBCSCharacterArray "if not
      * isSBCSEnv": "isDBCSStringLengthValue" in "setValue" (line
      * 487), which "withLengthValue" (clchar1f; line 64), "concat"
      * (clchar0f; line 574) and "asUppercase" (clchar0a; line 746)
      * send, and "charLengthInBytes" in "atPut" (clchar0b; line
      * 773); "withValue" (clchar1g; line 130) gives it the whole work.
      * Without the rule, executed where the bytes have none of x"80"
      * or more, single-byte in every code set (cyswit, gsfeat), and
      * refused at "withLengthValue" of J.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 U OBJECT REFERENCE.
       01 P PIC X(6) VALUE "banana".
       01 J PIC X(6) VALUE X"82A0616E616E".
       01 Z.
           05 FILLER PIC X(5) VALUE "apple".
           05 FILLER PIC X VALUE LOW-VALUE.
       01 C PIC X VALUE "N".
       01 N3 PIC S9(9) COMP-5 VALUE 3.
       01 N6 PIC S9(9) COMP-5 VALUE 6.
       PROCEDURE DIVISION.
           INVOKE CharacterArray "fromBuffer" USING N6 P RETURNING S
           INVOKE CharacterArray "withAll" USING S RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE CharacterArray "withLengthValue" USING N6 P
               RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE S "atPut" USING N3 C
           INVOKE S "concat" USING T RETURNING U
           INVOKE U "display"
           DISPLAY "|"
           INVOKE S "asUppercase" RETURNING U
           INVOKE U "display"
           DISPLAY "|"
           INVOKE CharacterArray "withLengthValue" USING N6 J
               RETURNING U
           DISPLAY "high"
           INVOKE CharacterArray "withValue" USING Z RETURNING U
           INVOKE U "display"
           DISPLAY "|"
           STOP RUN.
       END PROGRAM TEXTS.
