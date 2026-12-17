       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: dependents of objects of the
      * class library which inherit from Dependent (cldepn00): a
      * CharacterArray and an OrderedCollection, which are Collections
      * (clcoll00), and a Callback, which is an entryCallback
      * (clentr00). "addDependent" (cldepn01), "changed" (cldepn02)
      * and "removeDependent" (cldepn07) as dependnt.cbl of Personal
      * COBOL 1.1 has them. "copy" (clbase0d) of one with dependents
      * is not executed, as the copy would have the same lists of
      * dependents, which its "finalize" destroys, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Clerk IS CLASS "clerk"
           CharacterArray IS CLASS "chararry"
           OrderedCollection IS CLASS "ordrdcll"
           Callback IS CLASS "callback".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 K OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 6.
       01 X PIC X(6) VALUE "banana".
       01 M PIC X(5) VALUE "greet".
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE Clerk "new" RETURNING C
           INVOKE CharacterArray "withLengthValue" USING N X RETURNING S
           INVOKE S "addDependent" USING C
           INVOKE S "changed" USING A
           INVOKE Callback "new" USING A M RETURNING K
           INVOKE A "addDependent" USING K
           INVOKE K "addDependent" USING C
           INVOKE A "changed" USING A
           INVOKE OrderedCollection "ofReferences" USING N RETURNING O
           INVOKE O "addDependent" USING C
           INVOKE O "removeDependent" USING C
           INVOKE O "changed" USING A
           DISPLAY "none"
           INVOKE S "copy" RETURNING T
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Account INHERITS FROM Dependent.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Dependent IS CLASS "dependnt".
       OBJECT.
       METHOD-ID. "greet".
       PROCEDURE DIVISION.
           DISPLAY "hello"
           EXIT METHOD.
       END METHOD "greet".
       END OBJECT.
       END CLASS Account.
       CLASS-ID. Clerk INHERITS FROM Dependent.
       OBJECT SECTION.
       CLASS-CONTROL.
           Clerk IS CLASS "clerk"
           Dependent IS CLASS "dependnt".
       OBJECT.
       METHOD-ID. "changed".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           DISPLAY "own"
           INVOKE L "greet"
           EXIT METHOD.
       END METHOD "changed".
       END OBJECT.
       END CLASS Clerk.
