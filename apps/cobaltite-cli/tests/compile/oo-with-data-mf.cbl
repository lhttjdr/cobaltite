       IDENTIFICATION DIVISION.
       PROGRAM-ID. BANK.
      * Native OO COBOL of Micro Focus: WITH DATA, by which a class,
      * and a class extension, use the data of the class they inherit
      * from or extend, which is in the storage of the object.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Savings IS CLASS "savings"
           Extra IS CLASS "extra".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 H PIC 9.
       01 X PIC X(5) VALUE "hello".
       PROCEDURE DIVISION.
           CALL "extra"
           INVOKE Savings "new" RETURNING A
           INVOKE A "show"
           INVOKE A "setItem" USING X
           INVOKE A "show"
           INVOKE A "touch"
           INVOKE A "item" RETURNING X
           DISPLAY X
           INVOKE A "peek"
           INVOKE Savings "made" RETURNING H
           DISPLAY H
           STOP RUN.
       END PROGRAM BANK.
