       IDENTIFICATION DIVISION.
       PROGRAM-ID. DLID.
      * EXEC DLI with groups with OCCURS DEPENDING ON and a part by
      * reference modification, without their lengths: Enterprise
      * COBOL 6.4 Language Reference, pp. 205 and 206; UDL004.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 AREA1 PIC X(20).
       01 USED PIC 9 VALUE 7.
       01 K.
          05 KC PIC X OCCURS 1 TO 7 DEPENDING ON USED.
       01 KF.
          05 KN PIC 9.
          05 KT PIC X OCCURS 1 TO 7 DEPENDING ON KN.
       01 KR.
          05 KG.
             10 GN PIC 9.
             10 GT PIC X OCCURS 1 TO 7 DEPENDING ON GN.
          05 GZ PIC X.
       PROCEDURE DIVISION.
           MOVE '0029999' TO K.
           MOVE 3 TO USED.
           EXEC DLI LOG FROM(K) END-EXEC.
           EXEC DLI LOG FROM(K) LENGTH(5) END-EXEC.
           EXEC DLI LOG FROM(K(2:2)) END-EXEC.
           EXEC DLI GU USING PCB(2) SEGMENT(CUST) KEYS(K)
               INTO(AREA1) END-EXEC.
           DISPLAY DIBSTAT '|' AREA1(1:10).
           MOVE 1 TO KN.
           EXEC DLI GU USING PCB(2) KEYFEEDBACK(KF) SEGMENT(CUST)
               WHERE(CUSTNO = '002') INTO(AREA1) END-EXEC.
           DISPLAY DIBSTAT '|' KN KT(1) KT(2).
           MOVE 7 TO USED.
           MOVE 'zzzzzzz' TO K.
           MOVE 2 TO USED.
           EXEC DLI GU USING PCB(2) KEYFEEDBACK(K) SEGMENT(CUST)
               WHERE(CUSTNO = '002') INTO(AREA1) END-EXEC.
           MOVE 3 TO USED.
           DISPLAY DIBSTAT '|' K '|' DIBKFBL.
           MOVE 1 TO GN.
           MOVE '.' TO GZ.
           EXEC DLI GU USING PCB(2) KEYFEEDBACK(KG) SEGMENT(CUST)
               WHERE(CUSTNO = '002') INTO(AREA1) END-EXEC.
           MOVE 1 TO GN.
           DISPLAY GT(1) GZ.
           MOVE 2 TO USED.
           EXEC DLI GU USING PCB(2) SEGMENT(CUST) KEYS(K)
               INTO(AREA1) END-EXEC.
           DISPLAY 'NOT HERE'.
           GOBACK.
