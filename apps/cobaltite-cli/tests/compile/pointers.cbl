       IDENTIFICATION DIVISION.
       PROGRAM-ID. POINTERS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 P USAGE POINTER.
       01 Q USAGE POINTER VALUE NULL.
       01 R. 05 A PIC X(3) VALUE 'ABC'. 05 B PIC X(3) VALUE 'DEF'.
       01 N PIC 9(9) VALUE 5.
       01 G. 05 T USAGE POINTER OCCURS 3. 05 X PIC X.
       01 H. 05 U USAGE POINTER OCCURS 3. 05 Y PIC X.
       01 I PIC 9 VALUE 2.
       01 BB BASED. 05 B1 PIC X(3) VALUE 'ABC'. 05 B2 PIC 9(3).
           05 FILLER PIC X(2). 05 B3 PIC 9(4) COMP VALUE 7.
       LINKAGE SECTION.
       01 L. 05 L1 PIC X(2). 05 L2 PIC X(4).
       01 M PIC X(6).
       01 K PIC X(20).
       PROCEDURE DIVISION.
           IF ADDRESS OF L = NULL DISPLAY 'NO' END-IF.
           SET ADDRESS OF L TO ADDRESS OF R.
           DISPLAY L1 '-' L2.
           MOVE 'XY' TO L1.
           DISPLAY R.
           SET P TO ADDRESS OF L.
           SET ADDRESS OF M TO P.
           DISPLAY M.
           SET Q TO ADDRESS OF R.
           IF P = Q DISPLAY 'SAME' END-IF.
           SET Q TO NULL.
           IF Q = NULL AND P NOT = NULL DISPLAY 'NULL' END-IF.
           IF ADDRESS OF L = ADDRESS OF R DISPLAY 'ALSO' END-IF.
           SET P Q TO ADDRESS OF B.
           IF P = Q AND P NOT = ADDRESS OF A DISPLAY 'B' END-IF.
           SET ADDRESS OF L TO P.
           DISPLAY L1.
           SET P TO ADDRESS OF A.
           MOVE P TO Q.
           SET Q UP BY 3.
           MOVE 2 TO N.
           SET Q UP BY N.
           SET Q DOWN BY 2.
           IF Q = ADDRESS OF B DISPLAY 'B AGAIN' END-IF.
           IF P < Q AND Q >= P DISPLAY 'LESS' END-IF.
           SET ADDRESS OF L TO NULL.
           SET P TO ADDRESS OF L2.
           DISPLAY P.
           SET T(1) T(3) TO NULL.
           SET T(I) TO ADDRESS OF A.
           MOVE 'Z' TO X.
           MOVE G TO H.
           SET ADDRESS OF L TO U(2).
           DISPLAY L Y.
           IF U(3) = NULL AND U(2) = T(2) DISPLAY 'OK' END-IF.
           ALLOCATE BB INITIALIZED RETURNING P.
           DISPLAY B1 '/' B2 '/' B3.
           IF P = ADDRESS OF BB DISPLAY 'P' END-IF.
           MOVE 'XYZ' TO B1.
           ALLOCATE BB INITIALIZED.
           SET ADDRESS OF M TO P.
           DISPLAY M(1:3) B1.
           FREE P.
           IF P = NULL AND ADDRESS OF M NOT = NULL DISPLAY 'FREE' END-IF.
           MOVE 5 TO N.
           ALLOCATE N CHARACTERS INITIALIZED RETURNING P.
           SET ADDRESS OF M TO P.
           IF M(1:5) = LOW-VALUES DISPLAY 'LOW' END-IF.
           ALLOCATE 5 CHARACTERS INITIALIZED TO ALL 'XY' RETURNING Q.
           SET ADDRESS OF M TO Q.
           DISPLAY M(1:5) '.'.
           MOVE 0 TO N.
           ALLOCATE N CHARACTERS RETURNING P.
           IF P = NULL DISPLAY 'NONE' END-IF.
           PERFORM 3000 TIMES
               ALLOCATE 1000000 CHARACTERS RETURNING P
               IF P = NULL DISPLAY 'NONE' END-IF
               FREE P
           END-PERFORM.
           CALL 'GETS' USING P.
           SET ADDRESS OF M TO P.
           DISPLAY M(1:4).
           MOVE 'ZZ' TO M(1:2).
           CALL 'GETS' USING P.
           DISPLAY M(1:4).
           CALL 'SHOWS' USING R.
           CALL 'SHOWS' USING OMITTED.
           CALL 'SHOWS' USING BY CONTENT R.
           SET ADDRESS OF K TO ADDRESS OF R.
           DISPLAY K.
           STOP RUN.
       END PROGRAM POINTERS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. GETS.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 W PIC X(4) VALUE 'WXYZ'.
       LINKAGE SECTION.
       01 Q USAGE POINTER.
       PROCEDURE DIVISION USING Q.
           SET Q TO ADDRESS OF W.
           GOBACK.
       END PROGRAM GETS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOWS.
       DATA DIVISION.
       LINKAGE SECTION.
       01 S PIC X(6).
       PROCEDURE DIVISION USING S.
           IF ADDRESS OF S = NULL
               DISPLAY 'OMITTED'
           ELSE
               DISPLAY S
           END-IF.
           GOBACK.
       END PROGRAM SHOWS.
