       IDENTIFICATION DIVISION.
       PROGRAM-ID. F.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT S1 ASSIGN TO "sw.dat".
           SELECT  U1 ASSIGN TO "srtnone.dat" FILE STATUS IS FS.
           SELECT G1 ASSIGN TO "srtout.dat".
       DATA DIVISION.
       FILE SECTION.
       SD S1. 
       01 SR. 02 SK PIC X. 02 SV PIC X(4).
       FD U1 .
       01 UR PIC X(5).
       FD G1 .
       01 GR PIC X(5).
       WORKING-STORAGE SECTION.
       01 FS PIC XX VALUE "--".
       PROCEDURE DIVISION.
       M. SORT S1 ASCENDING KEY SK USING U1 GIVING G1. DISPLAY FS.
           STOP RUN.
