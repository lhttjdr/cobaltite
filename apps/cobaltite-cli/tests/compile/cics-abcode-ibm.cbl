       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSC.
      * ABEND ends the task, with its code.
       PROCEDURE DIVISION.
           EXEC CICS SEND TEXT FROM('before') END-EXEC
           EXEC CICS ABEND ABCODE('OOPS') END-EXEC
           DISPLAY 'not after the abend'
           GOBACK.
