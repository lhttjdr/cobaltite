       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: the collections of the class
      * library in a compiled program. A Dictionary "ofValues" with
      * Association as its template (cldict0u, 7.3), SET to a class
      * of the class library (5.1.2); a Bag "ofReferences" (clbagg0a);
      * a ValueSet and an IdentitySet (clvalu00, cliset00) with
      * "copy" (clvalu05) and "minus" (clvalu0a); an
      * IdentityDictionary (clidic00); a Bag "ofValues" of COBOLComp5
      * (18.2.1, clbagg0b); an Array "ofValues" of a clone of
      * cobolpicx (clintr0j, clseqn0t); a Dictionary of a clone of
      * Association (7.3); an OrderedCollection "ofValues". "at" of a
      * key which the Dictionary does not have raises an exception,
      * which ends the run (cldict05, 20.2.6).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           CharacterArray IS CLASS "chararry"
           Dictionary IS CLASS "dictinry"
           Association IS CLASS "associtn"
           Bag IS CLASS "bag"
           Array IS CLASS "array"
           OrderedCollection IS CLASS "ordrdcll"
           ValueSet IS CLASS "valueset"
           IdentitySet IS CLASS "iset"
           IdentityDictionary IS CLASS "idictnry"
           COBOLComp5 IS CLASS "comp5"
           cobolpicx IS CLASS "picx".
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
       01 H PIC X(3).
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE Dictionary "ofValues" USING Association I
               RETURNING D
           INVOKE CharacterArray "withLengthValue" USING I X
               RETURNING S
           INVOKE Account "new" RETURNING A
           INVOKE D "atPut" USING S A
           INVOKE D "size" RETURNING L
           DISPLAY L
           INVOKE CharacterArray "withLengthValue" USING I X
               RETURNING T
           INVOKE D "at" USING T RETURNING U
           IF U = A DISPLAY "found" END-IF
           INVOKE D "includesKey" USING T RETURNING R
           DISPLAY R
           MOVE "cherry" TO X
           INVOKE CharacterArray "withLengthValue" USING I X
               RETURNING T
           INVOKE D "atOrNil" USING T RETURNING U
           IF U = NULL DISPLAY "nil" END-IF
           INVOKE D "atPut" USING T A
           INVOKE D "occurrencesOf" USING A RETURNING L
           DISPLAY L
           INVOKE D "removeKey" USING S
           INVOKE D "size" RETURNING L
           DISPLAY L
           SET U TO Association
           INVOKE Dictionary "ofValues" USING U I RETURNING U
           INVOKE U "isEmpty" RETURNING R
           DISPLAY R
      * A Bag counts elements of the same value (clbagg00).
           INVOKE Bag "ofReferences" USING I RETURNING U
           INVOKE U "add" USING S
           MOVE "banana" TO X
           INVOKE CharacterArray "withLengthValue" USING I X
               RETURNING T
           MOVE 2 TO L
           INVOKE U "addwithOccurrences" USING T L
           INVOKE U "occurrencesOf" USING S RETURNING L
           DISPLAY L
           INVOKE U "remove" USING T
           INVOKE U "size" RETURNING L
           DISPLAY L
      * A ValueSet compares by "equal", an IdentitySet by reference.
           INVOKE ValueSet "ofReferences" USING I RETURNING U
           INVOKE U "add" USING S
           INVOKE U "add" USING T
           INVOKE U "size" RETURNING L
           DISPLAY L
           INVOKE IdentitySet "ofReferences" USING I RETURNING U
           INVOKE U "add" USING S
           INVOKE U "add" USING T
           INVOKE U "copy" RETURNING A
           INVOKE A "remove" USING S
           INVOKE A "size" RETURNING L
           DISPLAY L
           INVOKE U "minus" USING A RETURNING A
           INVOKE A "includes" USING S RETURNING R
           DISPLAY R
           INVOKE IdentityDictionary "ofValues" USING Association I
               RETURNING U
           INVOKE U "atPut" USING S T
           INVOKE U "includesKey" USING S RETURNING R
           DISPLAY R
           INVOKE U "includesKey" USING T RETURNING R
           DISPLAY R
      * Collections of values.
           INVOKE Bag "ofValues" USING COBOLComp5 I RETURNING U
           MOVE 7 TO L
           INVOKE U "add" USING L
           INVOKE U "add" USING L
           INVOKE U "occurrencesOf" USING L RETURNING L
           DISPLAY L
           MOVE 3 TO L
           INVOKE cobolpicx "newClass" USING L RETURNING T
           MOVE 2 TO L
           INVOKE Array "ofValues" USING T L RETURNING U
           MOVE "abc" TO H
           MOVE 1 TO L
           INVOKE U "atPut" USING L H
           MOVE SPACES TO H
           INVOKE U "at" USING L RETURNING H
           DISPLAY H
           SET A TO NULL
           INVOKE Association "newClass" USING T A RETURNING U
           INVOKE Dictionary "ofValues" USING U I RETURNING U
           MOVE "key" TO H
           INVOKE U "atPut" USING H S
           INVOKE U "at" USING H RETURNING A
           INVOKE A "display"
           DISPLAY "|"
           INVOKE OrderedCollection "ofValues" USING COBOLComp5 I
               RETURNING U
           MOVE 5 TO L
           INVOKE U "add" USING L
           MOVE 3 TO L
           INVOKE U "addFirst" USING L
           MOVE 1 TO L
           INVOKE U "at" USING L RETURNING L
           DISPLAY L
           INVOKE D "at" USING S RETURNING U
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       END CLASS Account.
