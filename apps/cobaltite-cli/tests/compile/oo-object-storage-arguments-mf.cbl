       IDENTIFICATION DIVISION.
       PROGRAM-ID. OSARGS.
      * Native OO COBOL of Micro Focus: items of the OBJECT-STORAGE of
      * SELF passed to a method of another object of the same class.
      * "The values of the parameters referenced in the USING phrase
      * of the INVOKE statement are made available to the invoked
      * method at the time the INVOKE statement is executed", BY
      * REFERENCE when no phrase is given (HRLHLHPDF90D): the method
      * gets the items of SELF, not those of its own object.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 K PIC 9(4).
       PROCEDURE DIVISION.
           INVOKE Counter "new" RETURNING A
           INVOKE Counter "new" RETURNING B
           MOVE 10 TO K
           INVOKE A "setKey" USING K
           MOVE 500 TO K
           INVOKE B "setKey" USING K
           INVOKE A "passTo" USING B
           INVOKE A "show"
           INVOKE B "show"
           STOP RUN.
       END PROGRAM OSARGS.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Key PIC 9(4) VALUE 0.
       01 Got PIC 9(4) VALUE 0.
       METHOD-ID. "setKey".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION USING L.
           MOVE L TO Key
           EXIT METHOD.
       END METHOD "setKey".
      * BY REFERENCE: the item of the object which invokes changes.
       METHOD-ID. "bump".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION USING L.
           ADD 1 TO L
           EXIT METHOD.
       END METHOD "bump".
       METHOD-ID. "addTo".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION USING L.
           ADD L TO Key
           EXIT METHOD.
       END METHOD "addTo".
       METHOD-ID. "getKey".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Key TO L
           EXIT METHOD.
       END METHOD "getKey".
       METHOD-ID. "passTo".
       LINKAGE SECTION.
       01 R OBJECT REFERENCE.
       PROCEDURE DIVISION USING R.
      * R gets 10, the Key of SELF.
           INVOKE R "setKey" USING Key
      * The Key of SELF becomes 11; that of R stays 10.
           INVOKE R "bump" USING Key
      * R adds 11, a copy of the Key of SELF: 21.
           INVOKE R "addTo" USING BY CONTENT Key
      * Got of SELF gets the Key of R.
           INVOKE R "getKey" RETURNING Got
           DISPLAY Key " " Got
           EXIT METHOD.
       END METHOD "passTo".
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY Key " " Got
           EXIT METHOD.
       END METHOD "show".
       END OBJECT.
       END CLASS Counter.
