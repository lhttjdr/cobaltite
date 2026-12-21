       CLASS-ID. Dependent DATA IS PROTECTED INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Dependent IS CLASS "dependnt"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "changed".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           DISPLAY "its own"
           EXIT METHOD.
       END METHOD "changed".
       END OBJECT.
       END CLASS Dependent.
