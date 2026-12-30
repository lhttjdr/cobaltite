# null in JSON

What `JSON GENERATE` and `JSON PARSE` do with `null`, for Micro Focus and IBM, and what changes for IBM programs which already use `INDICATING`, `IGNORING` or `CONVERTING ... NULL`.

Related: [XML and JSON](../dialects/compatibility/execution.md#xml-and-json) · [behaviour no manual settles](../unspecified-behaviour.md) · [all docs](../README.md)

**For Micro Focus these phrases now run, as Visual COBOL 11.0 has them.** Before, each was refused (c5hUvFM3~REdTprn24lLIg, rO5PKRtYxXpyRfrc_2cbqw). The subscript `ALL` runs too: `JSON GENERATE d FROM b1(ALL) NAME b1 OMITTED` (ap9ZLBEBQgJvQ8RYDXbucA).

**For IBM, a program which reads `JSON-STATUS` after a null for an item with `INDICATING` now stops there.** Older versions gave 0, which no page tells.

## Example

```cobol
       identification division.
       program-id. jsonnull.
       data division.
       working-storage section.
       01 g.
          05 a       pic x(3) value "old".
          05 a-null  pic x.
       01 d          pic x(40).
       procedure division.
           move '{"g":{"a":null}}' to d
           json parse d into g
             indicating a is json null using "Y" and "N" in a-null
           end-json
           if json-status = 0 display "all there" end-if
           display a a-null
           stop run.
```

| Version and setting | Result |
| --- | --- |
| now, `MF` and `IBM` | the run ends at the `if` with `not supported: JSON-STATUS after a JSON PARSE with a null for an item which has INDICATING` and the code `UXJ032` for Micro Focus, `UXJ033` for IBM |
| `--unspecified UXJ=unguaranteed` | `JSON-STATUS` is 32, and the program shows `oldY` |
| older versions, `IBM` | `all there`, then `oldY` |

What to do: ask the indicator, `if a-null = "N" display "all there" end-if`. The program then shows `oldY`. A program which does not read `JSON-STATUS` runs as before. If a contained program reads it, the run ends at the `JSON PARSE`.

## Who is affected

IBM programs which ran before and now stop or give another result. The code of Micro Focus for the same place is in the second column.

| Program | Codes | Older versions | Now, and what to do |
| --- | --- | --- | --- |
| It reads `JSON-STATUS` after an indicated null | `UXJ033`, `UXJ032` | 0 | the run ends there; ask the indicator, or accept 32 (in a table 64) |
| The array is shorter than its table, and the table or an item in it has `INDICATING` | `UXJ035`, `UXJ034` | the indicators of the other occurrences stayed as they were | the run ends at the statement; `unguaranteed` gives them the value for "no null" |
| The text has the name of the indicator | `UXJ042`, `UXJ041` | `JSON-STATUS` 2 | the run ends at the statement; `unguaranteed` does as before |
| `NAME` or `SUPPRESS` of the indicator | `UXJ040`, `UXJ039` | no effect | refused before the run; take the phrase out, or accept that it has no effect |
| `JSON PARSE` with one indicator for two items, `SUPPRESS` of an item with `INDICATING`, or two constants for one item | `UXJ037`, `UXJ036` | one of the phrases counted | refused before the run at every level; write one phrase for each item |
| `JSON PARSE` with `CONVERTING ... NULL USING ZERO` of an alphabetic item | none | zeros | refused before the run, as `MOVE` does not allow it |
| A condition-name with reference modification, as `n-null(1:1)`, also after `USING` of `BOOLEAN`; Micro Focus programs with `BOOLEAN` too | none | it was ignored | refused before the run; take it out |
| Two phrases for one item which agree, as two indicators | none | the second was lost | both count |

These ran into a refusal before and run now: `JSON PARSE` of a text without the name of an item with `INDICATING`, whose indicator gets the value for "no null"; and an indicator outside the group.

To accept a point, write `--unspecified UXJ033=unguaranteed`, or the code under `[unspecified]` in `cobaltite.toml`. Each accepted point is a warning.

## A group of which SUPPRESS leaves nothing (Micro Focus)

**`JSON GENERATE` writes `{}` for the group of `FROM` if `SUPPRESS` leaves out everything in it, and `null` at 3.0** (GUID-EA039140 of Visual COBOL and Enterprise Developer 3.0 and 4.0, bo4qNheOXKz7ZQdSPlaI1g of Visual COBOL 12.0).

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. M.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 G.
   05 A PIC X(3) VALUE SPACES.
   05 H.
      10 B PIC 9 VALUE 0.
01 T PIC X(60).
01 N PIC 99.
PROCEDURE DIVISION.
JSON GENERATE T FROM G COUNT IN N SUPPRESS A B
DISPLAY T(1:N) " " N
STOP RUN.
END PROGRAM M.
```

| Dialect | The program shows |
| --- | --- |
| `MF`, and from `MF:VC-4.0` on | `{"G":{}} 08` |
| `MF:VC-3.0` | `{"G":null} 10` |
| older versions of Cobaltite, `MF` | the run ended at the statement with `not supported: SUPPRESS which leaves nothing of G` |

- `SUPPRESS` with `WHEN` does the same if every condition is true when the statement runs.
- `H`, a group in `G` of which nothing is left, is left out, at 3.0 too.
- The receiver has to have room for the text before `SUPPRESS`, as with any `SUPPRESS`.
- Programs which ran before give the same result with the built-in rules; IBM and GnuCOBOL write what they wrote. Only [a rule file without the rule](#a-rule-file-without-json-all-suppressed) stops some of them.

### A rule file without json-all-suppressed

**A rule file which extends no dialect needs `json-all-suppressed` for `JSON GENERATE` with `SUPPRESS`.** Such programs ran before, also where `SUPPRESS` leaves something; now they are refused before the run. Without `SUPPRESS` they run. The message has:

```
there is no rule for run.json-all-suppressed
```

- **Remedy:** add the rule, or extend a dialect. `"null"` is for Visual COBOL and Enterprise Developer 3.0, `"empty-object"` for all others:

```toml
[run]
json-all-suppressed = "empty-object"
```
