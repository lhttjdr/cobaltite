# T1282: what the guide has to say (en; zh and ja the same)

| Place | Now | Then |
| --- | --- | --- |
| `docs/using/directives.md:721` | "... and `RETRYLOCK` between two `READ` statements for one file" is not yet | the words go |
| `directives.md:723` | "`REMAINDER` and `SWITCH-TYPE` count from their `$SET` on"; "`RETRYLOCK` between two `READ` statements for one file stays refused." | "`REMAINDER`, `RETRYLOCK` and `SWITCH-TYPE` count ... each `READ` goes by the last `RETRYLOCK` or `NORETRYLOCK` before it (HRCDRHCDIR5P)"; the last sentence goes |
| `docs/dialects/compatibility/option-effects.md:871` | "`READ` statements with and without it for one file are refused: not yet" | "the `READ` statements after it, also of a file which an outer or another program describes" |
| `docs/dialects/compatibility/README.md:156` | the examples of `$SET: Any` | `RETRYLOCK` with them |
| `docs/dialects/compatibility/execution.md:1529` to `1531` | for which files it has no effect | add: "Each `READ` goes by the last directive before it. A `USE` counts if it stands in the program which describes the file, with `GLOBAL` or without, or if the program with the `READ` sees it. For an `EXTERNAL` file `FILE STATUS`, `USE` and the directive of the program with the `READ` count; no page tells it (ours)" |
| `execution.md`, the sentence on `EXTERNAL` files whose programs differ in what they lock | names no directive | stays; `RETRYLOCK` is not part of what they lock |
| `docs/using/input/README.md:1150` (table) | "the same; a `READ` waits for a locked record, which ends the run, see below" | "a `READ` behind it waits ..." |
| `input/README.md:1159` | "A program with `FILE STATUS` and a `USE` which names the file does not need that in two cases" | stays true; behind it the list below |
| `docs/using/other-results.md` | - | one line for each of the three programs below, linked to input/README.md |
| `docs/evidence/README.md:2033` (`RETRYLOCK`) | the two texts | the search record of `T1282-logs/search.md` |

Who is affected (Micro Focus, a `GLOBAL` file read by a contained program; the record is locked):

| Program | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| `$SET RETRYLOCK` stands before the contained program, and not before the outer one | the `READ` had 9/068 | it waits; if the lock is one of the same run, the run stops | `$SET NORETRYLOCK` before the contained program |
| the reverse | the `READ` waited, or the run stopped | 9/068 | `$SET RETRYLOCK` before the contained program |
| `RETRYLOCK` up to 2.3, or `RM` with `FILE STATUS` from 3.0 on, where the only `USE` for the file is in the contained program | the `READ` waited, or the run stopped | 9/068, and the declarative is performed | `READ ... WITH WAIT` |

With one setting for the source, and no such `USE`, nothing changes. Example of the guide, run by its test: MDR-645 (the message) with the remedy MDR-646, of `T1282-logs/cases.txt`.
