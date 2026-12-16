       CLASS-ID. Account DATA IS PROTECTED INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       CLASS-OBJECT.
       OBJECT-STORAGE SECTION.
       01 Made PIC 9 VALUE 3.
       END CLASS-OBJECT.
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Item PIC X(5) VALUE "start".
       METHOD-ID. "setItem".
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           MOVE L TO Item
           EXIT METHOD.
       END METHOD "setItem".
       METHOD-ID. "item".
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION RETURNING L.
           MOVE Item TO L
           EXIT METHOD.
       END METHOD "item".
       END OBJECT.
       END CLASS Account.
