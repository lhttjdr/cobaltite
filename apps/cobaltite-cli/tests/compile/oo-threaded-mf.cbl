       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: ThreadedCallback, which
      * "starts a new thread for each "invoke" message" (clmclb02),
      * is not executed, as threads are not, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           ThreadedCallback IS CLASS "mcallbck".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 M PIC X(5) VALUE "greet".
       PROCEDURE DIVISION.
           DISPLAY "before"
           INVOKE ThreadedCallback "new" USING C M RETURNING C
           DISPLAY "not reached"
           STOP RUN.
