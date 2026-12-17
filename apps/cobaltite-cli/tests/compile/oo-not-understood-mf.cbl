       IDENTIFICATION DIVISION.
       PROGRAM-ID. ASKING.
      * Native OO COBOL of Micro Focus: "whatdidntIUnderstand" of Base,
      * "Return the message this object did not understand. This should
      * only be called for a user defined exception handler for the
      * doesnotunderstand message" (clbase25 of Server Express 2.0 and
      * 4.0 SP2), as a CharacterArray: by a literal, by an item, and in
      * a handler which another object's handler runs.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Parrot IS CLASS "parrot".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 M PIC X(10) VALUE "swim".
       PROCEDURE DIVISION.
           INVOKE Parrot "new" RETURNING A
           INVOKE Parrot "new" RETURNING B
           INVOKE A "fly"
           INVOKE A M
           INVOKE A "set" USING B
           INVOKE A "hop"
           STOP RUN.
       END PROGRAM ASKING.
       CLASS-ID. Parrot INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Parrot IS CLASS "parrot"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Other OBJECT REFERENCE.
       METHOD-ID. "set".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           SET Other TO L
           EXIT METHOD.
       END METHOD "set".
       METHOD-ID. "doesNotUnderstand".
       LOCAL-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       PROCEDURE DIVISION.
           IF Other NOT = NULL
               INVOKE Other "sing"
           END-IF
           INVOKE SELF "whatdidntIUnderstand" RETURNING S
           INVOKE S "display"
           DISPLAY " not understood"
           EXIT METHOD.
       END METHOD "doesNotUnderstand".
       END OBJECT.
       END CLASS Parrot.
