       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHP.
      * Function shipping: SYSID of a remote system of the description
      * runs the commands for files and queues against its own, START
      * there is only written, and a link out of service is SYSIDERR.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 K PIC XX.
       01 REC PIC X(5).
       01 L PIC S9(4) COMP VALUE 5.
       01 R PIC S9(8) COMP.
       01 R2 PIC S9(8) COMP.
       01 C PIC X(6).
       PROCEDURE DIVISION.
           MOVE '01' TO K
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) LENGTH(L)
               KEYLENGTH(2) SYSID('CICB') END-EXEC
           DISPLAY 'remote ' REC
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) END-EXEC
           DISPLAY 'local ' REC
           MOVE '07new' TO REC
           MOVE '07' TO K
           EXEC CICS WRITE FILE('CUST') FROM(REC) RIDFLD(K) LENGTH(5)
               KEYLENGTH(2) SYSID('CICB') END-EXEC
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) RESP(R)
           END-EXEC
           DISPLAY 'local 07 ' R
           MOVE '05' TO K
           EXEC CICS DELETE FILE('CUST') RIDFLD(K) KEYLENGTH(2)
               SYSID('CICB') END-EXEC
           EXEC CICS SYNCPOINT ROLLBACK END-EXEC
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) LENGTH(L)
               KEYLENGTH(2) SYSID('CICB') RESP(R) END-EXEC
           DISPLAY 'after rollback ' R ' ' REC
           MOVE SPACES TO REC
           EXEC CICS READQ TS QUEUE('Q') INTO(REC) SYSID('CICB')
           END-EXEC
           DISPLAY 'ts ' REC
           EXEC CICS READQ TD QUEUE('TDQ') INTO(REC) SYSID('CICB')
           END-EXEC
           DISPLAY 'td ' REC
           EXEC CICS START TRANSID('T2') SYSID('CICB') FROM(REC)
           END-EXEC
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) LENGTH(L)
               KEYLENGTH(2) SYSID('CICC') RESP(R) RESP2(R2) END-EXEC
           MOVE EIBRCODE TO C
           IF C = X'D00800000000'
               DISPLAY 'out of service ' R ' ' R2
           END-IF
           EXEC CICS RETURN END-EXEC.
