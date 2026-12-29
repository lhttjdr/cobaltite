# Routines of the run-time libraries which Cobaltite does not have

## Purpose and limits

A CALL of a routine which belongs to the library of the compiler (`PC_PRINT_FILE`, `X"91"`, `C$SLEEP`, `CEEDAYS`) and which Cobaltite cannot execute is never silent: run, compiled programs and Java name it before the first statement and end where it is reached, check and lint tell it, the graph names it. What a routine does is not here; one that gets executed leaves the list in the same commit. Those of Micro Focus are in [mf-library-text-logic.md](mf-library-text-logic.md), [mf-library-byte-streams.md](mf-library-byte-streams.md), [mf-library-files.md](mf-library-files.md) and, not yet built, [mf-library-memory.md](mf-library-memory.md).

Cases: [cases/library-routines.tsv](cases/library-routines.tsv). CALL itself is in [calls.md](calls.md). For users: [docs/using/library-routines.md](../docs/using/library-routines.md).

## Parts

| Part | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-rules/libraries.tsv` | a line for each routine: library, name or number, page or chapter, book, the systems to which the page limits it | all |
| `crates/cobaltite-rules/src/libraries.rs` | the lookup (`routine`), the name in the bytes of a CALL (`called_name`), the texts (`warned`, `refused`) | all |
| `missing_routines` in `crates/cobaltite-ir/src/programs.rs` | goes through all programs once they are joined, as only then the names which the user gives are known | the warnings of run, compile, java and test |
| `lacks_routine` in `crates/cobaltite-interp/src/lib.rs` and `crates/cobaltite-native/src/programs.rs` | the end of the run at the CALL or SET | run, compiled |
| `lacks_routine` in `crates/cobaltite-java/src/calls.rs`, `crates/cobaltite-java/src/CobolLibrary.java` | the same in Java: for a literal in the translated text, for an item when the program runs, with the list put in | Java |
| `of_library` in `crates/cobaltite-semantics/src/calls.rs`, the rule `CAL003` of `cobaltite-lint` | the remark at the CALL | check, lint |
| `crates/cobaltite-graph/src/calls.rs` | a `Routine` with `kind`, `page`, `book` and `executed` | graph |

## Steps

1. The bytes of the name are read, by the dialect of the program which has the CALL: the programs of a run can have several. One byte from X"80" on which is on the list, or is no character of the encoding, is the number of a routine and gets the name `X"91"`; everything else is decoded.
2. The name is looked up as CALL finds it: a program, an entry point, a class extension, a routine Cobaltite has. For GnuCOBOL the list is asked before the programs.
3. If nothing has the name, the list is asked. A routine which `[[calls]]` answers is answered; another one ends the run.
4. A name on no list is a missing program, as in calls.md.

Before the run the literals go through the same steps, in every program given, and each which would end the run gets a warning. A name in an item is looked at only at the CALL.

## Decisions

- **ON EXCEPTION is not taken by itself.** It is for a program which cannot be made available (HRLHLHPDF804). Whether the system of the program has the routine is not known: some are limited to DOS, Windows and OS/2 (chapter fhdire of Object COBOL 4.1), most are not. A program which goes on in that branch without a word can give a wrong result with status 0.
- **The run ends at the CALL, not before it.** A CALL in a branch which is not taken, as on an error path, leaves the result right. Output and files written before the CALL remain, which the warning tells beforehand. Refusing before the run was ruled out, as such programs give right results.
- **Each message names only what helps there.** A program of the name for Micro Focus and IBM; an answer of `[[calls]]` in run and compiled programs, also for a number; `missing = true` to take ON EXCEPTION; in Java that nothing helps for a number or for GnuCOBOL.
- **A number is compared as a byte**, before the name is read in the encoding of the source: `X"A7"` and `X"B0"` are katakana in Shift_JIS, `X"91"` is half a character. `X"41"` is the name A. With `CHARSET"EBCDIC"` a literal written as `X"91"` is the number, and the literal "j", the same byte, is a name; a constant of level 78 counts as its literal. An item has only the byte: the name of the letter is looked for first, and if nothing has it, the byte is taken as the number and the run ends, also with ON EXCEPTION (`number_for_letter` in the interpreter and in cobaltite-native). The message names both.
- **Micro Focus and IBM: a program of the user, an entry point or an answer wins.** A program which the CALL does not see, as one in another program, does not count, and the message does not name it. No page found tells which one the system takes ([evidence](../docs/evidence/README.md#mf-library-name-clash)).
- **GnuCOBOL: its own routine wins**, also over a given program of that name, and only in capitals ([evidence](../docs/evidence/README.md#gnucobol-library-routines)). The run ends at the CALL, and the message says so.
- **The case of the letters does not count for the others.** The books of Micro Focus want capitals and do not tell what another case does; IBM makes the names capitals.
- **The version is not looked at.** Most versions are held only in parts, so that a missing page says nothing about the version.
- **`check --for` gives the finding the severity of its rule**, and a warning makes it fail. The commands do not refuse the program, so it is not in `refused_by`; a setting or a comment of the linter turns it off.

## Refusals

| Where | Text |
| --- | --- |
| before the first statement, a warning | `CALL "PC_PRINT_FILE": a routine of the Micro Focus library (<page>, <book>), which Cobaltite does not have. The run ends there if it is reached, also with ON EXCEPTION` |
| at the CALL | `not supported: CALL "PC_PRINT_FILE", a routine of the Micro Focus library (<page>, <book>), which Cobaltite does not have. It is not known whether the system of the program has it, so ON EXCEPTION is not taken.` and what helps |
| SET ... TO ENTRY | the same with `SET ... TO ENTRY`, but `so there is no address to give` in place of the words on ON EXCEPTION, which the statement does not have |
| a number on no page | `CALL X"99", a routine called by number which no page of Micro Focus lists` |
| GnuCOBOL, a given program has the name | `cobc 3.2 takes its own routine, not the given program of that name.` in addition |

## Known limits

- `CHARSET"EBCDIC"`: check tells for an item with X"91" that its programs are not known (CAL001), with the number and the letter as the reason, and nothing at SET ... TO ENTRY; for an item with "j" it takes the letter alone.
- For GnuCOBOL the case of a name in an item is not known to check: the data flow has its values in capitals.
- Java, GnuCOBOL: the warning of the translation does not name a given program which is in another file.
- IBM: the books of Language Environment are not in `reference/`; the list has the services which the Programming Guide and the Migration Guide of Enterprise COBOL 6.4 name.
- RM/COBOL and ACUCOBOL-GT: no program with a CALL is run for these dialects; check, lint and the graph name the routines. There are no rules for ACUCOBOL-GT, so those of Micro Focus stand in for them where nobody names any (`Rules::stands_in_for`), but the library is that of ACUCOBOL-GT; with `--rules`, and in a project, it is that of the rules. The same holds for the other dialects without rules, which have no list.
- Fujitsu and Hitachi: no list yet.
- The data flow does not know what a routine writes: arguments BY REFERENCE are unknown after the CALL.
