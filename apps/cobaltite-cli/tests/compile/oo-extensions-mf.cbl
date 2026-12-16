       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: a class extension, whose
      * methods a CALL of it registers, which subclasses of the class
      * it extends inherit, with SUPER of that class; a class which
      * does not inherit them does not understand them.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Gold IS CLASS "gold"
           Extra IS CLASS "extra".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 N PIC S9(7)V99 VALUE 10.
       01 E PIC -9(7).99.
       01 SAME-ONE PIC 99 COMP-5.
       01 EXT PIC X(8) VALUE "Extra".
       PROCEDURE DIVISION.
           CALL "extra"
           INVOKE Gold "new" RETURNING A
           INVOKE A "double" USING N
           INVOKE A "more" USING N
           INVOKE A "balance" RETURNING N
           MOVE N TO E
           DISPLAY E
           INVOKE Gold "label" RETURNING SAME-ONE
           DISPLAY SAME-ONE
           INVOKE Account "new" RETURNING B
           INVOKE B "double" USING N
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Balance PIC S9(7)V99 VALUE 0.
       METHOD-ID. "deposit".
       LINKAGE SECTION.
       01 L PIC S9(7)V99.
       PROCEDURE DIVISION USING L.
           ADD L TO Balance
           EXIT METHOD.
       END METHOD "deposit".
       METHOD-ID. "balance".
       LINKAGE SECTION.
       01 L PIC S9(7)V99.
       PROCEDURE DIVISION RETURNING L.
           MOVE Balance TO L
           EXIT METHOD.
       END METHOD "balance".
       END OBJECT.
       END CLASS Account.
       CLASS-ID. Savings INHERITS FROM Account.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Savings IS CLASS "savings".
       END CLASS Savings.
       CLASS-ID. Gold INHERITS FROM Savings.
       OBJECT SECTION.
       CLASS-CONTROL.
           Savings IS CLASS "savings"
           Gold IS CLASS "gold".
       END CLASS Gold.
       CLASS-ID. Extra EXTEND Savings.
       OBJECT SECTION.
       CLASS-CONTROL.
           Savings IS CLASS "savings"
           Extra IS CLASS "extra".
       CLASS-OBJECT.
       METHOD-ID. "label".
       LINKAGE SECTION.
       01 L PIC 99 COMP-5.
       PROCEDURE DIVISION RETURNING L.
           INVOKE SELF "isClass" RETURNING L
           EXIT METHOD.
       END METHOD "label".
       END CLASS-OBJECT.
       OBJECT.
       METHOD-ID. "double".
       LINKAGE SECTION.
       01 L PIC S9(7)V99.
       PROCEDURE DIVISION USING L.
           INVOKE SELF "deposit" USING L
           INVOKE SELF "deposit" USING L
           EXIT METHOD.
       END METHOD "double".
       METHOD-ID. "more".
       LINKAGE SECTION.
       01 L PIC S9(7)V99.
       PROCEDURE DIVISION USING L.
           INVOKE SUPER "deposit" USING L
           EXIT METHOD.
       END METHOD "more".
       END OBJECT.
       END CLASS Extra.
