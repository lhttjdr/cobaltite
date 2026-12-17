       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: INVOKE ... AS, which "uses the
      * data item as an instance of the cloned class" (opfwin), in a
      * compiled program: "size" and "sizeInBytes" (clintr0l,
      * clintr0n), "isComp5" and "isCompX" (clcmp50a, clcmpx09),
      * "display" of cobolpicx (clpicx0f) and "setValue" (clintr0k),
      * of an intrinsic class and of a clone of one (clintr0j).
      * "asHEX", whose form no page tells (clcmp504), is not executed,
      * which ends the run.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           COBOLComp5 IS CLASS "comp5"
           cobolcompx IS CLASS "compx"
           cobolpicx IS CLASS "picx".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 V PIC X(4) COMP-5 VALUE 7.
       01 K PIC X(4) COMP-X VALUE 5.
       01 P PIC X(6) VALUE "banana".
       01 Q PIC X(6) VALUE "cherry".
       01 N PIC S9(9) COMP-5 VALUE 6.
       01 L PIC S9(9) COMP-5.
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE V AS COBOLComp5 "size" RETURNING L
           DISPLAY L
           INVOKE V AS COBOLComp5 "isComp5" RETURNING R
           DISPLAY R
           INVOKE K AS cobolcompx "isCompX" RETURNING R
           DISPLAY R
           INVOKE cobolpicx "newClass" USING N RETURNING C
           INVOKE P AS C "display"
           DISPLAY "."
           INVOKE P AS C "setValue" USING Q
           DISPLAY P
           INVOKE P AS C "sizeInBytes" RETURNING L
           DISPLAY L
           INVOKE V AS COBOLComp5 "asHEX" RETURNING L
           DISPLAY "not reached"
           STOP RUN.
