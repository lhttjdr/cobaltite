       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * The PROCEDURE DIVISION of a class of Micro Focus sets the data
      * of its class object, its own (11.4.2) and what it inherits WITH
      * DATA (18.3.1), and sends messages to SELF, the class object.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Body IS CLASS "body"
           Sized IS CLASS "sized"
           Picked IS CLASS "picked"
           Plain IS CLASS "plain".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 N PIC 9(4).
       PROCEDURE DIVISION.
           DISPLAY "go"
           INVOKE Counter "made" RETURNING N
           DISPLAY "made " N
           INVOKE Counter "made" RETURNING N
           DISPLAY "again " N
           INVOKE Body "size1" RETURNING N
           DISPLAY "body " N
           INVOKE Picked "needs" RETURNING N
           DISPLAY "picked " N
           INVOKE Plain "needs" RETURNING N
           DISPLAY "plain " N
           INVOKE Sized "needs" RETURNING N
           DISPLAY "sized " N
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           Base IS CLASS "base".
       WORKING-STORAGE SECTION.
       01 Shared PIC 9 VALUE 4.
       LOCAL-STORAGE SECTION.
       01 I PIC 9 VALUE 2.
       PROCEDURE DIVISION.
           ADD I TO Made
           MOVE Shared TO T(I)
           IF T(I) = 4 SET IsReady TO TRUE END-IF
           INVOKE SELF "show"
           EXIT PROGRAM.
       CLASS-OBJECT.
       OBJECT-STORAGE SECTION.
       01 Made PIC 9(4) VALUE 1.
       01 G.
           05 T PIC 9 VALUE 0 OCCURS 3.
       01 Phase PIC X VALUE "n".
           88 IsReady VALUE "y".
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY "in it " Made " " G " " Phase
           EXIT METHOD.
       END METHOD "show".
       METHOD-ID. "made".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Made TO L
           EXIT METHOD.
       END METHOD "made".
       END CLASS-OBJECT.
       OBJECT.
       END OBJECT.
       END CLASS Counter.
       CLASS-ID. Body INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Body IS CLASS "body"
           Base IS CLASS "base".
       OBJECT-STORAGE SECTION.
       01 Size1 PIC 9(4) VALUE 0.
       PROCEDURE DIVISION.
           MOVE 7 TO Size1
           EXIT PROGRAM.
       METHOD-ID. "size1".
       LINKAGE SECTION.
       01 L PIC 9(4).
       PROCEDURE DIVISION RETURNING L.
           MOVE Size1 TO L
           EXIT METHOD.
       END METHOD "size1".
       OBJECT.
       END OBJECT.
       END CLASS Body.
