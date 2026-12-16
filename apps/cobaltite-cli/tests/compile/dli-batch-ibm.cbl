       IDENTIFICATION DIVISION.
       PROGRAM-ID. DLIA.
      * EXEC DLI in a batch program, which gets its PCBs as
      * parameters: names, numbers and keys in items, SEGLENGTH,
      * KEYFEEDBACK, and what goes out at a checkpoint and at the end.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AREA1 PIC X(20).
       01 AREA2 PIC X(20).
       01 NEWC PIC X(10) VALUE '004DAVE   '.
       01 WANTED PIC X(3) VALUE '002'.
       01 SEGNAME PIC X(8) VALUE 'ORDER'.
       01 N PIC 9 VALUE 2.
       01 LEN PIC S9(4) COMP VALUE 8.
       01 KEYS PIC X(7).
       01 TEXT1 PIC X(9) VALUE 'all done.'.
       LINKAGE SECTION.
       01 IOPCB PIC X(64).
       01 PCB.
          05 DBD PIC X(8).
          05 LEV PIC XX.
          05 ST PIC XX.
          05 PROC PIC X(4).
          05 FILLER PIC X(4).
          05 SEG PIC X(8).
          05 KFBL PIC 9(9) COMP.
          05 NSENS PIC 9(9) COMP.
          05 KFB PIC X(7).
       PROCEDURE DIVISION USING IOPCB PCB.
           DISPLAY DBD '|' LEV '|' ST '|' PROC '|' SEG '|' NSENS
           EXEC DLI GU USING PCB(N) SEGMENT(CUST)
               WHERE(CUSTNO = WANTED) INTO(AREA1)
           END-EXEC
           DISPLAY DIBSTAT '|' DIBSEGM '|' DIBSEGLV '|' DIBKFBL '|'
               AREA1(1:10)
           DISPLAY DBD '|' LEV '|' ST '|' SEG '|' KFBL '|' KFB(1:3)
           EXEC DLI GN SEGMENT(CUST) INTO(AREA1) END-EXEC
           DISPLAY DIBSTAT '|' AREA1(1:10)
           EXEC DLI GN SEGMENT(CUST) INTO(AREA1) END-EXEC
           DISPLAY DIBSTAT
           EXEC DLI GU SEGMENT(CUST) WHERE(CUSTNO = '009') INTO(AREA1)
           END-EXEC
           DISPLAY DIBSTAT
           EXEC DLI ISRT SEGMENT(CUST) FROM(NEWC) END-EXEC
           DISPLAY DIBSTAT '|' DIBSEGM
           EXEC DLI GU SEGMENT(CUST) WHERE(CUSTNO = '001') INTO(AREA1)
               SEGMENT((SEGNAME)) WHERE(ORDNO = '0002') INTO(AREA2)
               SEGLENGTH(LEN) KEYFEEDBACK(KEYS) FEEDBACKLEN(7)
           END-EXEC
           DISPLAY DIBSTAT '|' AREA1(1:10) '|' AREA2(1:8) '|' KEYS
           EXEC DLI GU SEGMENT(CUST) KEYS('004') INTO(AREA1) END-EXEC
           MOVE 'X' TO AREA1(5:1)
           EXEC DLI REPL SEGMENT(CUST) FROM(AREA1) END-EXEC
           EXEC DLI GU SEGMENT(CUST) WHERE(CUSTNO >= '004')
               INTO(AREA2)
           END-EXEC
           DISPLAY DIBSTAT '|' AREA2(1:10)
           EXEC DLI DLET SEGMENT(CUST) FROM(AREA2) END-EXEC
           EXEC DLI GU SEGMENT(CUST) WHERE(CUSTNO >= '004')
               INTO(AREA2)
           END-EXEC
           DISPLAY DIBSTAT
           EXEC DLI CHKP ID('CHK1') END-EXEC
           EXEC DLI LOG FROM(TEXT1) LENGTH(LEN) END-EXEC
           EXEC DLI QUERY USING PCB(2) END-EXEC
           DISPLAY DIBDBDNM '|' DIBDBORG
           GOBACK.
