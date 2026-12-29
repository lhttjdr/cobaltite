# The `PROCEDURE DIVISION` of a class (Micro Focus)

What to know when a class whose own `PROCEDURE DIVISION` has statements runs, or gives another result, where an older version of Cobaltite did not.

Related: [initialization of a class, with the evidence](../dialects/compatibility/oo-micro-focus.md#initialization-of-a-class) · [`WITH DATA`](with-data.md) · [all docs](../README.md)

**These statements initialize the class, and they use the data of the class object as a class method does** (11.4.2 of "OO Programming with Object COBOL"): its own in the `OBJECT-STORAGE SECTION` of `CLASS-OBJECT`, or of the class body, and what it inherits `WITH DATA`. `SELF` is the class object there.

This holds for a class with a `CLASS-OBJECT` paragraph, or with class data or class methods in the class body.

| In the program | Older versions | Now |
| --- | --- | --- |
| the statements name data of the class object, its own or inherited | refused by `run`, `compile` and `java`: `CLASS-LIMIT is not defined`; `check` told the same | runs |
| the statements have `SELF`, as `INVOKE SELF "reset"` | refused: `SELF is only in an instance method, the object it was invoked on` | the class object |
| an item of the class, as in its `WORKING-STORAGE`, and one of the class object have the same name | the statements use that of the class | the same: the statements are the class's own, and a name is first that of the source element which has the statement ("Scope of Names", HRLHLHCLANU007). A class method uses that of the class object |
| `SELF` or data of the class object, in a class with a `REPORT`, `SCREEN` or `COMMUNICATION SECTION` | refused: `MADE is not defined` | refused, not yet: `not supported: MADE of the class object in the PROCEDURE DIVISION of a class with a REPORT SECTION, not yet` |
| a method names an item in the `LOCAL-STORAGE` of a class without a `CLASS-OBJECT` paragraph (`OOCTRL(-N)`) | it could | refused as not defined: only these statements can use it, "not from any methods" (17.4 "Class-body", format 2, HRLHLHOOXT04) |
| the same in a class with `CLASS-OBJECT` (`OOCTRL(+N)`) | runs | the same: all methods can use it, and it keeps its values (format 1) |
| neither `SELF` nor data of the class object is used | runs | the same, with the files of the class, `SORT` and `LINAGE-COUNTER` |

**What to do:** where the same name is in both and the statements mean that of the class object, give one of the items another name. In a class with a `REPORT`, `SCREEN` or `COMMUNICATION SECTION`, set the data of the class object in a class method. Where a method uses `LOCAL-STORAGE` of a class without `CLASS-OBJECT`, move the item to the `WORKING-STORAGE` of the class.

**In the graph of `analyze` and the coverage of `run`** these statements are in `ACCOUNT/CLASS-OBJECT/INITIALIZATION` if they use `SELF` or data of the class object, or if a class without a `CLASS-OBJECT` paragraph has a `LOCAL-STORAGE SECTION`; in older versions they were in `ACCOUNT`, where all others still are.

## Example

The program displays `5`. Older versions refused the class: `CLASS-LIMIT is not defined`.

```cobol
PROGRAM-ID. Shop.
ENVIRONMENT DIVISION.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account".
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N PIC 9.
PROCEDURE DIVISION.
    INVOKE Account "limit" RETURNING N
    DISPLAY N
    STOP RUN.
END PROGRAM Shop.
```

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
WORKING-STORAGE SECTION.
01 Start-Value PIC 9 VALUE 5.
PROCEDURE DIVISION.
    MOVE Start-Value TO Class-Limit
    EXIT PROGRAM.
CLASS-OBJECT.
OBJECT-STORAGE SECTION.
01 Class-Limit PIC 9 VALUE 0.
METHOD-ID. "limit".
LINKAGE SECTION.
01 L PIC 9.
PROCEDURE DIVISION RETURNING L.
    MOVE Class-Limit TO L
    EXIT METHOD.
END METHOD "limit".
END CLASS-OBJECT.
OBJECT.
END OBJECT.
END CLASS Account.
```
