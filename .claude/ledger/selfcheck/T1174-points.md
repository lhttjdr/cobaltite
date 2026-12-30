# T1174 review points: which directives set DBCS and DBSPACE, by version (written by the author from the points of T0816 and the cases, at the order of the PM)

P1 The table of the design is whole: every page of a directive in reference/ which names DBCS or DBSPACE was read, not only the five of the brief.
P2 One table in the code; the settings and the reader of the source both ask it, and no copy of a line is left.
P3 VSC2 without a value and "4" set DBCS"2"; COBOL370"1" and "2" DBCS"3"; each for the products whose page says it.
P4 ENTCOBOL, OS390 and MVS from the first book which has them; at a product whose book lacks them they set nothing.
P5 The last one counts, for DBCS and for DBSPACE by itself: before, behind, two $SET, command line and source; NO forms.
P6 A program which ran and stops now (PIC N with DBCS"3" and VSC2"4" behind it; VSC2"2" at levels 7 and 8) has the way out, tried word for word, in the guide.
P7 They do not count as DBCS given, which excludes NCHAR; behind DBSPACE"MIXED" they are in UDI065.
P8 CONVSPACE up to level 8: the source stays, in Shift_JIS and UTF-8; what rests on a page and what is inferred is told.
P9 $SET CONVSPACE and NOCONVSPACE at level 8: what happened, what happens, and why.
P10 Told: option-effects, options, national-dbcs, the table at the top of directive-results, in en, zh and ja.
P11 No setting of another product or directive changed: the dump of the options.
