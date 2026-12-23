      * Names which the class library gives the program are in the
      * encoding of the source, as the file of the class in
      * CLASS-CONTROL (11.2), in lower case: "Name" (clbeha0i),
      * "className" (clbase06), "description" (clbase0j), "display"
      * (17.4.1) and "whatdidntIUnderstand" (clbase25). A name in
      * lower case which the encoding does not have, a-ring of the
      * file of the angstrom sign, ends the run. Run and compiled the
      * same (T0311).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           å˚ç¿Éü IS CLASS "å˚ç¿Éü"
           Å IS CLASS "Å".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE å˚ç¿Éü "new" RETURNING A
           INVOKE A "display"
           DISPLAY " "
           INVOKE A "displayRecursion"
           DISPLAY " "
           INVOKE A "className" RETURNING T
           INVOKE T "display"
           DISPLAY " "
           INVOKE A "description" RETURNING T
           INVOKE T "display"
           DISPLAY " "
           INVOKE å˚ç¿Éü "Name" RETURNING T
           INVOKE T "display"
           DISPLAY " "
           INVOKE å˚ç¿Éü "display"
           DISPLAY " "
           INVOKE A "îÚÇ‘Éø"
           INVOKE A "äO@"
           INVOKE Å "new" RETURNING A
           INVOKE A "className" RETURNING T
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. å˚ç¿Éü INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           å˚ç¿Éü IS CLASS "å˚ç¿Éü"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "doesNotUnderstand".
       LOCAL-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE SELF "whatdidntIUnderstand" RETURNING S
           INVOKE S "display"
           DISPLAY " not understood"
           EXIT METHOD.
       END METHOD "doesNotUnderstand".
       END OBJECT.
       END CLASS å˚ç¿Éü.
       CLASS-ID. Å INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Å IS CLASS "Å"
           Base IS CLASS "base".
       END CLASS Å.
