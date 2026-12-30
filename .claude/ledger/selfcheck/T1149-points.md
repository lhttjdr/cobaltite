# T1149 slice 1 review points: check, lint and the data flow inside a file join a CALL by the letters which run uses

Rule: the linker of `semantics/src/calls.rs` joins a CALL to a separate program or ENTRY only if a reading of the name finds it. From studies/T1149.md, before design and code. Expected results come from the pages and rows of CALLS-1280 on, not from our output.

P1 One question, one function: `find`, `is_there`, `lacking`, `of_routine`, `public`, `link_all` and `passed` ask the same. A search shows every comparison of a program name in `calls.rs`, and what `return_code.rs`, `backend/lib.rs`, `cli/main.rs` and `graph/lib.rs` get from it. Is it the rule of `run.program-names`, or a second rule beside it?
P2 The false error goes: CASE, `CALL "SUB"` with 2 bytes, `"sub"` uses 5: no `check.calls.size`, status 0; `lint` without the false DAT003. The same text with `CALL "sub"` still has the error (control).
P3 The lost error comes: `"sub"` and `"SUB"` in one run, `CALL "sub"` with 2 bytes: told for `sub`. In one file and in two files. In the editor and the graph too, whose `Settled` has capitals as its key.
P4 Open names (UCA082): `PROGRAM-ID. sub.` with "sub" and with "SUB" stays joined (CALLS-1333 green); `Sub` with "sUb" is not; `sub` beside `"SUB"` with "SUB" is not decided. `stored_letters` gives `None` for all three: how are they told apart?
P5 Both sides by their own file: caller NOCASE and program CASE, the reverse, FOLDCALLNAME"UPPER" and "LOWER" with and without CASE. A row each, with the result of `run` beside it.
P6 ENTRY "e" with CALL "E"; AS "sub"; a file without PROGRAM-ID; Z"sub" and X"737562". Not only the PROGRAM-ID.
P7 Unchanged, each with a row or a named test: contained programs in any letters, CICS LINK and XCTL, NOCASE, IBM COMPAT. GnuCOBOL and LONGMIXED: changed or not as the PM decided, and told.
P8 A name in an item: its letters are not known here yet, so it stays joined in any letters. The row says `defect`, the guide says it, and no comment claims more.
P9 A CALL that is joined no more: what is said of its arguments (`can_leave`, the "unless" of the remarks, DAT001 to DAT003, CAL003 for a routine whose name a program has in other letters)? A program per rule, not a sentence.
P10 Told in one way: "check, lint and graph" in mf-names-of-programs.md, its known limits, compatibility/README.md:174 in en, zh, ja. The graph links and the index are still as before until slices 2 and 4, and the text says which reader does what. An index cache from before the change is not taken.

Found in review 1, could have been named before:

P11 Files of two dialects in one project, one of them MF with CASE: MF `CALL "sub"` and an IBM `PROGRAM-ID. SUB`; IBM `CALL "SUB"` and an MF `"sub"`. `run` shows `none` for both. Do check, lint and graph join them (`Entry::letters` and `Call::letters` are None for the other dialect)? D1 is about projects of GnuCOBOL and LONGMIXED alone.
P12 UCA082 at `unguaranteed`: the name is as it is written, so `CALL "SUB"` does not find `PROGRAM-ID. sub`. Do check, lint and graph ask the policy of the file, or join by either reading at every level?
P13 `--base` of a Cobaltite before the change, format 25, with a source that is incomplete now: its summary is kept from the base and has no `letters` for an ENTRY. What does `CALL "e"` of ENTRY "e" get then?
