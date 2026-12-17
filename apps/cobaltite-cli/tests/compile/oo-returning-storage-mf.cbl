       IDENTIFICATION DIVISION.
       PROGRAM-ID. SHOP.
      * Native OO COBOL of Micro Focus: INVOKE of a method of the
      * class library with RETURNING to a number in the data of an
      * object, of the class object, and of a method: an item of
      * OBJECT-STORAGE, alone and in a group, and of LOCAL-STORAGE of
      * the method. "at" of a collection "ofValues" puts the bytes of
      * the element there.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           OrderedCollection IS CLASS "ordrdcll"
           Counter IS CLASS "counter".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D OBJECT REFERENCE.
       01 C OBJECT REFERENCE.
       01 N PIC S9(9) COMP-5 VALUE 5.
       PROCEDURE DIVISION.
           INVOKE OrderedCollection "ofReferences" USING N
               RETURNING D
           INVOKE Counter "new" RETURNING C
           INVOKE D "add" USING C
           INVOKE D "add" USING D
           INVOKE C "count" USING D
           INVOKE D "add" USING C
           INVOKE Counter "count" USING D
           STOP RUN.
       END PROGRAM SHOP.
       CLASS-ID. Counter INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Counter IS CLASS "counter"
           OrderedCollection IS CLASS "ordrdcll"
           COBOLComp5 IS CLASS "comp5"
           Base IS CLASS "base".
       CLASS-OBJECT.
       OBJECT-STORAGE SECTION.
       01 Fs PIC S9(9) COMP-5.
       METHOD-ID. "count".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           INVOKE L "size" RETURNING Fs
           DISPLAY "class " Fs
           EXIT METHOD.
       END METHOD "count".
       END CLASS-OBJECT.
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Sz PIC S9(9) COMP-5.
       01 G.
           05 Gn PIC S9(9) COMP-5.
           05 Gt PIC X(3) VALUE "end".
       METHOD-ID. "count".
       LOCAL-STORAGE SECTION.
       01 Ls PIC S9(9) COMP-5.
       01 K PIC S9(9) COMP-5.
       01 V OBJECT REFERENCE.
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           INVOKE L "size" RETURNING Sz
           INVOKE L "size" RETURNING Gn
           INVOKE L "size" RETURNING Ls
           DISPLAY Sz " " Gn " " Gt " " Ls
           MOVE 4 TO K
           INVOKE OrderedCollection "ofValues" USING COBOLComp5 K
               RETURNING V
           MOVE 42 TO Ls
           INVOKE V "add" USING Ls
           MOVE 1 TO K
           INVOKE V "at" USING K RETURNING Gn
           DISPLAY Gn " " Gt
           EXIT METHOD.
       END METHOD "count".
       END OBJECT.
       END CLASS Counter.
