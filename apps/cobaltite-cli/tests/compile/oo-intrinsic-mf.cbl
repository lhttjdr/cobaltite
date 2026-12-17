       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: methods of the intrinsic
      * classes with INVOKE ... AS, in a compiled program, by the
      * pages and, where they are silent, by the class-library source
      * of Personal COBOL for Windows 1.1 (intrnsic.cbl, comp5.cbl,
      * compx.cbl, picx.cbl): the "byLengthValue" comparisons
      * (clcmp508, clcmpx07, clpicx0k, clpicx0h), "hash" (clcmp509,
      * clcmpx08, clpicx0i), "at" and "atPut" (clpicx06, clpicx07),
      * "asUppercase", "asLowercase", "trimBlanks" and "asPicX"
      * (clpicx05, clpicx03, clpicx0o, clpicx02), "asCharacterArray"
      * and "description" (clcmp501, clcmpx01, clpicx01), "getValue"
      * (clintr06), the class methods "maximumSize", "size",
      * "storingObjects", "isComp5", "containsCharacters" and
      * "baseClass" (clintr01, clcmp507, clpicx09; "maximumSize" of
      * cobolpicx is that of intrinsic, clintr0h, maxnumberbytes of
      * base.cbl), CobolPicX32
      * (clpi3200) and PicXToObject (clpixt00). "at" outside the data
      * raises an exception, which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           COBOLComp5 IS CLASS "comp5"
           cobolcompx IS CLASS "compx"
           cobolpicx IS CLASS "picx"
           CobolPicX32 IS CLASS "picx32"
           PicXToObject IS CLASS "picxtoob".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 V PIC X(4) COMP-5 VALUE 7.
       01 M PIC X(4) COMP-5 VALUE 9.
       01 K PIC X(4) COMP-X VALUE 5.
       01 J PIC X(2) COMP-X VALUE 5.
       01 G PIC X(4) COMP-5.
       01 P PIC X(6) VALUE "banana".
       01 Q PIC X(6) VALUE "cherry".
       01 T PIC X(6) VALUE " ab   ".
       01 H PIC X(2) VALUE "ab".
       01 U PIC X(6).
       01 E PIC X.
       01 Y PIC X(6) VALUE "BANANA".
       01 Z PIC X(32) VALUE "thirty-two".
       01 Z2 PIC X(32).
       01 N2 PIC S9(9) COMP-5 VALUE 2.
       01 N3 PIC S9(9) COMP-5 VALUE 3.
       01 N4 PIC S9(9) COMP-5 VALUE 4.
       01 N6 PIC S9(9) COMP-5 VALUE 6.
       01 N9 PIC S9(9) COMP-5 VALUE 9.
       01 L PIC S9(9) COMP-5.
       01 W PIC 9(9) COMP-5.
       01 R PIC 99 COMP-5.
       01 B PIC 99 COMP-X.
       01 D PIC 999.
       PROCEDURE DIVISION.
           INVOKE V AS COBOLComp5 "lessThanbyLengthValue"
               USING N4 M RETURNING R
           DISPLAY R
           INVOKE K AS cobolcompx "equalbyLengthValue"
               USING N2 J RETURNING B
           MOVE B TO D
           DISPLAY D
           INVOKE cobolpicx "newClass" USING N6 RETURNING C
           INVOKE P AS C "lessThanbyLengthValue"
               USING N6 Q RETURNING B
           MOVE B TO D
           DISPLAY D
           INVOKE P AS C "equalsIgnoreCasebyLengthValue"
               USING N6 Y RETURNING B
           MOVE B TO D
           DISPLAY D
           INVOKE V AS COBOLComp5 "hash" RETURNING L
           DISPLAY L
           INVOKE K AS cobolcompx "hash" RETURNING L
           DISPLAY L
           INVOKE P AS C "at" USING N2 RETURNING E
           DISPLAY E
           INVOKE P AS C "atPut" USING N3 "N"
           DISPLAY P
           INVOKE P AS C "asUppercase" RETURNING U
           DISPLAY U
           INVOKE Y AS C "asLowercase" RETURNING U
           DISPLAY U
           INVOKE T AS C "trimBlanks" RETURNING U
           DISPLAY "[" U "]"
           INVOKE Q AS C "asPicX" RETURNING U
           DISPLAY U
           INVOKE V AS COBOLComp5 "asCharacterArray" RETURNING O
           INVOKE O "display"
           INVOKE K AS cobolcompx "description" RETURNING O
           INVOKE O "display"
           INVOKE P AS C "asCharacterArray" RETURNING O
           INVOKE O "display"
           DISPLAY "."
           INVOKE M AS COBOLComp5 "getValue" RETURNING G
           DISPLAY G
           INVOKE V AS COBOLComp5 "isIndexed" RETURNING R
           DISPLAY R
           INVOKE P AS C "isComp5" RETURNING R
           DISPLAY R
           INVOKE COBOLComp5 "maximumSize" RETURNING W
           DISPLAY W
           INVOKE cobolpicx "maximumSize" RETURNING L
           DISPLAY L
           INVOKE C "size" RETURNING L
           DISPLAY L
           INVOKE C "storingObjects" RETURNING R
           DISPLAY R
           INVOKE cobolpicx "containsCharacters" RETURNING R
           DISPLAY R
           INVOKE C "baseClass" RETURNING O
           INVOKE O "size" RETURNING L
           DISPLAY L
           INVOKE CobolPicX32 "sizeInBytes" RETURNING L
           DISPLAY L
           INVOKE Z AS CobolPicX32 "display"
           DISPLAY "."
           INVOKE cobolpicx "newClass" USING N2 RETURNING C
           INVOKE H AS C "hash" RETURNING L
           DISPLAY L
           INVOKE PicXToObject "keyData" USING Z C RETURNING A
           INVOKE A "getkey" RETURNING Z2
           DISPLAY Z2
           INVOKE H AS C "at" USING N9 RETURNING E
           DISPLAY "not reached"
           STOP RUN.
