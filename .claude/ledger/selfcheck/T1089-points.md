# T1089 review points: a tab in a source of GnuCOBOL is spaces up to the next stop

Rule: with GC each tab becomes spaces up to the next stop of `--tab-length` (8), in literals too, before the line is read. From studies/T1089.md, before code. Evidence: cobc 3.2, measured (`gc.sh` in ~/.cobaltite/scratch-moved/T1089).

P1 Only the condition of Pro*COBOL goes (`characters_with`, dialects.rs:1087). Both callers (`backend/src/parser.rs:153`, `parser/src/tokens.rs:86`) give the same text; a copybook with a tab length of its own in the project follows its own.
P2 The stop counts columns of the line, in bytes: fixed and free, two tabs in a literal, two literals, `é` before the tab. Expected values are those of cobc, not ours.
P3 Copybook, COPY REPLACING, REPLACE with a tab in pseudo-text, a continued literal: tabe.cbl, compared with cobc.
P4 `--tab-length 4` as `-ftab-width=4`, and 1. Text which the padding moves behind column 72 is not read, as before.
P5 EXEC SQL in a GC source: USQ052 still refuses a tab in a literal of a block at its default; PCL-006 stays. A tab in a COBOL literal of the same source is padded at each level of USQ052.
P6 `--tab-stops` with GC, which `with_tab_stops` cannot do: refused or told, not silently x"09". Who uses it for the columns alone is not stopped without need.
P7 Positions: errors and the JSON of parse, graph and lint still point at the column of the file; the formatter does not write spaces for a tab of a literal without a word (docs/using/formatter.md:24).
P8 IBM, RM, ISO and no dialect keep x"09", with a row. Guide: who is affected, X"09" as the remedy, tried in run, compiled and Java; en, zh, ja.
P9 (feasibility) Pro*COBOL with GC and --tab-length 4, a tab between words of an EXEC SQL block (S5 of feas-1230/c): still runs, or is told under Affected with a row.
P10 (feasibility) `format --dialect GC` on a literal with a tab: what is written, told in formatter.md for GC and MF, a row each.
P11 (review 1) `format` with GC and a tab in a literal of EXEC SQL: the block stays as written (formatter.md, EXEC SQL), and a program which USQ052 refuses does not run after `format`.
P12 (review 1) "No page tells of it" is looked up for each dialect the sentence names: ACUCOBOL-GT 8.1.3 Reference Manual 2.2.1 and 2.2.2, NetCOBOL TAB(8|4).
