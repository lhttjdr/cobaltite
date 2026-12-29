      * An error of an INVOKE which goes on after the method of a signal
      * has the position of the INVOKE, not of the end of that
      * method (clbase0a).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Switch IS CLASS "switch"
           Lamp IS CLASS "lamp".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 4.
       01 K PIC S9(9) COMP-5 VALUE 2.
       PROCEDURE DIVISION.
           INVOKE Switch "new" RETURNING S
           INVOKE Lamp "new" RETURNING A
           INVOKE S "makeComponent"
           INVOKE S "defineOutSignal" USING z"on"
           INVOKE A "makeComponent"
           INVOKE A "defineInSocket" USING z"in"
           INVOKE A "defineInSignal" USING z"on" z"in" z"onOn"
           INVOKE A "defineInSocket" USING z"in2"
           INVOKE A "defineInSignal" USING z"on" z"in2" z"none"
           INVOKE S "connect" USING A z"in"
           INVOKE S "connect" USING A z"in2"
           DISPLAY "A"
           INVOKE S "signal" USING z"on"
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Switch INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Switch IS CLASS "switch"
           Base IS CLASS "base".
       OBJECT.
       END OBJECT.
       END CLASS Switch.
       CLASS-ID. Lamp INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Lamp IS CLASS "lamp"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "onOn".
       PROCEDURE DIVISION.
           DISPLAY "onOn"
           EXIT METHOD.
       END METHOD "onOn".
       END OBJECT.
       END CLASS Lamp.
