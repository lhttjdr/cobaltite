## Spaces at the end of a file name in Java

**`ASSIGN TO "o.dat "` opens `o.dat` in Java, as with `run` and compiled programs: spaces and `X"00"` at the end of the name do not count.** An earlier Java translation took them as a part of the name.

Affected are translated programs of every dialect with such a literal in `ASSIGN` or `VALUE OF FILE-ID`. A name in a data item had no such difference.

| Literal | An earlier Cobaltite | Now |
| --- | --- | --- |
| `"o.dat "` | The file `o.dat ` with a space | `o.dat` |
| `Z"o.dat"`, `"o.dat" & X"00"` | Status 30 at `OPEN` | `o.dat` |
| Micro Focus: `"stdout "` | A file of that name | The standard output |
| `"myf "` with the variable `DD_myf` | The file `myf ` | The file which the variable names |
| Only spaces | A file whose name is spaces | The run stops: `its name is only spaces`; GnuCOBOL: status 31 |

The files which the older translation wrote still have the space in their names. After you translate again, `OPEN INPUT` gives status 35, or opens another file `o.dat` which is there. Rename them once:

```sh
mv -n 'o.dat ' o.dat
```

`-n` keeps an `o.dat` which is there. If `o.dat ` is still in the folder afterwards, there are two files: look which one has the data your programs need, and move the other one away first.

Two programs with one EXTERNAL file have to write its name alike: `"o.dat"` in one and `"o.dat "` in the other are refused.
