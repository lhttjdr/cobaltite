# T0816 review points: DBSPACE at levels 8 and 9

P1 Two facts, both done: the start value of level 8, and `MF"n"` that no longer sets DBSPACE with the products 8 and 9. One alone leaves `$SET MF"8"` wrong (MDV-192, 195).
P2 The product decides, not the number in `MF"n"`: `MF"8"` with level 10 and later still sets it (MDV-196).
P3 Level 9 keeps DBSPACE as its default, though its book of 1994 says NODBSPACE; the later note is cited for it, and the row says why.
P4 Both readers agree: the characters of the source (`dialects.rs:1078`) and the settings of the statements (`settings.rs:887`), whose start value stands twice; `options.rs:863-880` compares them. A row where they would differ: NODBSPACE, then `MF"8"`, with a literal that has U+3000 and a MOVE SPACE.
P5 The double-byte spaces of the source at level 8: Shift_JIS converts them, UTF-8 is refused (MDV-198). Is that told as a change, with the way out tried word for word (`DBSPACE`, `NOCONVSPACE`)?
P6 Every directive that sets it at level 8 is tried, with its value: VSC2"1" and SAA"1" are not VSC2"2" (the pages name "2" and "3"; SAA any).
P7 MF without a level at 8: no program that runs today stops (`DBCS"3" MF`), and UDI070 is neither widened nor lifted here.
P8 `micro_focus.rs:4160` changes its expected value: with the page in its comment, not only the number.
P9 The source is named as what it is: a help of Microsoft COBOL 5.0 in a third party's copy; no HRCDR page is cited for level 8.
P10 option-effects.md:1152, options.md:181 and national-dbcs.md:83 no longer say only "above MF"7"", in en, zh and ja; the version table names levels 8 and 9.
P11 The rows run with `--rules MF`; the test shows that the rules given do not set DBSPACE themselves.
