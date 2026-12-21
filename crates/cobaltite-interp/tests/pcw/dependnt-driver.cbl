      * Drives dependnt.cbl of the class library of Personal COBOL 1.1
      * with one dependent: IdentitySet (cliset00), asOrderedCollection
      * (clcoll12), a Callback (clcalb05, clcalb06) and do (clcoll0k).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. DRIVER.
       ENVIRONMENT DIVISION.
       OBJECT SECTION.
       CLASS-CONTROL.
           Watcher IS CLASS "watcher"
           Model IS CLASS "model".
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 M OBJECT REFERENCE.
       01 W OBJECT REFERENCE.
       PROCEDURE DIVISION.
           INVOKE Model "new" RETURNING M
           INVOKE Watcher "new" RETURNING W
           INVOKE M "changed" USING M
           INVOKE M "addDependent" USING W
           INVOKE M "changed" USING M
           INVOKE M "changed" USING W
           INVOKE M "removeDependent" USING W
           INVOKE M "changed" USING M
           INVOKE M "addDependent" USING W
           INVOKE M "removedependencies"
           INVOKE M "changed" USING M
           DISPLAY "end"
           STOP RUN.
