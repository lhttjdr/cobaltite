       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILE-PLACES.
      * Files whose name and FILE STATUS are not at a fixed place: in
      * the LOCAL-STORAGE SECTION, and in a record which is where a
      * pointer says, which has no address at last.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT F ASSIGN TO FNAME
               ORGANIZATION LINE SEQUENTIAL
               FILE STATUS IS FS.
           SELECT G ASSIGN TO 'missing.dat'
               FILE STATUS IS LS.
       DATA DIVISION.
       FILE SECTION.
       FD F.
       01 R PIC X(10).
       FD G.
       01 GR PIC X(5).
       WORKING-STORAGE SECTION.
       01 W PIC XX VALUE SPACES.
       LOCAL-STORAGE SECTION.
       01 FNAME PIC X(20) VALUE 'local.dat'.
       01 FS PIC XX.
       LINKAGE SECTION.
       01 LS PIC XX.
       PROCEDURE DIVISION.
           OPEN OUTPUT F.
           DISPLAY 'OPEN ' FS.
           MOVE 'ONE' TO R.
           WRITE R.
           CLOSE F.
           OPEN INPUT F.
           READ F.
           DISPLAY 'READ ' R ' ' FS.
           READ F AT END DISPLAY 'END ' FS END-READ.
           CLOSE F.
           SET ADDRESS OF LS TO ADDRESS OF W.
           OPEN INPUT G.
           DISPLAY 'MISSING ' W.
           SET ADDRESS OF LS TO NULL.
           OPEN INPUT G.
           DISPLAY 'NOT HERE'.
           STOP RUN.
