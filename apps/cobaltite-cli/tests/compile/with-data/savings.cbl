       CLASS-ID. Savings INHERITS FROM Account WITH DATA.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Savings IS CLASS "savings".
       CLASS-OBJECT.
       METHOD-ID. "made".
       LINKAGE SECTION.
       01 L PIC 9.
       PROCEDURE DIVISION RETURNING L.
           MOVE Made TO L
           EXIT METHOD.
       END METHOD "made".
       END CLASS-OBJECT.
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Own PIC 9 VALUE 7.
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY Item Own
           EXIT METHOD.
       END METHOD "show".
       METHOD-ID. "touch".
       PROCEDURE DIVISION.
           MOVE "abcde" TO Item
           EXIT METHOD.
       END METHOD "touch".
       END OBJECT.
       END CLASS Savings.
