# T1151 review points: EXTERNAL AS "rec" and AS "REC" are two records

P1 All six places answer alike: `is_same_record`, `difference`, Java `areas.rs` and `sharing.rs`, `external_names_differ`, graph `shared.rs`. Best one function; is a seventh found by the search for `eq_ignore_ascii_case` and `to_ascii_uppercase` near externals?
P2 A name without a literal is folded to capitals in the lowering: `rec EXTERNAL` and `REC EXTERNAL` stay one record (DAT-743), and `REC` with `AS "REC"` too (DAT-742).
P3 `REC EXTERNAL` beside `AS "rec"` are two (DAT-741): the case of a name and a literal, not only of two literals.
P4 Within one program: `"rec"` and `"REC"` are allowed now, twice `"rec"` stays refused, also a file and a record of one name (DAT-744).
P5 Only Micro Focus: IBM, ISO, RM and GC keep one record (DAT-748, cobc measured). The condition is a rule of the rule file, tried with `--rules MF` for another dialect.
P6 Files: `files.external-names` stays "any-case", and why (AS on an FD is refused) stands beside it; a record of an EXTERNAL file is still found by its file.
P7 The storages we make ourselves (SQLCA, EIB, EXHIBIT, an index of an EXTERNAL table) are still shared by all programs (DAT-749).
P8 Java `data.rs:621` compares a name in capitals with `d.name`: does an EXTERNAL record with a literal in small letters, not used by the program, still get its field and the check of its size?
P9 Two records means two starts: DEFAULTBYTE and the null bytes of each are set (DAT-740 shows a space, not the old value); different sizes no longer stop the run (DAT-745).
P10 Graph and data flow lose the edge between the two (DAT-747), and `unknown: external` stays where it was; does the format number have to rise?
P11 calls.md:349 in en, zh and ja; who is affected is told with both results and the way back, and `Changed-results:` lines name the programs. No sentence says it is refused.
P12 Letters outside of ASCII, a national literal and `X"..."`: compared as bytes, with no folding (names_in_source_encoding.rs).
P13 (code review; could have been named with P5) A rule file of the user without `extends`, written before the rule: `external_records_have_case` is not in `SELDOM_NEEDED` (run.rs), so `for_programs` refuses EVERY program with it, also one without EXTERNAL, though the lowering asks `needs("run.external-record-names")` for a literal alone, which it then never reaches. A test like without_a_rule_for_json_all_suppressed, and the guide's row for such files (as program-names.md has for `finding-programs`).
