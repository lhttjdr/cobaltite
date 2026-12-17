       IDENTIFICATION DIVISION.
       PROGRAM-ID. WIRING.
      * The component framework of Base (chapter 21 of "OO Programming
      * with Object COBOL", opfwcm): "makeComponent", output signals,
      * input sockets with the methods of their signals, "connect"
      * (21.2.3 and clbase0a) and "connectTo" (clbase0b), and "signal",
      * which invokes the methods "in the order that the components
      * were connected together" (21.2.4), with "one object handle as a
      * parameter" or without one; a socket which does not recognize a
      * signal ignores it.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Switch IS CLASS "switch"
           Lamp IS CLASS "lamp".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       01 A OBJECT REFERENCE.
       01 B OBJECT REFERENCE.
       01 F PIC 99 COMP-5.
      * The names are null-terminated.
       01 Flipped.
         05 PIC X(7) VALUE "flipped".
         05 PIC X VALUE X"00".
       01 Data-Sig.
         05 PIC X(4) VALUE "data".
         05 PIC X VALUE X"00".
       01 In-Socket.
         05 PIC X(2) VALUE "in".
         05 PIC X VALUE X"00".
       01 On-Flip.
         05 PIC X(6) VALUE "onFlip".
         05 PIC X VALUE X"00".
       01 On-Data.
         05 PIC X(6) VALUE "onData".
         05 PIC X VALUE X"00".
       PROCEDURE DIVISION.
           INVOKE Switch "new" RETURNING S
           INVOKE Lamp "new" RETURNING A
           INVOKE A "named" USING "A"
           INVOKE Lamp "new" RETURNING B
           INVOKE B "named" USING "B"
           INVOKE S "makeComponent"
           INVOKE S "defineOutSignal" USING Flipped
           INVOKE S "defineOutSignal" USING Data-Sig
           INVOKE A "makeComponent"
           INVOKE A "defineInSocket" USING In-Socket
           INVOKE A "defineInSignal" USING Flipped In-Socket On-Flip
           INVOKE B "makeComponent"
           INVOKE B "declareSocket" USING In-Socket
           INVOKE B "defineInSignal" USING Flipped In-Socket On-Flip
           INVOKE B "defineInSignal" USING Data-Sig In-Socket On-Data
           INVOKE S "connect" USING B In-Socket
           INVOKE S "connectTo" USING A In-Socket
           INVOKE S "isOutputSignal" USING Flipped RETURNING F
           DISPLAY "flipped is an output signal " F
           INVOKE A "isInputSignal" USING In-Socket Data-Sig RETURNING F
           DISPLAY "A recognizes data " F
           INVOKE B "isInputSignal" USING In-Socket Data-Sig RETURNING F
           DISPLAY "B recognizes data " F
           INVOKE S "flip"
           INVOKE S "send" USING A
           DISPLAY "done"
           STOP RUN.
       END PROGRAM WIRING.
       CLASS-ID. Switch INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Switch IS CLASS "switch"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "flip".
       LOCAL-STORAGE SECTION.
       01 Flipped.
         05 PIC X(7) VALUE "flipped".
         05 PIC X VALUE X"00".
       PROCEDURE DIVISION.
           DISPLAY "flipping"
           INVOKE SELF "signal" USING Flipped
           DISPLAY "flipped"
           EXIT METHOD.
       END METHOD "flip".
       METHOD-ID. "send".
       LOCAL-STORAGE SECTION.
       01 Data-Sig.
         05 PIC X(4) VALUE "data".
         05 PIC X VALUE X"00".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           INVOKE SELF "signal" USING Data-Sig L
           EXIT METHOD.
       END METHOD "send".
       END OBJECT.
       END CLASS Switch.
       CLASS-ID. Lamp INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Lamp IS CLASS "lamp"
           Base IS CLASS "base".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Called PIC X.
       METHOD-ID. "named".
       LINKAGE SECTION.
       01 L PIC X.
       PROCEDURE DIVISION USING L.
           MOVE L TO Called
           EXIT METHOD.
       END METHOD "named".
       METHOD-ID. "onFlip".
       PROCEDURE DIVISION.
           DISPLAY "lamp " Called " is on"
           EXIT METHOD.
       END METHOD "onFlip".
       METHOD-ID. "onData".
       LINKAGE SECTION.
       01 L OBJECT REFERENCE.
       PROCEDURE DIVISION USING L.
           DISPLAY "lamp " Called " got lamp " WITH NO ADVANCING
           INVOKE L "show"
           EXIT METHOD.
       END METHOD "onData".
       METHOD-ID. "show".
       PROCEDURE DIVISION.
           DISPLAY Called
           EXIT METHOD.
       END METHOD "show".
       END OBJECT.
       END CLASS Lamp.
