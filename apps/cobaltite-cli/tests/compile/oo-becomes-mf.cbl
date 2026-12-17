       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: "becomes" of Base, "Change
      * references to this object to point to lnkObject and vice
      * versa" (clbase04): each reference to one refers to the other
      * then, with its data and its class. "becomes" while a method
      * of one of them is executing is not executed, which ends the
      * run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Clerk IS CLASS "clerk".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 K OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE Account "new" RETURNING B
           INVOKE Clerk "new" RETURNING K
           INVOKE A "name" USING "alpha"
           INVOKE B "name" USING "beta "
           SET C TO A
           INVOKE A "becomes" USING B
           INVOKE A "show"
           INVOKE B "show"
           INVOKE C "show"
           INVOKE C "becomes" USING K
           INVOKE A "show"
           INVOKE K "show"
           INVOKE K "swap" USING B
           DISPLAY "not reached"
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Nm PIC X(5).
       METHOD-ID. "name".
       LINKAGE SECTION.
       01 L PIC X(5).
       PROCEDURE DIVISION USING L.
           MOVE L TO Nm
           EXIT METHOD.
       END METHOD "name".
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY Nm
           EXIT METHOD.
       END METHOD "show".
       METHOD-ID. "swap".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           INVOKE SELF "becomes" USING L
           EXIT METHOD.
       END METHOD "swap".
       END OBJECT.
       END CLASS Account.
       CLASS-ID. Clerk INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Clerk IS CLASS "clerk"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY "clerk"
           EXIT METHOD.
       END METHOD "show".
       END OBJECT.
       END CLASS Clerk.
