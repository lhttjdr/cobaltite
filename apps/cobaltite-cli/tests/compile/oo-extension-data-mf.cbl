      $SET OOCTRL(-W)
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TOUCHING.
      * Native OO COBOL of Micro Focus: the WORKING-STORAGE of a class
      * extension. "The only other sections that may be specified in
      * the Data Division of a Class Extension are the Working-Storage
      * Section and the Linkage Section" (17.3 of lrooxt of Object COBOL
      * 4.1, HRLHLHOOXT03), and "the extension class cannot declare new
      * class or instance data of its own, although it can declare its
      * own working storage" (opmfdi of Server Express 4.0 SP2): that of
      * the class extension, and with OOCTRL(-W) that of its CLASS-OBJECT
      * and OBJECT paragraphs, each one copy, which all objects share.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Extra IS CLASS "extra".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       PROCEDURE DIVISION.
           CALL "extra"
           INVOKE Account "new" RETURNING A
           INVOKE Account "new" RETURNING B
           INVOKE A "touch"
           INVOKE B "touch"
           INVOKE Account "count"
           STOP RUN.
       END PROGRAM TOUCHING.
       CLASS-ID. Account INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Base IS CLASS "base".
       END CLASS Account.
       CLASS-ID. Extra EXTEND Account.
       OBJECT SECTION.
       CLASS-CONTROL.
           Account IS CLASS "account"
           Extra IS CLASS "extra".
       WORKING-STORAGE SECTION.
       01 Calls PIC 9 VALUE 0.
       CLASS-OBJECT.
       WORKING-STORAGE SECTION.
       01 Asked PIC 9 VALUE 0.
       METHOD-ID. "count".
       PROCEDURE DIVISION.
           ADD 1 TO Calls
           ADD 1 TO Asked
           DISPLAY "calls " Calls " asked " Asked
           EXIT METHOD.
       END METHOD "count".
       END CLASS-OBJECT.
       OBJECT.
       WORKING-STORAGE SECTION.
       01 Seen PIC 9 VALUE 0.
       METHOD-ID. "touch".
       PROCEDURE DIVISION.
           ADD 1 TO Calls
           ADD 1 TO Seen
           DISPLAY "calls " Calls " seen " Seen
           EXIT METHOD.
       END METHOD "touch".
       END OBJECT.
       END CLASS Extra.
