       IDENTIFICATION DIVISION.
       PROGRAM-ID. ONE.
      * Native OO COBOL of Micro Focus, in a compiled program:
      * "asArray" and "asOrderedCollection" (clcoll03, clcoll12) of a
      * Bag, a ValueSet and an IdentitySet, which "store non-ordered
      * elements" (clbagg00, clvalu00, cliset00), with one element or
      * none, where there is no order to choose, as dependnt.cbl of
      * Personal COBOL for Windows 1.1 asks it in "changed". "size"
      * (clcoll0o) goes into a PIC X(4) COMP-5, as there, which has
      * the same number as the PIC S9(9) COMP-5 of the method when it
      * is not below zero (HRLHLHOOXT07); "compareTo" (clchar0e)
      * giving -1 into it ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Bag IS CLASS "bag"
           ValueSet IS CLASS "valueset"
           IdentitySet IS CLASS "iset".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 E OBJECT REFERENCE.
       01 F OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 V OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 X OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 K PIC X(4) COMP-5.
       01 D PIC 9(4).
       01 W PIC X(4) VALUE "abcd".
       01 Z PIC X(4) VALUE "abce".
       PROCEDURE DIVISION.
           INVOKE CharacterArray "withLengthValue" USING N W
               RETURNING E
           INVOKE CharacterArray "withLengthValue" USING N Z
               RETURNING F
      * None.
           INVOKE Bag "ofReferences" USING N RETURNING B
           INVOKE B "asArray" RETURNING C
           INVOKE C "size" RETURNING K
           MOVE K TO D
           DISPLAY "bag none " D
           INVOKE ValueSet "ofReferences" USING N RETURNING V
           INVOKE V "asOrderedCollection" RETURNING C
           INVOKE C "size" RETURNING K
           MOVE K TO D
           DISPLAY "valueset none " D
      * One.
           INVOKE B "add" USING E
           INVOKE B "asOrderedCollection" RETURNING C
           INVOKE C "size" RETURNING K
           MOVE K TO D
           DISPLAY "bag one " D
           INVOKE C "at" USING K RETURNING X
           IF X = E
               DISPLAY "bag same"
           END-IF
           INVOKE V "add" USING E
           INVOKE V "asArray" RETURNING C
           INVOKE C "size" RETURNING K
           MOVE K TO D
           DISPLAY "valueset one " D
           INVOKE C "at" USING K RETURNING X
           IF X = E
               DISPLAY "valueset same"
           END-IF
           INVOKE IdentitySet "ofReferences" USING N RETURNING S
           INVOKE S "add" USING E
           INVOKE S "asArray" RETURNING C
           INVOKE C "size" RETURNING K
           MOVE K TO D
           DISPLAY "identityset one " D
      * Below zero into the item without a sign.
           INVOKE E "compareTo" USING F RETURNING K
           DISPLAY "not here"
           STOP RUN.
