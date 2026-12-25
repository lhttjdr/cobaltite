       IDENTIFICATION DIVISION.
       PROGRAM-ID. KEYS.
      * ACCEPT of fields on the screen in a program in ISO-2022-JP,
      * whose escape sequences are bytes of the items (WHATWG Encoding
      * Standard 12.2.1): no page tells where the cursor goes over one
      * or what typing over one does (BKCICIADISS008, GUID-12D27CD2),
      * the point USC047, which no level accepts. Refused by run and by
      * the compiled program alike before anything is typed.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 A PIC X(8) VALUE '日'.
       PROCEDURE DIVISION.
           ACCEPT A AT 0101
           DISPLAY 'ACCEPTED' AT 0201
           STOP RUN.
