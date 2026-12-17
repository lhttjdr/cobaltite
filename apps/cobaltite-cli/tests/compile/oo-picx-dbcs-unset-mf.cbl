       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: cobolpicx by the rule
      * run.dbcs-environment, in a compiled program. picx.cbl of
      * Personal COBOL for Windows 1.1 asks DBCSCharacterArray "if not
      * isSBCSEnv": "StringLengthInBytes" for "equalbyLengthValue"
      * (clpicx0h; line 123), "charLengthInBytes" for "atPut" (clpicx07;
      * line 451), and a Dictionary compares keys of a template by its
      * "equalbyLengthValue" (dictinry.cbl, line 954).
      * Without the rule, executed where the bytes read have none of
      * x"80" or more, single-byte in every code set (cyswit, gsfeat),
      * and refused at "includesKey" of H8.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           cobolpicx IS CLASS "picx"
           Dictionary IS CLASS "dictinry"
           Association IS CLASS "associtn".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 C OBJECT REFERENCE.
       01 O OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 T OBJECT REFERENCE.
       01 U OBJECT REFERENCE.
       01 D OBJECT REFERENCE.
       01 P PIC X(6) VALUE "banana".
       01 Q PIC X(6) VALUE "cherry".
       01 J PIC X(6) VALUE X"82A0616E616E".
       01 H PIC X(3) VALUE "key".
       01 H8 PIC X(3) VALUE X"82A061".
       01 N3 PIC S9(9) COMP-5 VALUE 3.
       01 N6 PIC S9(9) COMP-5 VALUE 6.
       01 I PIC S9(9) COMP-5 VALUE 3.
       01 B PIC 99 COMP-X.
       01 D3 PIC 999.
       01 R PIC 99 COMP-5.
       PROCEDURE DIVISION.
           INVOKE cobolpicx "newClass" USING N6 RETURNING C
           INVOKE P AS C "equalbyLengthValue" USING N6 Q RETURNING B
           MOVE B TO D3
           DISPLAY D3
           INVOKE P AS C "atPut" USING N3 "N"
           DISPLAY P
           INVOKE cobolpicx "newClass" USING I RETURNING T
           SET A TO NULL
           INVOKE Association "newClass" USING T A RETURNING U
           MOVE 8 TO I
           INVOKE Dictionary "ofValues" USING U I RETURNING D
           INVOKE C "new" RETURNING O
           INVOKE D "atPut" USING H O
           INVOKE D "includesKey" USING H RETURNING R
           DISPLAY R
           INVOKE D "includesKey" USING H8 RETURNING R
           DISPLAY R
           INVOKE P AS C "equalbyLengthValue" USING N6 J RETURNING B
           MOVE B TO D3
           DISPLAY D3
           STOP RUN.
       END PROGRAM SHOP.
