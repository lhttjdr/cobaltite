# When `INITIALIZE` of a group with `OCCURS DEPENDING ON` gives another result

What to know when a program gives another result after `INITIALIZE` than with an older version of Cobaltite, or is refused now.

Related: [the versions of a dialect](versions.md) · [behaviour no manual settles](../unspecified-behaviour.md) · [rule files](rule-files.md) · [all docs](../README.md)

**How many occurrences `INITIALIZE` of a group with `OCCURS DEPENDING ON` sets, and whether it is allowed, depends on the dialect and its version.** Older versions of Cobaltite always set the occurrences up to the count, and executed it with every dialect.

## Who is affected

The item after `INITIALIZE` has `OCCURS DEPENDING ON`, or an item in it has:

| Dialect | Without `ODOSLIDE` | With `ODOSLIDE` | Source |
| --- | --- | --- | --- |
| `MF` without a version, and from 7.0 on | sets all occurrences there can be | refused | HRLHLHPDF90B |
| Micro Focus from Net Express 4.0 and Server Express 4.0 SP1 to 6.0 | sets the occurrences up to the count, as `MOVE` to the group does | refused, unless you accept `URR059` | HRLHLHPDF90B, lrpdf9 |
| Micro Focus up to Net Express 3.1 and Server Express 2.2 | refused | refused | lrpdf9 |
| `IBM` | refused for a group; an occurrence, as `amount(2)`, is allowed | – | Enterprise COBOL 6.4 Language Reference, p. 351 |
| `ISO:1985` | refused | – | X3.23-1985, VI-91 |

- All other dialects do what they did.
- If the item after `DEPENDING ON` is in the group, all occurrences are set wherever it is executed, as before.
- The number of occurrences has to be one which `OCCURS` allows, also where all are set: [which these are](occurs-count.md).
- From Net Express 4.0 to 6.0 the page has a rule which forbids such an item, and another which tells how many occurrences are set. Cobaltite follows the second; the compiler may refuse the program.

## Example

The program uses two of five occurrences when it executes `INITIALIZE`, and then shows all five:

```cobol
       identification division.
       program-id. shows.
       data division.
       working-storage section.
       01 used          pic 9 value 5.
       01 amounts.
          03 amount     pic 9 occurs 1 to 5 depending on used.
       procedure division.
           move "12345" to amounts.
           move 2 to used.
           initialize amounts.
           move 5 to used.
           display amounts.
           goback.
```

| Dialect | shown |
| --- | --- |
| `MF`, `MF:VC-11.0` | `00000` |
| `MF:VC-2.3-U2`, and `MF` in older versions of Cobaltite | `00345` |

`345` is what Cobaltite leaves there. The manual does not promise it: when the count is lowered, the contents of the occurrences above it cannot be foretold (HRLHLHPDF40F).

These are refused before the run:

| Dialect | Message |
| --- | --- |
| `MF` with `$SET ODOSLIDE` before the program | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON, with ODOSLIDE (HRLHLHPDF90B)` |
| `MF:NE-3.1` with `--rules MF` | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON (ANSI X3.23-1985, VI-91, syntax rule 4, and lrpdf9 of Micro Focus)` |
| `IBM` | `INITIALIZE cannot be used for AMOUNTS, a group with an OCCURS DEPENDING ON (Enterprise COBOL, INITIALIZE statement: a variable-length item)` |
| `ISO:1985` | `INITIALIZE cannot be used for AMOUNTS, which has an OCCURS DEPENDING ON (ANSI X3.23-1985, VI-91, syntax rule 4, and lrpdf9 of Micro Focus)` |

## What to do

- Set the occurrences one by one: `perform varying i from 1 by 1 until i > used`, and in it `move 0 to amount(i)`. No dialect refuses this. It leaves what is above the count as it is in Cobaltite; do not rely on that in the compiler.
- To clear all occurrences, set the count to its greatest value before the loop.
- If your compiler is older than 7.0, name its version, as `--dialect MF:VC-2.3-U2`, or with `dialect` in `cobaltite.toml`.
- With `ODOSLIDE` and a version from Net Express 4.0 to 6.0, `--unspecified URR059=unguaranteed` accepts it with a warning: the occurrences up to the count are set.
- To have the older result without a change of the programs, name a rule file with `--rules`, or with `rules` in `cobaltite.toml`. For `IBM` and `ISO:1985` write `IBM` or `ISO1985` after `extends`. With `ODOSLIDE` it needs `--unspecified URR059=unguaranteed` too.

`initialize.toml`:

```toml
format = 1
name = "INITIALIZE as before"
extends = ["MF"]

[run]
initialize-depending = "as-receiver"
```
