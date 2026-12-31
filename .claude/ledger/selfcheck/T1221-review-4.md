# T1221, design round 4 (1007b862a): RETURN, for one column of one row

The five points of round 3 and P15 to P17 are answered; the points of round 2 too. Two sentences of the row "section" are left. Nothing else is to be changed; the next round reads only these.

1. False 1 (~/.cobaltite/scratch-moved/T1221-review/r4/alt, run --coverage and the Java read): `SW. GO TO S1.` with `ALTER SW TO PROCEED TO S2`. The GO TO is executed, control goes to S2; run counts section S1 0, the rule tells 1 ("a GO TO of the section itself is executed"). Words: "... and not a GO TO of a paragraph which an ALTER of the program names". A row, and ALTER in gen4.py.
2. False 0 by the words (r4/empty): a section without paragraphs and statements, into which control falls: run counts 1; "all its paragraphs and all statements before them are not" holds for none of them, so 0. The model has the guard (`P or K`), the page has not. Words: "it has some, and all ...; an empty section or paragraph is not known". A row.

Binding for the code (no round for them):
3. `<class>.java` belongs to the class only if its COBOL_LINES are those of the SMAP of the class: `cobaltite java -o` without `--classes` writes the text anew and leaves the class. Else: as "no text".
4. "PERFORM or GO TO of the section itself": as the program resolves the name, not by the word (a paragraph of the same name in the section around it).
