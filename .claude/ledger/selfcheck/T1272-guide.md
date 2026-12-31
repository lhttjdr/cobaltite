# T1272: what the guide has to say (en; zh and ja the same)

## Pages

| Page | What |
| --- | --- |
| `docs/using/other-results.md` | the two lines below, and the part "Numbers which another statement moves" with both examples |
| `docs/dialects/compatibility/option-effects.md:771` | behind "`REWRITE` and `RELEASE`": ", by `INITIALIZE ... REPLACING`, by `SOURCE` of a report and by `FROM` and `USING` of the screen" |
| `option-effects.md:863` | `HOST-NUMMOVE`: "the statements after it which move or compare numbers; for a report the `SOURCE` clauses after it" |
| `docs/dialects/dialect-versions.md:244`, `docs/execution/semantic-rules.md:907` to `909` | behind `MOVE`: "also of `INTO`, `FROM`, `INITIALIZE ... REPLACING` and `ACCEPT ... FROM DATE`; `PERFORM VARYING ... FROM` is no `MOVE` and is not cut (HRLHLHPDFB01)" |
| `other-results.md:94` | stays; the new lines stand behind it |
| `docs/evidence/micro-focus.md` | the search record: `T1272-logs/search.md` |

## Lines of the table

| Who is affected | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus with `HOST-NUMMOVE`, which `DIALECT"ENTCOBOL"`, `"OS390"` and `"COBOL370"` set too: a `PIC 9` item with spaces or letters which [another statement moves](#numbers-which-another-statement-moves) to an alphanumeric item: `INITIALIZE ... REPLACING ... BY`, `SOURCE` of a report, `FROM` or `USING` of the screen | The characters were moved. To a number or an edited item the run stopped with error 163 | The run stops: `moving CODE-N with HOST-NUMMOVE, as its characters are not a valid number` | Send the group around the item, or add `NOHOST-NUMMOVE` behind the dialect |
| Micro Focus with `TRUNC"ACU"`, also by `DIALECT"ACU"`: `INITIALIZE ... REPLACING ... BY` and `ACCEPT ... FROM DATE`, `DAY`, `DAY-OF-WEEK` or `TIME` to a [`COMP-5` item whose picture is too small](#numbers-which-another-statement-moves) | All digits: 1234567 in `S9(5)`; `java` refused most of them | The digits of the picture: 34567, in Java too | A picture which has room |

## The part

Two sentences: these statements store by the rules of `MOVE` (HRLHLHPDF90B, HRLHLHPDF801, HRLHLHRWRI0Z, HRLHLHPDF50C), so the two directives count for them. Not for `PERFORM VARYING ... FROM`, whose page has no `MOVE`. Not yet for `UNSTRING ... INTO`, `TO` and `USING` of the screen at the end of an `ACCEPT`, and `CHAIN USING`. For a report the last `$SET` before the `SOURCE` clause counts, for the screen the last one before `DISPLAY` or `ACCEPT`. Then the examples x-guide1 (with its message), x-guide2 (remedy), x-guide4 and x-guide5 of `T1272-logs/cases.txt`, each run by the test of the page.
A blank `PIC 9` field in a report line: say that it stops only where the printable item is `PIC X`, as `Z` and `9` stopped before.
