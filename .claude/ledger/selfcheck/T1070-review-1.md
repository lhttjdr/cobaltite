# T1070 (c85bab757): RETURN, words only; the code is right
1. Guide other-results.md:10, 90 to 118 (en, zh, ja): Java programs WITHOUT ON SIZE ERROR change too: NUM-712 showed remainder 0, now .999994; only where the decimals of quotient and divisor together exceed 30; the warning is new. Table cell, paragraph with old and new, tested example.
2. NUM-712 cites p. 837 for a value its table does not give (.999994000000000001): mark the last two lines `ours` and add the decimals of the product to the known limit (design/move-arithmetic.md:91). Correcting limited_division: T1234.
# T1089 (632f64092): RETURN
1. `format --dialect GC` changes a tab in a literal INSIDE EXEC SQL, and USQ052 is then never asked (MF the same today); formatter.md:71 says EXEC blocks are not touched. **The tab in an EXEC block stays as written, for GC and MF alike; a row each.**
2. "No page tells of it" is false: ACUCOBOL-GT 8.1.3 pp. 2-10, 2-11 (task T1233); NetCOBOL J2UL-2305-03Z0 p. 609 TAB(8|4): a tab as a value stays. RM/COBOL and ISO 1985: search the manuals here and record it. Correct other-results.md, compatibility/sources.md:10 (en, zh, ja), design/source-characters.md, SRL-015.
3. Header of gc_tabs.rs: SRL-021 too.
The five crates ran whole on 632f64092: green (T1089-logs/crates.log); after the correction only format, gc_tabs, mf_tabs, the guide tests.
