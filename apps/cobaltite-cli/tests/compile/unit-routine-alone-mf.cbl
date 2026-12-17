      * A unit test routine of the Micro Focus Unit Testing Framework
      * outside a test case which the runner calls: the pages tell only
      * what it does in one (GUID-D6AC86CD), so the run ends there.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. P.
       PROCEDURE DIVISION.
           DISPLAY "BEFORE"
           CALL "MFU_ASSERT_FAIL_Z" USING BY REFERENCE z"X"
           DISPLAY "NOT HERE"
           STOP RUN.
       END PROGRAM P.
