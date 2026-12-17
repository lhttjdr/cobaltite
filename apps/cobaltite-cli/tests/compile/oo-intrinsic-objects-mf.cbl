       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: instances of the intrinsic
      * classes in a compiled program, which "new" and "withValue"
      * make (clintr0i, clintr0q), and "withLength" and
      * "withLengthValue" of cobolpicx (clpicx0p, clpicx0q), by the
      * pages and, where they are silent, the class-library source of
      * Personal COBOL for Windows 1.1 (intrnsic.cbl, comp5.cbl,
      * compx.cbl, picx.cbl): the comparisons with another instance
      * (clintr0c, clintr03, clintr08), "getValue" and "setValue"
      * (clintr06, clintr0k), "hash" (clcmp509), "asCompX", "asCOMP5"
      * and "asPicX" (clcmp503, clcmp502, clcmp505), "compareTo"
      * (clpicx0a), "equalsIgnoreCase" (clpicx0g), "indexOfString"
      * (clpicx0j), "concat" (clpicx0b), "asUppercase" and
      * "trimBlanks" of an instance (clpicx05, clpicx0o), "atPut"
      * (clpicx07), "asSeparateLines" (clpicx04) and "finalize"
      * (clbase0u). "indexOfString" outside the data raises an
      * exception, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           COBOLComp5 IS CLASS "comp5"
           cobolcompx IS CLASS "compx"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 B2 OBJECT REFERENCE.
       01 C2 OBJECT REFERENCE.
       01 E2 OBJECT REFERENCE.
       01 S2 OBJECT REFERENCE.
       01 V PIC X(4) COMP-5 VALUE 7.
       01 M PIC X(4) COMP-5 VALUE 9.
       01 G PIC X(4) COMP-5.
       01 P PIC X(6) VALUE "banana".
       01 Q PIC X(6) VALUE "cherry".
       01 Y PIC X(6) VALUE "BANANA".
       01 T PIC X(6) VALUE " ab   ".
       01 NA PIC X(2) VALUE "na".
       01 U8 PIC X(8).
       01 E PIC X.
       01 LN.
           03 PIC XX VALUE "ab".
           03 PIC X VALUE X"0A".
           03 PIC XXX VALUE "cde".
           03 PIC XX VALUE X"0A0A".
           03 PIC X VALUE "f".
       01 N2 PIC S9(9) COMP-5 VALUE 2.
       01 N3 PIC S9(9) COMP-5 VALUE 3.
       01 N4 PIC S9(9) COMP-5 VALUE 4.
       01 N6 PIC S9(9) COMP-5 VALUE 6.
       01 N7 PIC S9(9) COMP-5 VALUE 7.
       01 N9 PIC S9(9) COMP-5 VALUE 9.
       01 L PIC S9(9) COMP-5.
       01 W PIC 9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 B PIC 99 COMP-X.
       01 D PIC 999.
       PROCEDURE DIVISION.
           INVOKE COBOLComp5 "withValue" USING V RETURNING O
           INVOKE COBOLComp5 "withValue" USING M RETURNING A
           INVOKE O "lessThan" USING A RETURNING R
           DISPLAY R
           INVOKE O "equal" USING A RETURNING R
           DISPLAY R
           INVOKE A "greaterThanOrEqual" USING O RETURNING R
           DISPLAY R
           INVOKE O "getValue" RETURNING G
           DISPLAY G
           INVOKE O "setValue" USING M
           INVOKE O "equal" USING A RETURNING R
           DISPLAY R
           INVOKE O "hash" RETURNING L
           DISPLAY L
           INVOKE O "asCompX" RETURNING C2
           INVOKE C2 "isCompX" RETURNING R
           DISPLAY R
           INVOKE C2 "asCharacterArray" RETURNING E2
           INVOKE E2 "display"
           INVOKE O "asCOMP5" RETURNING E2
           IF E2 = O
               DISPLAY "self"
           END-IF
           INVOKE O "asPicX" RETURNING S2
           INVOKE S2 "display"
           DISPLAY "."
           INVOKE V AS COBOLComp5 "asCOMP5" RETURNING E2
           INVOKE E2 "getValue" RETURNING G
           DISPLAY G
           INVOKE O "finalize" RETURNING O
           IF O = NULL
               DISPLAY "gone"
           END-IF
           INVOKE cobolpicx "withLengthValue" USING N6 P RETURNING O
           INVOKE cobolpicx "withLengthValue" USING N6 Q RETURNING A
           INVOKE O "compareTo" USING A RETURNING L
           DISPLAY L
           INVOKE cobolpicx "withLengthValue" USING N6 Y RETURNING B2
           INVOKE O "equalsIgnoreCase" USING B2 RETURNING B
           MOVE B TO D
           DISPLAY D
           INVOKE cobolpicx "withLengthValue" USING N2 NA RETURNING S2
           INVOKE O "indexOfString" USING S2 N4 RETURNING W
           DISPLAY W
           INVOKE O "concat" USING S2 RETURNING C2
           INVOKE C2 "display"
           DISPLAY "."
           INVOKE cobolpicx "newClass" USING N6 RETURNING C
           INVOKE P AS C "concat" USING S2 RETURNING U8
           DISPLAY U8
           INVOKE O "asUppercase" RETURNING C2
           INVOKE C2 "display"
           DISPLAY "."
           INVOKE cobolpicx "withLengthValue" USING N6 T RETURNING C2
           INVOKE C2 "trimBlanks" RETURNING E2
           INVOKE E2 "size" RETURNING L
           DISPLAY L
           INVOKE cobolpicx "withLength" USING N3 RETURNING C2
           INVOKE C2 "at" USING N2 RETURNING E
           IF E = LOW-VALUE
               DISPLAY "low"
           END-IF
           INVOKE O "atPut" USING N3 "N"
           INVOKE O "display"
           DISPLAY "."
           INVOKE cobolpicx "withLengthValue" USING N9 LN RETURNING C2
           INVOKE C2 "asSeparateLines" RETURNING A
           INVOKE A "size" RETURNING L
           DISPLAY L
           INVOKE A "at" USING N2 RETURNING E2
           INVOKE E2 "display"
           DISPLAY "."
           INVOKE O "indexOfString" USING S2 N7 RETURNING W
           DISPLAY "not reached"
           STOP RUN.
