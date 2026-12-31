P1 Does the FETCH arm (`description/src/sql.rs`, OpenESQL, NULL without indicator) call `host_not_known` for an item and for both parts of a level 49 item, leaving SELECT INTO, CALL, Db2 and ODBC refusals as they are?
P2 Is `can_arise` true for an OpenESQL FETCH with an INTO item without indicator or with `through`, outside `has_area && ...`, so that a program which looks at SQLCODE only, or has no SQLSTATE, SQLWARN or SQLCA use, goes on compiled?
P3 Do compiled and `run` print the same and stop at the same place for: item not used, used, given a value first, moved as a group, passed to a called program, level 49, table with NULL in row 2, one item twice in INTO, both ANSI92ENTRY?
P4 Is a FETCH through a descriptor (SQLDA) tried compiled, not only read?
P5 Is the emitted code unchanged for a run whose FETCHes have an indicator on each item, and for Pro*COBOL and Db2 programs; does a test say so?
P6 Does the design say that the looks are of the whole run, and is no claim made of speed after a NULL has come?
P7 Is the message of compiled programs the same as that of `run` (place, item name, reason), also for a subscripted table item?
P8 Is SQLERRMC of -19425 the text of Server Express in Rust and Java, with its page and year, and is it said as measured nowhere; do guide, evidence/sql.md:518 and the message no longer say no page has it (en, zh, ja)?
P9 Are `compile.rs:2092`, OES-024, `design/unknown-contents.md:33`, `opentp1-openesql.md:57`, the doc of `can_arise`, the comment `native/src/sql.rs:210` and the line of T1314 (`sql_compiled.rs:39`) all turned round?
