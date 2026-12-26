      * The item of RETURNING of a method is the storage of the item
      * after RETURNING of the INVOKE (HRLHLHDPF602, HRLHLHPDF307): an
      * edited item, which is not edited again (HRLHLHPDF907), one
      * which the method does not set, a number which it reads first,
      * and an item in the data of the object, which the method also
      * has by its name.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. CLIENT.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Shop IS CLASS "shop".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 O OBJECT REFERENCE.
       01 E PIC X/XX.
       01 N PIC 9(3) VALUE 5.
       PROCEDURE DIVISION.
           INVOKE Shop "new" RETURNING O
           MOVE "old" TO E
           INVOKE O "keep" RETURNING E
           DISPLAY "E [" E "]"
           INVOKE O "edit" RETURNING E
           DISPLAY "E [" E "]"
           INVOKE O "count" RETURNING N
           INVOKE O "count" RETURNING N
           DISPLAY "N " N
           INVOKE O "hold"
           STOP RUN.
       END PROGRAM CLIENT.
       CLASS-ID. Shop INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Shop IS CLASS "shop"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Held PIC X(4) VALUE "held".
       METHOD-ID. "keep".
       LINKAGE SECTION.
       01 L PIC X/XX.
       PROCEDURE DIVISION RETURNING L.
           EXIT METHOD.
       END METHOD "keep".
       METHOD-ID. "edit".
       LINKAGE SECTION.
       01 L PIC X/XX.
       PROCEDURE DIVISION RETURNING L.
           DISPLAY "edit [" L "]"
           MOVE "abc" TO L
           EXIT METHOD.
       END METHOD "edit".
       METHOD-ID. "count".
       LINKAGE SECTION.
       01 L PIC 9(3).
       PROCEDURE DIVISION RETURNING L.
           ADD 1 TO L
           EXIT METHOD.
       END METHOD "count".
       METHOD-ID. "hold".
       PROCEDURE DIVISION.
           INVOKE SELF "fill" RETURNING Held
           DISPLAY "Held [" Held "]"
           EXIT METHOD.
       END METHOD "hold".
       METHOD-ID. "fill".
       LINKAGE SECTION.
       01 L PIC X(4).
       PROCEDURE DIVISION RETURNING L.
           DISPLAY "fill [" L "]"
           MOVE "full" TO L
           DISPLAY "in it [" Held "]"
           EXIT METHOD.
       END METHOD "fill".
       END OBJECT.
       END CLASS Shop.
