       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: "isDBCSEnvironment" of Base,
      * "Answer true if we are in a DBCS environment otherwise return
      * false" (clbase14), in a compiled program.
      * Without run.dbcs-environment, which MF-run does not set as it is
      * the system's (base.cbl of Personal COBOL 1.1 asks CBL_GET_OS_INFO),
      * "isDBCSEnvironment" is refused, with the name of the rule.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Doer IS CLASS "doer"
           DBCSCharacterArray IS CLASS "dbcsarry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 R PIC 99 COMP-5.
       01 I PIC S9(9) COMP-5 VALUE 6.
       01 X PIC X(6) VALUE "banana".
       PROCEDURE DIVISION.
           INVOKE Doer "new" RETURNING O
           INVOKE O "isDBCSEnvironment" RETURNING R
           DISPLAY R
           INVOKE Doer "isDBCSEnvironment" RETURNING R
           DISPLAY R
           INVOKE DBCSCharacterArray "withLengthValue" USING I X
               RETURNING S
           DISPLAY "not here"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Doer INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Doer IS CLASS "doer"
           Base IS CLASS "base".
       OBJECT.
       END OBJECT.
       END CLASS Doer.
