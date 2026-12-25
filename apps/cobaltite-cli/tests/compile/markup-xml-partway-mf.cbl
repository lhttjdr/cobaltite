      * XML PARSE of Micro Focus of a document which is not well
      * formed after some events (UXJ023, HRLHLHAXME01): the events are
      * read before the first is told, so the processing procedure
      * does not run for any, compiled as in the interpreter (T0378,
      * crates/cobaltite-interp/tests/unspecified_markup.rs).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. XMLPW.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 D PIC X(40) VALUE '<a><b>x</b><c d></c></a>'.
       PROCEDURE DIVISION.
       MAIN.
           DISPLAY 'before'
           XML PARSE D PROCESSING PROCEDURE P
           DISPLAY 'after'
           STOP RUN.
       P.
           DISPLAY 'event ' XML-EVENT.
