       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: "isDBCSEnvironment" of Base,
      * "Answer true if we are in a DBCS environment otherwise return
      * false" (clbase14), in a compiled program.
      * With run.dbcs-environment = true (rules/oo-dbcs-true-mf.toml),
      * "isDBCSEnvironment" answers 1 (clbase14), and DBCSCharacterArray
      * is refused, as which bytes make a double-byte character depends
      * on the code set of the locale (cldbar0l, cyaenv).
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
