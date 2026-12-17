       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASKING.
      * Methods of Base and Behavior of the class library of Micro Focus
      * whose pages tell all they do: "Answer true if the receiver is a
      * window, else answer false" (clbase1k) and the like, "Return 0
      * inidcating this is not a COBOL Comp-5 object" (clbase12),
      * "isMetaClass" of Base (clbase1b) and Behavior (clbeha0e),
      * "doIdleProcessing" (clbase0p), "prepareToBeSaved" (clbase1o),
      * "readyForApplicationStart" (clbase1p),
      * "initializeClassExtension" (clbeha0l), "species" (clbase22),
      * "baseClass" (clbeha04), "superclass" (clbeha0o), "isTypeOf"
      * (clbase1j), "isSubclass" (clbeha0f) and "isimmediatesubclass"
      * (clbeha0n).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Dog IS CLASS "dog".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 K OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 P OBJECT REFERENCE.
       01 B PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE Animal "new" RETURNING A
           INVOKE Dog "new" RETURNING D
           INVOKE D "isWindow" RETURNING B
           DISPLAY "isWindow " B
           INVOKE D "isSequenced" RETURNING B
           DISPLAY "isSequenced " B
           INVOKE Dog "isMenu" RETURNING B
           DISPLAY "isMenu of the class " B
           INVOKE D "isComp5" RETURNING B
           DISPLAY "isComp5 " B
           INVOKE D "isMetaClass" RETURNING B
           DISPLAY "isMetaClass " B
           INVOKE Dog "isMetaClass" RETURNING B
           DISPLAY "isMetaClass of the class " B
           INVOKE D "doIdleProcessing" RETURNING B
           DISPLAY "doIdleProcessing " B
           INVOKE D "prepareToBeSaved"
           INVOKE D "readyForApplicationStart"
           INVOKE Dog "initializeClassExtension"
           INVOKE D "species" RETURNING S
           INVOKE Dog "baseClass" RETURNING K
           INVOKE S "equal" USING K RETURNING B
           DISPLAY "species is the class " B
           INVOKE Dog "superclass" RETURNING P
           INVOKE D "isTypeOf" USING P RETURNING B
           DISPLAY "a dog is an animal " B
           INVOKE A "isTypeOf" USING K RETURNING B
           DISPLAY "an animal is a dog " B
           INVOKE D "isTypeOf" USING K RETURNING B
           DISPLAY "a dog is a dog " B
           INVOKE Dog "isSubclass" USING P RETURNING B
           DISPLAY "Dog is a subclass of Animal " B
           INVOKE Dog "isimmediatesubclass" USING P RETURNING B
           DISPLAY "and an immediate one " B
           INVOKE P "isSubclass" USING K RETURNING B
           DISPLAY "Animal is a subclass of Dog " B
           INVOKE Dog "isSubclass" USING K RETURNING B
           DISPLAY "Dog is a subclass of Dog " B
           STOP RUN.
       END PROGRAM ASKING.
       CLASS-ID. Animal INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Animal IS CLASS "animal"
           Base IS CLASS "base".
       END CLASS Animal.
       CLASS-ID. Dog INHERITS FROM Animal.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dog IS CLASS "dog"
           Animal IS CLASS "animal".
       END CLASS Dog.
