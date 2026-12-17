       IDENTIFICATION DIVISION.
       PROGRAM-ID. FILENAMES.
      * Native OO COBOL of Micro Focus: Filename of the class library
      * in a compiled program (clflnm00 of the copy of Server Express
      * 4.0 SP2). "withValue" (clflnm13), "exists" (clflnm0c),
      * "IsDirectory" (clflnm0n) and "sizeOfFile" (clflnm10) of a file
      * which the program writes; "withLengthValue" (clflnm11),
      * "setPathZ", "setBasenameZ" and "setExtensionZ" (clflnm0x,
      * clflnm0t, clflnm0v), "getValueZ" (clflnm0m), "size"
      * (clflnm0y), "equalsIgnoreCase" (clflnm0b) and
      * "asExternalFilename" (clflnm02); and a CharacterArray which
      * "new" made, whose "contents are undefined" (clchar14), until
      * "setValue" (clchar19). "path" ends the run, as the pages do
      * not tell the class of what it gives back (clflnm0r).
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT MADE ASSIGN TO "made.txt"
               ORGANIZATION IS LINE SEQUENTIAL.
       OBJECT SECTION.
       CLASS-CONTROL.
           CharacterArray IS CLASS "chararry"
           Filename IS CLASS "filename".
       DATA DIVISION.
       FILE SECTION.
       FD MADE.
       01 LINE-OF-MADE PIC X(5).
       WORKING-STORAGE SECTION.
       01 F OBJECT REFERENCE.
       01 G OBJECT REFERENCE.
       01 S OBJECT REFERENCE.
       01 R PIC 99 COMP-5.
       01 K PIC 9(9) COMP-5.
       01 L PIC S9(9) COMP-5.
       01 NAME-OF-MADE.
           05 FILLER PIC X(8) VALUE "made.txt".
           05 FILLER PIC X VALUE LOW-VALUE.
       01 NAME-OF-OTHER.
           05 FILLER PIC X(9) VALUE "other.txt".
           05 FILLER PIC X VALUE LOW-VALUE.
       01 WINDOWS-NAME PIC X(15) VALUE "c:\dos\fred.txt".
       01 NEW-PATH.
           05 FILLER PIC X(5) VALUE "d:\x\".
           05 FILLER PIC X VALUE LOW-VALUE.
       01 NEW-BASE.
           05 FILLER PIC X(6) VALUE "alfred".
           05 FILLER PIC X VALUE LOW-VALUE.
       01 NEW-EXTENSION.
           05 FILLER PIC X(3) VALUE "bak".
           05 FILLER PIC X VALUE LOW-VALUE.
       01 Z PIC X(20) VALUE ALL "*".
       01 X PIC X(6) VALUE "cherry".
       PROCEDURE DIVISION.
           OPEN OUTPUT MADE
           MOVE "hello" TO LINE-OF-MADE
           WRITE LINE-OF-MADE
           CLOSE MADE
           INVOKE Filename "withValue" USING NAME-OF-MADE RETURNING F
           INVOKE F "exists" RETURNING R
           DISPLAY R
           INVOKE F "IsDirectory" RETURNING R
           DISPLAY R
           INVOKE F "sizeOfFile" RETURNING K
           DISPLAY K
           INVOKE Filename "withValue" USING NAME-OF-OTHER RETURNING G
           INVOKE G "exists" RETURNING R
           DISPLAY R
           INVOKE G "sizeOfFile" RETURNING K
           DISPLAY K
           MOVE 15 TO L
           INVOKE Filename "withLengthValue" USING L WINDOWS-NAME
               RETURNING F
           INVOKE F "setPathZ" USING NEW-PATH
           INVOKE F "setBasenameZ" USING NEW-BASE
           INVOKE F "setExtensionZ" USING NEW-EXTENSION
           INVOKE F "getValueZ" RETURNING Z
           DISPLAY Z(1:15)
           INVOKE F "size" RETURNING K
           DISPLAY K
           INVOKE F "equalsIgnoreCase" USING G RETURNING R
           DISPLAY R
           INVOKE F "asExternalFilename" RETURNING S
           INVOKE S "display"
           DISPLAY "|"
           MOVE 6 TO L
           INVOKE CharacterArray "new" USING L RETURNING S
           INVOKE S "setValue" USING X
           INVOKE S "display"
           DISPLAY "|"
           INVOKE F "path" RETURNING S
           STOP RUN.
