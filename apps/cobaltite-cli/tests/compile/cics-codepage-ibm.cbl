       IDENTIFICATION DIVISION.
       PROGRAM-ID. CPG.
      * Containers: code pages of IANA names or CCSIDs in characters,
      * CONVERTST(NOCONVERT), the conditions of code pages, and UTF-16
      * 1200 to 1202 (Internet Guide 5.3 SC34-7416-00 Table 27).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 REC PIC X(5).
       01 R PIC S9(8) COMP.
       01 R2 PIC S9(8) COMP.
       01 N PIC S9(8) COMP.
       PROCEDURE DIVISION.
           EXEC CICS PUT CONTAINER('C') CHANNEL('X') FROM('abc')
               FROMCODEPAGE('IBM037') END-EXEC
           MOVE SPACES TO REC
           EXEC CICS GET CONTAINER('C') CHANNEL('X') INTO(REC)
               CCSID(R) INTOCODEPAGE('00037') END-EXEC
           DISPLAY 'ibm037 ' REC ' ' R
           EXEC CICS PUT CONTAINER('U') CHANNEL('X') FROM('xyz')
               FROMCODEPAGE('utf-8') END-EXEC
           MOVE SPACES TO REC
           EXEC CICS GET CONTAINER('U') CHANNEL('X') INTO(REC)
               CCSID(R) CONVERTST(DFHVALUE(NOCONVERT)) END-EXEC
           DISPLAY 'noconvert ' REC ' ' R
           EXEC CICS PUT CONTAINER('B') CHANNEL('X') FROM('bit')
               DATATYPE(DFHVALUE(BIT)) END-EXEC
           MOVE SPACES TO REC
           EXEC CICS GET CONTAINER('B') CHANNEL('X') INTO(REC)
               INTOCODEPAGE('ibm037') RESP(R) RESP2(R2) END-EXEC
           DISPLAY 'bit ' REC ' ' R ' ' R2
           EXEC CICS PUT CONTAINER('K') CHANNEL('X') FROM('k')
               FROMCODEPAGE('koi8-r') RESP(R) RESP2(R2) END-EXEC
           DISPLAY 'koi8-r ' R ' ' R2
           MOVE 1 TO N
           EXEC CICS GET CONTAINER('C') CHANNEL('X') INTO(REC)
               CONVERTST(N) RESP(R) RESP2(R2) END-EXEC
           DISPLAY 'convertst ' R ' ' R2
           EXEC CICS PUT CONTAINER('W') CHANNEL('X') FROM('abcd')
               FROMCCSID(1200) END-EXEC
           MOVE SPACES TO REC
           EXEC CICS GET CONTAINER('W') CHANNEL('X') INTO(REC)
               INTOCCSID(1202) END-EXEC
           DISPLAY 'utf-16le ' REC
           EXEC CICS RETURN END-EXEC.
