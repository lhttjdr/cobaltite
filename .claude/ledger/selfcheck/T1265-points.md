# T1265: points of the review (feasibility-checker, from the study and its section Checked)

P1 `OLD.cbl` and `NEW.cbl`, both OLD, `CALL "OLD"` and `CALL X` with "OLD": does each run `OLD.cbl` in run, compiled and Java, in both orders of the files?
P2 Java, name in an item: is `OLD` one `case` only, although `names_shared` still finds it shared by ENTRY? Rows for CALL, CANCEL and an entryCallback, each through javac.
P3 `CALL "NEW"`, then `CALL "OLD"`: does the run stop in all three ways (D4), with a message which names both files and a remedy which was tried?
P4 `X.cbl` (main, MAIN) and `MAIN.cbl` (MAIN), SUB calls "MAIN": does it stop, and not run the copy? The main program is there by its own name, not by `File`.
P5 `CALL "NEW"`, `CANCEL "OLD"`: does it stop, and not cancel nothing without a word? And `CANCEL "OLD"` before any CALL?
P6 `[[opentp1.services]] program = "OLD"` with both copies: is it still "there are several programs OLD"? `service_program` asks with `By::Call`.
P7 `SET P TO ENTRY "OLD"` and `ADDRESS OF PROGRAM "OLD"` with both copies: still several programs or as today, as they name no file?
P8 `foo.cbl` and `foo_old.cbl`, both FOO: UNIX with CASE, UNIX with NOCASE, Windows with NOCASE: which one is chosen, by which row? `programs_named` does not get `windows` today.
P9 `Y.cbl` and `NEW.cbl` both OLD, no `OLD.cbl`; `a/OLD.cbl` and `b/OLD.cbl` both OLD: still several programs? Copies with PROGID-INT-NAME too?
P10 Do check, lint, data flow and graph name the program which the run calls (`Linker::find`, `Scopes::reached`), and is `run.program.shared-name` gone for it? They have the rule themselves.
P11 `contained_calls.rs:524` (SEPA.cbl, TWO.cbl) stops today and runs afterwards: is it changed by intent, with its line in Changed-results?
P12 Slice 2: `AA.cbl` has BB, `BB.cbl` has AA, `CALL "BB"`: does the new point name both programs, stop by default in three ways, and with `unguaranteed` call the program of `BB.cbl`?
P13 Slice 2, D2: FOO behind MAIN in the caller's source beside `FOO.cbl` runs as today; FOO as second program of `LIB.cbl` beside `FOO.cbl` is the point. Where does the function get the source of a program?
P14 A caller of GnuCOBOL or IBM beside two Micro Focus copies: as today?
P15 Is the web search for the new point in `docs/evidence/` before it is registered?
P16 (design review) `OLD.cbl` WITHOUT a PROGRAM-ID paragraph beside `NEW.cbl` with OLD: its name is that of the file (HRLHLHPDFX01) and `file_name` is None (`name_files`), so condition 4 leaves it to several programs, though it is certainly OLD.int. Row, and what `no_other_copy` and the note of Java do then?
P17 (design review) Can a namesake without a `file_name` reach `no_other_copy` at all, after condition 4? If not, its text and its branch go away.
P18 (design review, round 2) sub.cbl with NOCASE and without PROGRAM-ID (name SUB, file sub), a caller with CASE: CALL "sub" ON EXCEPTION does the phrase today; with a file_name `by_file` finds it. Row, "Which programs change", UCA083 for CALL "SUB" beside it?
P19 (code review, round 1) A CALL "OLD" which is never reached, beside two copies: on 140e69e852 the run goes on to its end, as "several programs" stops only at the statement. Now one program is found, so what is asked of a found program BEFORE the run counts: `refused_calls` (UCA019: OLD has the convention 1024) in run and compiled; the translation to Java (SUB calls OLD, OLD calls SUB; an argument shorter than the parameter). Rows, and "Which programs change"?
P20 (design review of P19) `refused_calls` refuses more than UCA019 for a program found (UCA018, two storages for one parameter), and the translation to Java more than two things (RETURNING on one side, a number not described as the parameter): do design and guide (en, zh, ja) say the rule, with these as examples and not as the whole list, and is one of the others a row?
