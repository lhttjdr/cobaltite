       IDENTIFICATION DIVISION.
       PROGRAM-ID. PAGES.
      * Native OO COBOL of Micro Focus: the last pages of CharacterArray
      * and Filename (Server Express 4.0 SP2) which no test named, in a
      * compiled program. Of CharacterArray "asCharacterArray"
      * (clchar01), "getValueZ" and "asParameter" with a null after the
      * characters (clchar0r, clchar07), "getValueWithSize" (clchar0q),
      * "copyFromTo" (clchar0i), "asCOMP5" (clchar02), "concatZ"
      * (clchar0g), "containsCharacters" (clchar0h),
      * "indexOfSubCollection" (clchar13) and "asArrayOfSubStrings"
      * (clchar1b); of Filename "sizeInBytes" (clflnm0z),
      * "containsCharacters" (clflnm08), "asParameter" (clflnm04) and
      * "finalize" (clflnm0g). "ofReferences" of CharacterArray raises
      * an exception (clchar15), which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Filename IS CLASS "filename".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 U OBJECT REFERENCE.
       01 F OBJECT REFERENCE.
       01 X PIC X(12) VALUE "ab cd 42".
       01 Z.
           05 FILLER PIC X(2) VALUE "ef".
           05 FILLER PIC X VALUE LOW-VALUE.
       01 W PIC X(10).
       01 V PIC X(4).
       01 N PIC S9(9) COMP-5.
       01 M PIC S9(9) COMP-5.
       01 K PIC 9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 FN PIC X(14) VALUE "c:\dos\a.txt".
       01 FW PIC X(14).
       PROCEDURE DIVISION.
           MOVE 8 TO N
           INVOKE CharacterArray "withLengthValue" USING N X
               RETURNING S
           INVOKE S "asCharacterArray" RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           MOVE ALL "*" TO W
           INVOKE S "getValueZ" RETURNING W
           IF W(9:1) = LOW-VALUE
               DISPLAY W(1:8) "|null"
           END-IF
           MOVE ALL "*" TO W
           INVOKE S "asParameter" RETURNING W
           IF W(9:1) = LOW-VALUE
               DISPLAY W(1:8) "|null"
           END-IF
           MOVE ALL "*" TO V
           MOVE 2 TO M
           INVOKE S "getValueWithSize" USING M RETURNING V
           DISPLAY V(1:2) "|"
           MOVE 7 TO N
           MOVE 8 TO M
           INVOKE S "copyFromTo" USING N M RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE T "asCOMP5" RETURNING N
           DISPLAY N
           INVOKE S "concatZ" USING Z RETURNING T
           INVOKE T "display"
           DISPLAY "|"
           INVOKE S "containsCharacters" RETURNING R
           DISPLAY R
           MOVE 4 TO N
           MOVE 5 TO M
           INVOKE S "copyFromTo" USING N M RETURNING U
           MOVE 1 TO M
           INVOKE S "indexOfSubCollection" USING U M RETURNING N
           DISPLAY N
           INVOKE S "asArrayOfSubStrings" RETURNING T
           INVOKE T "size" RETURNING N
           DISPLAY N
           MOVE 3 TO M
           INVOKE T "at" USING M RETURNING U
           INVOKE U "display"
           DISPLAY "|"
           MOVE 12 TO N
           INVOKE Filename "withLengthValue" USING N FN RETURNING F
           INVOKE F "sizeInBytes" RETURNING K
           DISPLAY K
           INVOKE F "containsCharacters" RETURNING R
           DISPLAY R
           MOVE ALL "*" TO FW
           INVOKE F "asParameter" RETURNING FW
           IF FW(13:1) = LOW-VALUE
               DISPLAY FW(1:12) "|null"
           END-IF
           INVOKE F "finalize" RETURNING F
           IF F = NULL
               DISPLAY "null"
           END-IF
           MOVE 3 TO N
           INVOKE CharacterArray "ofReferences" USING N RETURNING T
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM PAGES.
