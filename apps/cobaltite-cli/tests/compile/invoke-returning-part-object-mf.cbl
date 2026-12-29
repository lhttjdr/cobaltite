      * A method gives an object, which a part cannot take
      * (HRLHLHPDF90D; the class library reference).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLIENT.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       01 X PIC X(6) VALUE "banana".
       01 L PIC S9(9) COMP-5 VALUE 6.
       01 T PIC X(10) VALUE ALL "-".
       PROCEDURE DIVISION.
           INVOKE CharacterArray "withLengthValue" USING L X
               RETURNING S
           DISPLAY "A"
           INVOKE S "asUppercase" RETURNING T(1:4)
           DISPLAY "BACK"
           STOP RUN.
       END PROGRAM CLIENT.
