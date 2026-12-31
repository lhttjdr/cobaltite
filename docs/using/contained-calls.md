# Calls of contained programs in the lists of a project

Which program `cobaltite export` and `cobaltite find` give for a `CALL` when a program is contained in another one, and what to change in a tool which reads their CSV.

Related: [the columns of the tables](../dialects/compatibility/README.md#exporting-a-project-and-finding-in-it) · [which program a CALL finds](program-names.md) · [files written over](written-files.md) · [all docs](../README.md)

**The lists give for each `CALL` the program which `cobaltite run` finds: a contained program is reached only from its own file, by the scope of its name** (HRLHLHCLANU008, HRLHLHPDF804). You are affected if a source of the project has a program in another one, or if a tool of yours reads `calls.csv`, `call-graph.csv` or what `find` prints.

## What changes for you

| You have | Earlier versions | Now | What to do |
| --- | --- | --- | --- |
| A tool which reads `calls.csv`, `call-graph.csv` or the output of `find callers`, `find callees` or `find unresolved` | 9 columns, in `call-graph.csv` 4 | two more behind them: `within` and `caller within` | Nothing if it takes the columns by name, or the old ones by their place. If it asks for a fixed number of columns, add two |
| A tool which reads the output of `find path` | 4 columns | one more behind them: `within` | The same, with one |
| A `CALL` of a program contained in the same program | `found` was empty, and the call was in `external.csv` | `found` has the file, and the call is not in `external.csv` | Nothing |
| The same, and another file has a separate program of the name | `found` had the file of the separate one | `found` has the file with the `CALL` | Nothing |
| A `CALL` of a name which only a program contained elsewhere has | `find path` went on through that program | it reaches none, so no chain leads through it; `find path` can end with exit status 1 | Give the program a file of its own if the call is meant for it |
| A `CALL` from outside of an `ENTRY` in a contained program | `found` had the file of the `ENTRY` | `found` is empty and the call is in `external.csv`: an `ENTRY` is reached only where its program is. `cobaltite run` refuses such a source (HRLHLHPDF902) | Move the `ENTRY` to a program which is not in another one |
| Several programs of one name in others | one row in `call-graph.csv` | a row for each of them | Add up `calls` of the rows with the same `caller` and `callee` for the old numbers |
| A program whose literal in `PROGRAM-ID` has a space at its end, as `"Inner "` | `found` was empty for `CALL "INNER"`; `check` told nothing of the arguments, and the graph of `analyze` had no edge | `found` has the file, as `cobaltite run` finds the program; `check` compares the arguments, and the graph has the edge | Correct the arguments if `check` tells of them |
| A folder which an earlier version wrote with `export -o` | – | the tables are written over | Nothing |
| A folder which this version wrote | – | an earlier version refuses it: `this file is not from cobaltite, or was changed since` | Give the earlier version another folder |
| A project in the desktop application or the language server | go to definition could end in a contained program which the `CALL` does not reach; a run in the desktop application could lack the file of a separate program if a contained one had its name | both follow the scope of the name | Nothing |

## An example

`MAIN.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MAIN.
       PROCEDURE DIVISION.
           CALL 'OUTER'.
           CALL 'INNER'.
           STOP RUN.
```

`OUTER.cbl`:

```cobol
       IDENTIFICATION DIVISION.
       PROGRAM-ID. OUTER.
       PROCEDURE DIVISION.
           CALL 'INNER'.
           GOBACK.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. INNER.
       PROCEDURE DIVISION.
           DISPLAY 'INNER'.
           GOBACK.
       END PROGRAM INNER.
       END PROGRAM OUTER.
```

```
cobaltite find callers INNER --project .
```

```
file,line,caller,callee,kind,name,found,unknown,known,within,caller within
MAIN.cbl,5,MAIN,INNER,static,'INNER',,,yes,,
OUTER.cbl,4,OUTER,INNER,static,'INNER',OUTER.cbl,,yes,OUTER,
```

- **`within`** names the program around the one which is called, `OUTER`, or `OUTER/MID` two levels down. It is empty for a program which is not in another one, and where none is reached.
- **`caller within`** names in the same way what is around the caller. For a method it is the class.
- **The call of `MAIN` reaches no program.** `found` is empty and the call is in `external.csv`, as for a program which is not in the project. `known` is `yes`, as the name is known. `cobaltite run` stops there with `there is no program "INNER"`.

## Asking for one of several programs

**`OUTER/INNER` is the `INNER` directly in `OUTER`; `INNER` alone is each program of that name.** This holds for `find callers`, `find callees`, `find path` and `find copybooks`.

- **All programs around it are needed.** An `INNER` in `MID` in `OUTER` is `OUTER/MID/INNER`. For `OUTER/INNER` or `MID/INNER` only the first row is printed, with exit status 0.
- **The name after `AS` counts**, as in a `CALL`: for `PROGRAM-ID. OUTER AS "XX"` it is `XX/INNER`, and for `OUTER/INNER` only the first row is printed. For a method it is the class alone, `CLS/M`, so a method of the class object and one of its instances with the same name are not told apart. The ids of the graph of `analyze` are others.
- `A/B` is also a program whose own name is that, as with `PROGRAM-ID. "A/B"`.

```
cobaltite find path MAIN OUTER/INNER --project .
```

```
step,program,file,line,within
1,MAIN,MAIN.cbl,4,
2,OUTER,OUTER.cbl,4,
3,INNER,,,OUTER
```

Without the `CALL` of `OUTER` in `MAIN` there is no chain, and the exit status is 1:

```
No calls which are known lead from MAIN to INNER.
```

## What the lists do not tell

- **GnuCOBOL finds a contained program only in the letters in which it is written.** For `CALL 'inner'` of a program `INNER` in the same program, `found` has the file although `run` finds none. Not yet: the names are compared in capitals.
- **With `CASE` of Micro Focus,** also where it is [the default on UNIX](program-names.md#the-default-on-unix), the letters of a program which is not in another one are not looked at either: `found` has the file of `"SUB"` for `CALL "sub"`. Not yet, for the same reason. `cobaltite check` and `analyze` look at them.
- **Two files which both have an `OUTER` with an `INNER` in it** both have `OUTER/INNER`. `call-graph.csv` has no file, so their rows are one, with the calls of both. `find callers OUTER/INNER` and `find callees OUTER/INNER` give the calls of both; `file` and `found` tell them apart.
- **An `ENTRY`** can be the end of a chain of `find path`, but no chain goes on through it: its calls are those of its program.
- **A class, a function and a call prototype of Micro Focus** are told as programs: for a `CALL` of the name `found` has their file, and the call is not in `external.csv`, although `run` finds no program, and refuses the `CALL` of a function (`UCA079`). Not yet: the index does not tell them from a program.
- `find table`, and the column `programs` of the lists of copybooks, have the name of a program without what is around it.
