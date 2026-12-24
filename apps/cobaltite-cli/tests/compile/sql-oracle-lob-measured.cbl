       IDENTIFICATION DIVISION.
       PROGRAM-ID. LOBPTS.
      * Pro*COBOL: the LOB statements no guide settles (G 10.2, 13-14,
      * 13-16), USQ006 to USQ008. With --unspecified USQ=measured both
      * do what Oracle Database Free 23.26.4 does and tell a warning
      * for each point when the run ends; LOAD and READ of an unopened
      * BFILE which ask for no data use no measured value, so they give
      * no warning (READ beyond the end is NOT FOUND, as when open).
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 SQLCA.
          05 SQLCODE PIC S9(9) COMP-5.
          05 SQLERRM.
             49 SQLERRML PIC S9(4) COMP-5.
             49 SQLERRMC PIC X(70).
          05 SQLERRD OCCURS 6 TIMES PIC S9(9) COMP-5.
       01 DIR PIC X(20) VALUE "CBL_LOB_DIR".
       01 FNAME PIC X(20) VALUE "image.gif".
       01 BF SQL-BFILE.
       01 CL SQL-CLOB.
       01 BL SQL-BLOB.
       01 AMT PIC S9(9) COMP.
       01 OFF PIC S9(9) COMP.
       01 OFF2 PIC S9(9) COMP.
       01 BUF PIC X(10).
       PROCEDURE DIVISION.
           EXEC SQL ALLOCATE :BF END-EXEC.
           EXEC SQL ALLOCATE :CL END-EXEC.
           EXEC SQL ALLOCATE :BL END-EXEC.
           EXEC SQL LOB FILE SET :BF DIRECTORY = :DIR, FILENAME = :FNAME
           END-EXEC.
           EXEC SQL SELECT C, B INTO :CL, :BL FROM CBL_LP WHERE K = 1
             FOR UPDATE END-EXEC.
           MOVE 3 TO AMT. MOVE 20 TO OFF. MOVE 1 TO OFF2.
           EXEC SQL LOB LOAD :AMT FROM FILE :BF AT :OFF
             INTO :BL AT :OFF2 END-EXEC.
           DISPLAY "LOAD AFTER END " SQLCODE.
           MOVE "XXXXX" TO BUF.
           EXEC SQL LOB READ :AMT FROM :BF AT :OFF INTO :BUF END-EXEC.
           DISPLAY "READ AFTER END " SQLCODE " " BUF AMT.
           MOVE 3 TO AMT.
           EXEC SQL LOB READ :AMT FROM :BF INTO :BUF END-EXEC.
           DISPLAY "READ " SQLCODE " " SQLERRMC(1:SQLERRML).
           EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.
           EXEC SQL LOB OPEN :BF READ ONLY END-EXEC.
           DISPLAY "OPEN BFILE TWICE " SQLCODE.
           MOVE SPACES TO BUF. MOVE 3 TO AMT.
           EXEC SQL LOB READ :AMT FROM :BF INTO :BUF END-EXEC.
           DISPLAY "READ " SQLCODE " " BUF.
           EXEC SQL LOB CLOSE :BF END-EXEC.
           EXEC SQL LOB OPEN :CL READ WRITE END-EXEC.
           EXEC SQL LOB OPEN :CL READ ONLY END-EXEC.
           DISPLAY "OPEN CLOB TWICE " SQLCODE " " SQLERRMC(1:SQLERRML).
           EXEC SQL LOB CLOSE :CL END-EXEC.
           DISPLAY "CLOSE " SQLCODE.
           STOP RUN.
