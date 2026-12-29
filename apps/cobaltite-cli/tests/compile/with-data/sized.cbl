       CLASS-ID. Sized DATA IS PROTECTED INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Sized IS CLASS "sized"
           Base IS CLASS "base".
       PROCEDURE DIVISION.
           MOVE 1 TO storageRequirements
           EXIT PROGRAM.
       CLASS-OBJECT.
       OBJECT-STORAGE SECTION.
       01 storageRequirements PIC 9(4) VALUE 9.
       METHOD-ID. "needs".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE storageRequirements TO L
           EXIT METHOD.
       END METHOD "needs".
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Sized.
