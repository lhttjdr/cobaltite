#!/bin/bash
# f.sh name "select" "fd" "ws" "code": a program with a file
{ printf '       IDENTIFICATION DIVISION.\n       PROGRAM-ID. T.\n       ENVIRONMENT DIVISION.\n       INPUT-OUTPUT SECTION.\n       FILE-CONTROL.\n'; echo "$2" | sed 's/^/           /'; printf '       DATA DIVISION.\n       FILE SECTION.\n'; echo "$3" | sed 's/^/       /';  printf '       WORKING-STORAGE SECTION.\n'; echo "$4" | sed 's/^/       /'; printf '       PROCEDURE DIVISION.\n       M.\n'; echo "$5" | sed 's/^/           /'; printf '           STOP RUN.\n'; } > $1.cbl
