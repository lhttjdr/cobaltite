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
           ¸ýºÂ¦¡ IS CLASS "¸ýºÂ¦¡"
           ¢ò IS CLASS "¢ò".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE ¸ýºÂ¦¡ "new" RETURNING A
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
           INVOKE ¸ýºÂ¦¡ "Name" RETURNING T
           INVOKE T "display"
           DISPLAY " "
           INVOKE ¸ýºÂ¦¡ "display"
           DISPLAY " "
           INVOKE A "Èô¤Ö¦Á"
           INVOKE ¢ò "new" RETURNING A
           INVOKE A "className" RETURNING T
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. ¸ýºÂ¦¡ INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           ¸ýºÂ¦¡ IS CLASS "¸ýºÂ¦¡"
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
       END CLASS ¸ýºÂ¦¡.
       CLASS-ID. ¢ò INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           ¢ò IS CLASS "¢ò"
           Base IS CLASS "base".
       END CLASS ¢ò.
