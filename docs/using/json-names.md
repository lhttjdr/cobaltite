# Data names with `#` in JSON and XML (Micro Focus)

What to know when a Micro Focus program with data names such as `#pid` reads or writes other JSON or XML than with an earlier build of Cobaltite.

Related: [JSON and XML of Micro Focus](../dialects/compatibility/execution.md#json-of-micro-focus) · [all docs](../README.md)

**With `--dialect MF`, a `#` at the start of a data name is not part of the name in JSON and XML.** Visual COBOL 11.0 says so for `JSON PARSE` (AseJ0ppO6JrB4gBS5rE5FA), `JSON GENERATE` (c5hUvFM3~REdTprn24lLIg) and `XML GENERATE` (Su1UnFQnEH6nn8hS27gU_Q). Other dialects are as before.

## Who is affected

Programs with the dialect `MF` in which these statements write or fill items whose names start with `#`:

| The program has | Earlier builds | Now |
| --- | --- | --- |
| `JSON GENERATE` of `#pid` | `"#pid":12` | `"pid":12` |
| `XML GENERATE` of `#pid` | `<#pid>12</#pid>`, which is no valid XML | `<pid>12</pid>` |
| `JSON PARSE` into `#pid`, and the text has `"pid"` | the item kept its value, `JSON-STATUS` 3 | the item gets the value |
| `JSON PARSE` into `#pid`, and the text has `"#pid"` | the item got the value | the item keeps its value |
| `pid` and `#pid` in one group | ran | `not supported: two items of … with the name pid` |
| `XML GENERATE` of `#xml-a` | ran | refused, as `xml-a` is |
| `XML GENERATE` of `##a` | ran | `not supported: ##A in XML, as #a is not a valid name there` |

A data name with a digit after the `#`, as `#1st`, was refused with `not understood`. It runs now, as `1st` in JSON and `_1st` in XML.

A `#` between two characters of a name, as in `a#c`, makes no name (HRLHLHCLANU002, HRLHLHCLANU005). Such a program is refused before it runs, as earlier, now with `A#C is no name: a # can only be before a data name`. Write `a-c`. A `#` at the end, as in `01 a# PIC 9.`, is refused with `A# is no name: a # can only be before a data name`; a program with a statement which uses that name, as `DISPLAY a#`, is refused with the syntax error `Incomplete parse`.

## Example

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. NAMES.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       01 msg.
          05 #pid PIC 9(4) VALUE 12.
       01 TEXT-OF PIC X(80).
       PROCEDURE DIVISION.
           JSON GENERATE TEXT-OF FROM msg
           DISPLAY FUNCTION TRIM(TEXT-OF)
           XML GENERATE TEXT-OF FROM msg
           DISPLAY FUNCTION TRIM(TEXT-OF)
           MOVE '{"msg":{"pid":1289}}' TO TEXT-OF
           JSON PARSE TEXT-OF INTO msg
           DISPLAY #pid
           STOP RUN.
```

It shows `{"msg":{"pid":12}}`, `<msg><pid>12</pid></msg>` and `1289`.

## What to do

If the other side needs the `#` in JSON, or two items would have the same name, give the name with `NAME`. It is used as it is written:

```cobol
           JSON GENERATE TEXT-OF FROM msg NAME OF #pid IS '#pid'
           JSON PARSE TEXT-OF INTO msg NAME OF #pid IS '#pid'
```

XML has no names with `#`: give one without it there.
