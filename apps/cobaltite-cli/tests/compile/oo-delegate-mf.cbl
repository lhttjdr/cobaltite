       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: "setDelegate" of Base, whose
      * delegate "acts as the delegate for this object if the message
      * is not understood" (clbase1x, cldelg00), with the parameters
      * and RETURNING of the INVOKE: an object written in COBOL and a
      * CharacterArray; "removeDelegate" (clbase1r). Delegates which
      * lead back to the object are not executed, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Clerk IS CLASS "clerk"
           CharacterArray IS CLASS "chararry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 V PIC S9(9) COMP-5 VALUE 21.
       01 T PIC S9(9) COMP-5.
       01 N PIC S9(9) COMP-5 VALUE 6.
       01 X PIC X(6) VALUE "banana".
       01 Y PIC X(6).
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE Clerk "new" RETURNING C
           INVOKE A "setDelegate" USING C
           INVOKE A "twice" USING BY VALUE V RETURNING T
           DISPLAY T
           INVOKE CharacterArray "withLengthValue" USING N X
               RETURNING S
           INVOKE A "setDelegate" USING S
           INVOKE A "getValue" RETURNING Y
           DISPLAY Y
           INVOKE A "removeDelegate"
           INVOKE A "setDelegate" USING C
           INVOKE C "setDelegate" USING A
           INVOKE A "nothing"
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       OBJECT.
       END OBJECT.
       END CLASS Account.
       CLASS-ID. Clerk INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Clerk IS CLASS "clerk"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "twice".
       LINKAGE SECTION.
       01 L PIC S9(9) COMP-5.
       01 R PIC S9(9) COMP-5.
       PROCEDURE DIVISION USING BY VALUE L RETURNING R.
           COMPUTE R = 2 * L
           EXIT METHOD.
       END METHOD "twice".
       END OBJECT.
       END CLASS Clerk.
