      * Program prototypes (HRLHLHPDFX02) and CALL ... AS
      * (HRLHLHPDF804): the header tells how each argument is
      * passed; BY CONTENT one which is described otherwise gets
      * into what is described as the parameter as by COMPUTE or
      * MOVE (HRLHLHPDF620S005); NESTED takes the header of a
      * contained or common program. With a prototype of the call
      * convention 1024 the item of RETURNING in a header can be
      * other than a number (sjz1742952238557).
       PROGRAM-ID. PY AS 'PX' IS PROTOTYPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 9(4) COMP-5.
       01 T PIC XX.
       PROCEDURE DIVISION USING BY VALUE N BY REFERENCE T.
       END PROGRAM PY.

       PROGRAM-ID. PCONV IS PROTOTYPE.
       DATA DIVISION.
       LINKAGE SECTION.
       01 P PIC S9(3)V9 COMP-3.
       01 X PIC X(4).
       01 E PIC ZZ9.
       PROCEDURE DIVISION USING P X E.
       END PROGRAM PCONV.

       PROGRAM-ID. PFIRST IS PROTOTYPE.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(6).
       PROCEDURE DIVISION RMC RETURNING L.
       END PROGRAM PFIRST.

       PROGRAM-ID. PSECOND IS EXTERNAL.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L.
         05 L1 PIC X(3).
         05 L2 PIC 9(5).
       PROCEDURE DIVISION RMC RETURNING L.
       END PROGRAM PSECOND.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAINAS.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       REPOSITORY.
           PROGRAM PY
           PROGRAM PCONV
           PROGRAM PFIRST.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9(4) COMP-5 VALUE 17.
       01 B PIC XX VALUE 'ab'.
       01 NAM PIC X(8) VALUE 'PX'.
       01 K PIC 99 VALUE 5.
       01 W PIC X(20) VALUE 'Hello'.
       01 F PIC X(6) VALUE 'abcdef'.
       01 G.
         05 G1 PIC X(3) VALUE 'old'.
         05 G2 PIC 9(5) VALUE 1.
       PROCEDURE DIVISION.
           CALL PY USING A B
           DISPLAY 'after ' B
           CALL NAM AS PY USING 9 BY CONTENT B
           DISPLAY 'kept ' B
           CALL PCONV USING BY CONTENT K 'ab' 7
           CALL PCONV USING BY CONTENT -12.34 W A
           DISPLAY 'still ' K ' ' W
           CALL PFIRST RETURNING F
           DISPLAY 'first ' F '|'
           CALL 'PSECOND' RETURNING G
           DISPLAY 'second ' G1 ' ' G2
           CALL 'INNER' AS NESTED USING 8 B
           DISPLAY 'common ' B
           CALL PY USING A B W
           STOP RUN.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       DATA DIVISION.
       LINKAGE SECTION.
       01 N PIC 999.
       01 T PIC XX.
       PROCEDURE DIVISION USING N T.
           DISPLAY 'inner ' N ' ' T
           CALL 'COMM' AS NESTED USING T
           GOBACK.
       END PROGRAM INNER.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. COMM IS COMMON.
       DATA DIVISION.
       LINKAGE SECTION.
       01 T PIC XX.
       PROCEDURE DIVISION USING T.
           MOVE 'cc' TO T
           GOBACK.
       END PROGRAM COMM.
       END PROGRAM MAINAS.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. PX.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC 9(5).
       LINKAGE SECTION.
       01 N PIC 9(4) COMP-5.
       01 T PIC XX.
       PROCEDURE DIVISION USING BY VALUE N BY REFERENCE T.
           MOVE N TO S
           DISPLAY S ' ' T
           MOVE 'zz' TO T
           GOBACK.
       END PROGRAM PX.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. PCONV.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S PIC -999.9.
       LINKAGE SECTION.
       01 P PIC S9(3)V9 COMP-3.
       01 X PIC X(4).
       01 E PIC ZZ9.
       PROCEDURE DIVISION USING P X E.
           MOVE P TO S
           DISPLAY S '|' X '|' E '|'
           MOVE 0 TO P
           MOVE SPACES TO X
           GOBACK.
       END PROGRAM PCONV.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. PFIRST.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L PIC X(6).
       PROCEDURE DIVISION RMC RETURNING L.
           DISPLAY 'has ' L
           MOVE 'new' TO L
           GOBACK.
       END PROGRAM PFIRST.

       IDENTIFICATION DIVISION.
       PROGRAM-ID. PSECOND.
       ENVIRONMENT DIVISION.
       CONFIGURATION SECTION.
       SPECIAL-NAMES.
           CALL-CONVENTION 1024 IS RMC.
       DATA DIVISION.
       LINKAGE SECTION.
       01 L.
         05 L1 PIC X(3).
         05 L2 PIC 9(5).
       PROCEDURE DIVISION RMC RETURNING L.
           DISPLAY 'has ' L1 ' ' L2
           MOVE 'xyz' TO L1
           ADD 41 TO L2
           GOBACK.
       END PROGRAM PSECOND.
