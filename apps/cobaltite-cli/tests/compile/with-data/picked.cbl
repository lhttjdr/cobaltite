       CLASS-ID. Picked INHERITS FROM Sized WITH DATA.
       OBJECT SECTION.
       CLASS-CONTROL.
           Picked IS CLASS "picked"
           Sized IS CLASS "sized".
       PROCEDURE DIVISION.
           MOVE 32 TO storageRequirements
           EXIT PROGRAM.
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Picked.
       CLASS-ID. Plain INHERITS FROM Sized WITH DATA.
       OBJECT SECTION.
       CLASS-CONTROL.
           Plain IS CLASS "plain"
           Sized IS CLASS "sized".
       CLASS-OBJECT.
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Plain.
