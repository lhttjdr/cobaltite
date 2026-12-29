# T1171 review points: a copybook that cannot be read alone is no fault

P1 Is only the case "copybook AND not readable alone" silenced? BAD.cbl beside it is still told with status 1 (STR-275), and the same text as NAMEPIC.cbl outside of a copybook folder too (STR-272).
P2 A whole program in a `.cpy` with a syntax error stays an error: PROGRAM-ID, and also CLASS-ID and FUNCTION-ID (STR-273).
P3 A fragment whose comment has the word PROGRAM-ID: is it still taken as a fragment (STR-274)? `is_program` searches raw bytes.
P4 Both messages go, the parser's "Incomplete parse" and "Could not parse", in text and in JSON, and `summary`, `exit` and `files` of the JSON agree with that.
P5 What else is told of that file stays: bad bytes, refused line endings, accepted points of the policy (`tell_noticed`), also in the early return (STR-276).
P6 `layout`, `flow` and `uses` share the branch: unchanged? run, compile, java and test still refuse such a file, and `check --for` tells it (STR-277).
P7 check, lint AND the manifest of analyze agree (`graph_warnings.rs:445`), for a copybook that is a unit of the project as well (STR-278).
P8 `is_copybook` is reused, not written a second time; with `--project` the extensions and paths of the project count, without it those of the command.
P9 All dialects take the path: rows for MF, IBM and GC. HRLHLHCOMP02 is cited for MF only.
P10 The guide says in en, zh and ja that a mistake in a copybook is now found only through a program that copies it, with `--preprocess`; its example is tested. STR-238, source-units.md and json.md:109 do not contradict it.
P11 The example of the guide is tried exactly as written: without `--preprocess`, CUST.cbl itself is red for another reason (study, 6b). Does the guide name the option?
