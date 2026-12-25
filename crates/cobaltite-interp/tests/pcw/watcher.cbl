      * A dependent which tells what changed of it gives.
       CLASS-ID. Watcher DATA IS PROTECTED
               INHERITS FROM Dependent WITH DATA.
       OBJECT SECTION.
       CLASS-CONTROL.
           Watcher IS CLASS "watcher"
           Dependent IS CLASS "dependnt".
       OBJECT.
       METHOD-ID. "changed".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION USING L RETURNING R.
           IF L = SELF
               DISPLAY "itself"
           ELSE
               DISPLAY "told"
           END-IF
           SET R TO SELF
           EXIT METHOD.
       END METHOD "changed".
       END OBJECT.
       END CLASS Watcher.
