       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSP.
      * EXEC CICS which does not go to other programs or labels: the
      * EIB, files, queues, time, storage, containers and the terminal,
      * with RESP and NOHANDLE; a program for CICS which is called with
      * the EIB and DFHCOMMAREA; and RETURN, which ends the task.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 R PIC S9(8) COMP.
       01 R2 PIC S9(8) COMP.
       01 L PIC S9(4) COMP.
       01 N PIC S9(4) COMP.
       01 K PIC X(2).
       01 REC PIC X(5).
       01 A PIC X(4) VALUE 'abcd'.
       01 PTR POINTER.
       01 P2 POINTER.
       01 I PIC X VALUE '*'.
       01 ABS PIC S9(15) COMP-3.
       01 D10 PIC X(10).
       01 D8 PIC X(8).
       01 M1I.
          02 FILLER PIC X(12).
          02 NAMEL PIC S9(4) COMP.
          02 NAMEF PIC X.
          02 FILLER REDEFINES NAMEF.
             03 NAMEA PIC X.
          02 NAMEI PIC X(5).
          02 TOWNL PIC S9(4) COMP.
          02 TOWNF PIC X.
          02 FILLER REDEFINES TOWNF.
             03 TOWNA PIC X.
          02 TOWNI PIC X(5).
       01 M1O REDEFINES M1I.
          02 FILLER PIC X(12).
          02 FILLER PIC X(3).
          02 NAMEO PIC X(5).
          02 FILLER PIC X(3).
          02 TOWNO PIC X(5).
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CA PIC X(4).
       01 W PIC X(20).
       01 V PIC X(4).
       01 E.
          05 FILLER PIC X(8).
          05 TR PIC X(4).
       PROCEDURE DIVISION.
           DISPLAY EIBTRNID EIBTRMID '|' EIBTASKN EIBDATE EIBTIME
           DISPLAY EIBCALEN CA
      * Files.
           MOVE '99' TO K
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) NOHANDLE
           END-EXEC
           DISPLAY EIBRESP EIBRESP2 EIBDS
           MOVE '02' TO K
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) RESP(R)
           END-EXEC
           DISPLAY R REC
           MOVE '03new' TO REC
           MOVE '03' TO K
           EXEC CICS WRITE FILE('CUST') FROM(REC) RIDFLD(K) END-EXEC
           EXEC CICS WRITE FILE('CUST') FROM(REC) RIDFLD(K) RESP(R)
           END-EXEC
           DISPLAY R
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) UPDATE
           END-EXEC
           MOVE '03old' TO REC
           EXEC CICS REWRITE DATASET('CUST') FROM(REC) END-EXEC
           EXEC CICS DELETE FILE('CUST') RIDFLD('0') KEYLENGTH(1)
               GENERIC NUMREC(N) END-EXEC
           DISPLAY N
           MOVE LOW-VALUES TO K
           EXEC CICS STARTBR FILE('CUST') RIDFLD(K) END-EXEC
           PERFORM 2 TIMES
               EXEC CICS READNEXT FILE('CUST') INTO(REC) RIDFLD(K)
                   RESP(R) END-EXEC
               DISPLAY R K REC
           END-PERFORM
           EXEC CICS ENDBR FILE('CUST') END-EXEC
      * Queues, and a unit of work.
           MOVE SPACES TO REC
           MOVE 5 TO L
           EXEC CICS READQ TS QUEUE('OLD') INTO(REC) LENGTH(L)
               NUMITEMS(N) RESP(R) END-EXEC
           DISPLAY R REC L N
           EXEC CICS WRITEQ TS QUEUE('NEW') FROM(REC) LENGTH(1)
               ITEM(N) END-EXEC
           DISPLAY N
           EXEC CICS DELETEQ TS QUEUE('NEW') END-EXEC
           EXEC CICS DELETEQ TS QUEUE('NEW') RESP(R) END-EXEC
           DISPLAY R
           EXEC CICS READQ TD QUEUE('LOGX') INTO(REC) RESP(R) END-EXEC
           DISPLAY R REC(1:2)
           EXEC CICS WRITEQ TD QUEUE('LOGX') FROM('12345') END-EXEC
           EXEC CICS DELETE FILE('CUST') RIDFLD('11') END-EXEC
           EXEC CICS SYNCPOINT ROLLBACK END-EXEC
           MOVE '11' TO K
           EXEC CICS READ FILE('CUST') INTO(REC) RIDFLD(K) RESP(R)
           END-EXEC
           DISPLAY R REC
      * Time.
           EXEC CICS ASKTIME ABSTIME(ABS) END-EXEC
           EXEC CICS FORMATTIME ABSTIME(ABS) YYYYMMDD(D10) DATESEP
               TIME(D8) TIMESEP END-EXEC
           DISPLAY D10 D8
           EXEC CICS DELAY INTERVAL(10) END-EXEC
           EXEC CICS ASKTIME END-EXEC
           DISPLAY EIBTIME
      * Storage.
           EXEC CICS GETMAIN SET(ADDRESS OF W) FLENGTH(LENGTH OF W)
               INITIMG(I) END-EXEC
           DISPLAY W
           EXEC CICS GETMAIN SET(PTR) LENGTH(0) RESP(R) RESP2(R2)
           END-EXEC
           DISPLAY R R2
           EXEC CICS ADDRESS EIB(P2) COMMAREA(PTR) END-EXEC
           SET ADDRESS OF E TO P2
           SET ADDRESS OF V TO PTR
           DISPLAY TR V
           EXEC CICS FREEMAIN DATA(A) RESP(R) RESP2(R2) END-EXEC
           DISPLAY R R2
           EXEC CICS FREEMAIN DATA(W) END-EXEC
      * Containers.
           EXEC CICS PUT CONTAINER('ONE') CHANNEL('X') FROM(A)
           END-EXEC
           MOVE 2 TO R
           EXEC CICS GET CONTAINER('ONE') CHANNEL('X') INTO(K)
               FLENGTH(R) RESP(R2) END-EXEC
           DISPLAY K R R2
           EXEC CICS GET CONTAINER('ONE') CHANNEL('X')
               SET(ADDRESS OF V) FLENGTH(R) END-EXEC
           DISPLAY V R
           EXEC CICS MOVE CONTAINER('ONE') AS('UNO') CHANNEL('X')
               TOCHANNEL('Z') END-EXEC
           EXEC CICS GET CONTAINER('ONE') CHANNEL('X') NODATA
               FLENGTH(R) RESP(R2) END-EXEC
           DISPLAY R2
           EXEC CICS PUT CONTAINER('C1') CHANNEL('Z') FROM('x')
           END-EXEC
           EXEC CICS PUT CONTAINER('C1') CHANNEL('Z') FROM('z') APPEND
           END-EXEC
      * The terminal, and what the task was started with.
           EXEC CICS SEND TEXT FROM('it''s') ERASE FREEKB END-EXEC
           MOVE LOW-VALUES TO M1O
           MOVE 'who' TO NAMEO
           MOVE 'A' TO TOWNA
           MOVE -1 TO NAMEL
           EXEC CICS SEND MAP('M1') MAPSET('S') CURSOR ERASE END-EXEC
           EXEC CICS RECEIVE MAP('M1') MAPSET('S') END-EXEC
           DISPLAY NAMEI NAMEL TOWNL
           MOVE 5 TO L
           EXEC CICS RECEIVE INTO(REC) LENGTH(L) END-EXEC
           DISPLAY REC L
           EXEC CICS RETRIEVE INTO(REC) RESP(R) END-EXEC
           DISPLAY R REC
           EXEC CICS ENQ RESOURCE(A) END-EXEC
           EXEC CICS DEQ RESOURCE(A) END-EXEC
           EXEC CICS ENQ RESOURCE(A) LENGTH(256) RESP(R) END-EXEC
           DISPLAY R
      * Another program for CICS, which gets the EIB first.
           CALL 'CICSQ' USING DFHEIBLK DFHCOMMAREA
           CALL 'CICSN'
           CALL 'CICSQ' USING DFHEIBLK DFHCOMMAREA
           CALL 'CICSN'
           EXEC CICS RETURN TRANSID('CU02') COMMAREA(DFHCOMMAREA)
               LENGTH(EIBCALEN) END-EXEC
           DISPLAY 'not after RETURN'
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSN.
       PROCEDURE DIVISION.
           DISPLAY 'nested ' EIBCALEN
           EXEC CICS ASKTIME END-EXEC
           GOBACK.
       END PROGRAM CICSN.
       END PROGRAM CICSP.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. CICSQ.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 COUNTER PIC 9 VALUE 0.
       LINKAGE SECTION.
       01 DFHCOMMAREA.
          05 CB PIC X(4).
       PROCEDURE DIVISION.
           ADD 1 TO COUNTER
           DISPLAY COUNTER CB EIBCALEN
           EXEC CICS ENQ RESOURCE(CB) END-EXEC
           GOBACK.
       END PROGRAM CICSQ.
