      * Drives delegate.cbl of the class library of Personal COBOL 1.1,
      * whose class methods keep an IdentityDictionary: ofValues (cldict0u),
      * atPut (cldict07), atOrNil (cldict06), removeKey (cldict0z).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DRIVER.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           DelegateManager IS CLASS "delegate".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE DelegateManager "new" RETURNING A
           INVOKE DelegateManager "new" RETURNING B
           INVOKE DelegateManager "addDelegateFor" USING A B
           INVOKE DelegateManager "getDelegateFor" USING A RETURNING C
           IF C = B DISPLAY "delegate" END-IF
           INVOKE DelegateManager "getDelegateFor" USING B RETURNING C
           IF C = NULL DISPLAY "none" END-IF
           INVOKE DelegateManager "remove" USING A
           INVOKE DelegateManager "getDelegateFor" USING A RETURNING C
           IF C = NULL DISPLAY "removed" END-IF
           STOP RUN.
