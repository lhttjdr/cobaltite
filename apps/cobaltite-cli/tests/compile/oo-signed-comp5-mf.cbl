       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: SignedCobolComp5, which
      * "stores a signed COBOL pic x(n) comp-5" (clscm500), in a
      * compiled program: "lessThanbyLengthValue" and
      * "GreaterThanbyLengthValue" with a sign (clscm506, clscm505),
      * "equalbyLengthValue" of COBOLComp5 (clscm5zz), "hash"
      * (clcmp509), "asCOMP5" (clcmp502), the class methods
      * "maximumSize" and "isComp5" (clscm504), instances (clintr0q,
      * clintr0c) and a SortedCollection of values in order with the
      * sign. "asCompX" of a negative number, whose value no page
      * tells, is not executed, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           COBOLComp5 IS CLASS "comp5"
           SignedCobolComp5 IS CLASS "scomp5"
           SortedCollection IS CLASS "srtdclln".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 NEG PIC S9(9) COMP-5 VALUE -2.
       01 POS PIC S9(9) COMP-5 VALUE 3.
       01 M1 PIC S9(4) COMP-5 VALUE -1.
       01 N2 PIC S9(9) COMP-5 VALUE 2.
       01 N3 PIC S9(9) COMP-5 VALUE 3.
       01 N4 PIC S9(9) COMP-5 VALUE 4.
       01 L PIC S9(9) COMP-5.
       01 W PIC 9(9) COMP-5.
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE NEG AS SignedCobolComp5 "lessThanbyLengthValue"
               USING N4 POS RETURNING R
           DISPLAY R
           INVOKE NEG AS COBOLComp5 "lessThanbyLengthValue"
               USING N4 POS RETURNING R
           DISPLAY R
           INVOKE NEG AS SignedCobolComp5 "lessThanbyLengthValue"
               USING N2 M1 RETURNING R
           DISPLAY R
           INVOKE NEG AS SignedCobolComp5 "equalbyLengthValue"
               USING N4 NEG RETURNING R
           DISPLAY R
           INVOKE POS AS SignedCobolComp5 "asCharacterArray"
               RETURNING O
           INVOKE O "display"
           DISPLAY "."
           INVOKE POS AS SignedCobolComp5 "hash" RETURNING L
           DISPLAY L
           INVOKE POS AS SignedCobolComp5 "asCOMP5" RETURNING O
           INVOKE O "GreaterThanbyLengthValue" USING N4 NEG RETURNING R
           DISPLAY R
           INVOKE SignedCobolComp5 "maximumSize" RETURNING W
           DISPLAY W
           INVOKE SignedCobolComp5 "isComp5" RETURNING R
           DISPLAY R
           INVOKE SignedCobolComp5 "withValue" USING NEG RETURNING O
           INVOKE SignedCobolComp5 "withValue" USING POS RETURNING A
           INVOKE O "lessThan" USING A RETURNING R
           DISPLAY R
           INVOKE SortedCollection "ofValues" USING SignedCobolComp5 N3
               RETURNING D
           INVOKE D "add" USING POS
           INVOKE D "add" USING NEG
           INVOKE D "first" RETURNING L
           DISPLAY L
           INVOKE NEG AS SignedCobolComp5 "asCompX" RETURNING O
           DISPLAY "not reached"
           STOP RUN.
