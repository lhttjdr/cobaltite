      * Methods named in Shift_JIS, the encoding in which the source
      * is read (METHOD-ID, HRLHLHOOXT07): INVOKE by a literal and by
      * an item, and a name with bytes which are no character of
      * Shift_JIS, which ends the run. Run and compiled the same.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "å˚ç¿".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 N PIC 9(4) VALUE 10.
       01 MNAME PIC X(10).
       PROCEDURE DIVISION.
           INVOKE Account "new" RETURNING A
           INVOKE A "ì¸ã‡" USING N
           MOVE "écçÇ" TO MNAME
           INVOKE A MNAME RETURNING N
           DISPLAY N
           MOVE X"82FF" TO MNAME
           INVOKE A MNAME RETURNING N
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM BANK.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "å˚ç¿"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Balance PIC 9(4) VALUE 0.
       METHOD-ID. "ì¸ã‡".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION USING L.
           ADD L TO Balance
           ADD L TO Balance
           EXIT METHOD.
       END METHOD "ì¸ã‡".
       METHOD-ID. "écçÇ".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Balance TO L
           EXIT METHOD.
       END METHOD "écçÇ".
       END OBJECT.
       END CLASS Account.
