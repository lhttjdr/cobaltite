      * A part of an item after RETURNING of INVOKE: reference
      * modification is allowed where an alphanumeric item is
      * (HRLHLHCLANU045F005), and HRLHLHPDF90D does not say otherwise.
      * Of methods written in COBOL and of the class library, in working
      * storage, the data of the object and the linkage section. The
      * part counts as before the INVOKE (ANSI X3.23-1985, IV-18).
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
           INVOKE O "fill" USING J N RETURNING T(2:4)
           DISPLAY T " " J N
           MOVE ALL "-" TO T MOVE 3 TO J MOVE 4 TO N
           INVOKE O "fill" USING J N RETURNING T(J:N)
           DISPLAY T " " J N
           MOVE ALL "-" TO T MOVE 7 TO J
           INVOKE O "fill" USING J N RETURNING T(J:)
           DISPLAY T " " J N
           MOVE ALL "-" TO G MOVE 3 TO J MOVE 4 TO N
           INVOKE O "fill" USING J N RETURNING E(I)(J:N)
           DISPLAY G " " J N
           INVOKE O "hold"
           MOVE ALL "-" TO E(1)
           INVOKE O "pass" USING E(1)
           DISPLAY E(1)
           INVOKE CharacterArray "withLengthValue" USING L X
               RETURNING S
           MOVE ALL "-" TO T
           INVOKE S "getValue" RETURNING T(3:6)
           DISPLAY T
           MOVE ALL "-" TO T MOVE 5 TO J
           INVOKE S "getValue" RETURNING T(J:)
           DISPLAY T
           MOVE ALL "-" TO T MOVE 2 TO J MOVE 8 TO N
           INVOKE S "getValue" RETURNING T(J:N)
           DISPLAY T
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
