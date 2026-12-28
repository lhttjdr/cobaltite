      * Edges which the graph has: `tests/flow_trace.rs` takes them out.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EDGES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC 9.
       01 B PIC 9.
       PROCEDURE DIVISION.
           MOVE 1 TO A.
           ADD A 1 GIVING B.
           DISPLAY B.
           STOP RUN.
