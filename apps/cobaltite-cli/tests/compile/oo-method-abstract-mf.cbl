       IDENTIFICATION DIVISION.
       PROGRAM-ID. DRAW.
      * Native OO COBOL of Micro Focus: ABSTRACT methods, SYNC, GET and
      * SET PROPERTY, and methods whose own names are such words
      * (HRLHLHPDFX06).
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Square IS CLASS "square".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 S OBJECT REFERENCE.
       01 N PIC 99 VALUE 7.
       PROCEDURE DIVISION.
           INVOKE Square "new" RETURNING S
           INVOKE S "SETSIDE" USING N
           MOVE 0 TO N
           INVOKE S "GETSIDE" RETURNING N
           DISPLAY "side " N
           INVOKE S "describe"
           INVOKE S "static"
           INVOKE S "sync"
           INVOKE S "get"
           STOP RUN.
       END PROGRAM DRAW.
       CLASS-ID. Shape IS ABSTRACT INHERITS FROM Base.
       OBJECT SECTION.
       CLASS-CONTROL.
           Shape IS CLASS "shape"
           Base IS CLASS "base".
       OBJECT.
       METHOD-ID. "area" IS ABSTRACT.
       END METHOD "area".
       METHOD-ID. "corners" ABSTRACT.
       PROCEDURE DIVISION.
       END METHOD "corners".
       METHOD-ID. "describe" SYNC.
       PROCEDURE DIVISION.
           DISPLAY "shape"
           INVOKE SELF "area"
           INVOKE SELF "corners"
           EXIT METHOD.
       END METHOD "describe".
       END OBJECT.
       END CLASS Shape.
       CLASS-ID. Polygon IS ABSTRACT INHERITS FROM Shape.
       OBJECT SECTION.
       CLASS-CONTROL.
           Polygon IS CLASS "polygon"
           Shape IS CLASS "shape".
       OBJECT.
       METHOD-ID. "corners" OVERRIDE.
       PROCEDURE DIVISION.
           DISPLAY "corners"
           INVOKE SUPER "corners"
           EXIT METHOD.
       END METHOD "corners".
       END OBJECT.
       END CLASS Polygon.
       CLASS-ID. Square INHERITS FROM Polygon.
       OBJECT SECTION.
       CLASS-CONTROL.
           Square IS CLASS "square"
           Polygon IS CLASS "polygon".
       OBJECT.
       OBJECT-STORAGE SECTION.
       01 Edge PIC 99 VALUE 0.
       METHOD-ID. "AREA" OVERRIDE.
       PROCEDURE DIVISION.
           DISPLAY "area of " Edge
           EXIT METHOD.
       END METHOD "AREA".
       METHOD-ID. GET PROPERTY Side.
       LINKAGE SECTION.
       01 L PIC 99.
       PROCEDURE DIVISION RETURNING L.
           MOVE Edge TO L
           EXIT METHOD.
       END METHOD.
       METHOD-ID. SET PROPERTY Side.
       LINKAGE SECTION.
       01 L PIC 99.
       PROCEDURE DIVISION USING L.
           MOVE L TO Edge
           EXIT METHOD.
       END METHOD.
       METHOD-ID. "static".
       PROCEDURE DIVISION.
           DISPLAY "named static"
           EXIT METHOD.
       END METHOD "static".
       METHOD-ID. SYNC.
       PROCEDURE DIVISION.
           DISPLAY "named SYNC"
           EXIT METHOD.
       END METHOD.
       METHOD-ID. GET.
       PROCEDURE DIVISION.
           DISPLAY "named GET"
           EXIT METHOD.
       END METHOD.
       END OBJECT.
       END CLASS Square.
