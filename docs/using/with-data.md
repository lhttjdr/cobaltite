# `WITH DATA` and names of classes with digits (Micro Focus)

What to know when a class with `WITH DATA` gives another result, or runs at all, where an older version of Cobaltite did not.

Related: [when a phrase of METHOD-ID is refused](methods.md) · [the JSON of `check`](json.md) · [all docs](../README.md)

**A class gets the data of the class whose whole name follows `INHERITS FROM` or `EXTEND` (HRLHLHOOXT02, HRLHLHOOXT03).** Older versions read only the part of a name before its first digit: `ACC2` as `ACC`.

| Names of the classes | Older versions | Now |
| --- | --- | --- |
| another class in `CLASS-CONTROL` begins the same and comes first, as `ACC1` before `ACC2` | `run` and `compile` could take the data of `ACC1`, without a message | the data of `ACC2` |
| the class itself begins the same, as `DFL504 INHERITS FROM DFL512 WITH DATA` | refused: `WITH DATA of DFL with DFL, whose source does not come before it`; `check` warned that the class is in the same source | runs; `check` tells nothing |
| no digit in the names | right | the same |

**What to do:** nothing in the source. If a class with `WITH DATA` has a digit in its name or in that of its parent, compare the results of its programs with those of the older version: those of the older one may be wrong.

**`java` takes the data as `run` does:** from the class in a source before that of the class with `WITH DATA`. Older versions told `N is not defined` for an item `N` of it, whatever the names of the classes. Give the sources in the same order as to `run`; for a class which comes too late both say `whose source does not come before it`. Not yet in Java: a group, a table or a redefinition which the class gets so. The translation stops before anything is written, with `not supported in Java: G, a group, table or redefinition which a class inherits WITH DATA`: use `run` or `compile` for such a class.

**`check` of CICS programs:** a name such as `EIBCALEN2` is no longer taken for `EIBCALEN`. So a program which uses `DFHCOMMAREA` and only looks at such a name now gets `SUB uses DFHCOMMAREA, but gets no COMMAREA`, at an `EXEC CICS LINK` to it (`SUB`) without `COMMAREA`.

## Example

`INVOKE A "show"` of an object of `SAV3` displays `2`. Older versions displayed `1`, the value of `ACC1`.

```cobol
CLASS-ID. ACC1 DATA IS PROTECTED INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    ACC1 IS CLASS "one"
    Base IS CLASS "base".
OBJECT.
OBJECT-STORAGE SECTION.
01 N PIC 9 VALUE 1.
END OBJECT.
END CLASS ACC1.
```

```cobol
CLASS-ID. ACC2 DATA IS PROTECTED INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    ACC2 IS CLASS "two"
    Base IS CLASS "base".
OBJECT.
OBJECT-STORAGE SECTION.
01 N PIC 9 VALUE 2.
END OBJECT.
END CLASS ACC2.
```

```cobol
CLASS-ID. SAV3 INHERITS FROM ACC2 WITH DATA.
OBJECT SECTION.
CLASS-CONTROL.
    SAV3 IS CLASS "sav"
    ACC1 IS CLASS "one"
    ACC2 IS CLASS "two".
OBJECT.
METHOD-ID. "show".
PROCEDURE DIVISION.
    DISPLAY N
    EXIT METHOD.
END METHOD "show".
END OBJECT.
END CLASS SAV3.
```
