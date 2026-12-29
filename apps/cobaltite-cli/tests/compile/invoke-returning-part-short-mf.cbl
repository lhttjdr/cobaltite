      * A part after RETURNING of INVOKE which is shorter than what the
      * method of the class library gives (clchar0p): only the part can
      * be set (HRLHLHCLANU045F005), so the run ends.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLIENT.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Shop IS CLASS "shop".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 X PIC X(6) VALUE "banana".
       01 L PIC S9(9) COMP-5 VALUE 6.
       01 T PIC X(10) VALUE ALL "-".
       01 G.
          05 E PIC X(6) OCCURS 3.
       01 I PIC 9 VALUE 2.
       01 J PIC 9 VALUE 3.
       01 N PIC 9 VALUE 4.
       PROCEDURE DIVISION.
           INVOKE Shop "new" RETURNING O
           INVOKE CharacterArray "withLengthValue" USING L X
               RETURNING S
           DISPLAY "A"
           INVOKE S "getValue" RETURNING T(J:N)
           DISPLAY "BACK"
           STOP RUN.
       END PROGRAM CLIENT.
       CLASS-ID. Shop INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Shop IS CLASS "shop"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Held PIC X(8) VALUE "held----".
       METHOD-ID. "fill".
       LINKAGE SECTION.
       01 JX PIC 9.
       01 NX PIC 9.
       01 L PIC X(4).
       PROCEDURE DIVISION USING JX NX RETURNING L.
           DISPLAY "fill [" L "]"
           MOVE 1 TO JX
           MOVE 2 TO NX
           MOVE "full" TO L
           EXIT METHOD.
       END METHOD "fill".
       METHOD-ID. "hold".
       LOCAL-STORAGE SECTION.
       01 A PIC 9 VALUE 5.
       01 B PIC 9 VALUE 4.
       PROCEDURE DIVISION.
           INVOKE SELF "fill" USING A B RETURNING Held(A:B)
           DISPLAY "Held [" Held "]" A B
           EXIT METHOD.
       END METHOD "hold".
       METHOD-ID. "pass".
       LOCAL-STORAGE SECTION.
       01 A PIC 9 VALUE 2.
       01 B PIC 9 VALUE 4.
       LINKAGE SECTION.
       01 P PIC X(6).
       PROCEDURE DIVISION USING P.
           INVOKE SELF "fill" USING A B RETURNING P(A:B)
           EXIT METHOD.
       END METHOD "pass".
       END OBJECT.
       END CLASS Shop.
