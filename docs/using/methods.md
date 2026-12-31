# When a phrase of METHOD-ID is refused (Micro Focus)

What to write instead when Cobaltite refuses a class because of a phrase of `METHOD-ID`, or because it has an [`OPERATOR-ID`](#operator-id).

Related: [methods and INVOKE, with the evidence](../dialects/compatibility/oo-micro-focus.md#methods-and-invoke) · [when a CALL is refused](calls.md) · [all docs](../README.md)

**What Cobaltite cannot execute is refused before anything runs, by `run`, `compile` and `java`.** Change the source; only for a method with the name of a `PRIVATE` one there is [a setting](#private).

- `check` alone does not report these refusals: a source without errors in it can still be refused by the three. `check --json --for run,compile,java` reports them ([json.md](json.md#what-run-compile-and-java-refuse)).
- `ABSTRACT` and `PRIVATE` methods are checked among the sources given to the command. A superclass which is not among them is not checked, so give all classes together.

**Executed:** `ABSTRACT`, `GET PROPERTY` and `SET PROPERTY`. The program invokes the methods of a property by `GET` or `SET` and the name of the property in upper case: `INVOKE A "GETSIZE"` for `METHOD-ID. GET PROPERTY Size.`

**Accepted, as they change nothing in a correct program:** `PUBLIC`, `PRIVATE`, `PROTECTED`, `INTERNAL`, `FINAL`, `OVERRIDE`, `SYNC`, and `STATIC` in the `CLASS-OBJECT` paragraph.

- Cobaltite does not check that a program keeps to them: an `INVOKE` of a `PRIVATE` method from another class is executed.
- `SYNC` keeps other threads out of the method. A program has only one thread in Cobaltite: what starts another is refused ([threads](../dialects/compatibility/execution.md#pointers)).
- A `THREAD-LOCAL-STORAGE SECTION` in a method is valid (HRLHLHPDF304), but not yet executed: the program is refused before the run with `not supported: V, as it does not have storage of its own, nor is it a parameter`. In a program the section is executed as `WORKING-STORAGE`.

## From the message to the remedy

| The message has | What to do |
| --- | --- |
| `not supported: STATIC of a method in the OBJECT paragraph …` | [Move the method](#static) to the `CLASS-OBJECT` paragraph |
| `not supported: STATIC of … in …: no page tells whether there is then one item for all` (`UDT065`) | [Take the word away, or move the item](#static-on-an-item) |
| `not supported: EXTENSION of a method …` | Write the method in the class itself, or in a class extension (`CLASS-ID. … EXTEND …`), and use `SELF` for the first parameter |
| `… has a PRIVATE method of this name, and it is not known which of the two INVOKE SELF executes there …` (`UDT058`) | [Give one of the two methods another name](#private) |
| `the class … has no method …, while that of …, which it inherits, is ABSTRACT …` | Write a method of this name in the class, or `IS ABSTRACT` in its `CLASS-ID` if no object of it is made |
| `the class … has the ABSTRACT method … and is not ABSTRACT itself …` | Write `IS ABSTRACT` in the `CLASS-ID` of the class |
| `ABSTRACT of a method in the CLASS-OBJECT paragraph …`, `not supported: ABSTRACT of the method … in the class extension …` | Take the word away and write what the method does |
| `not supported: REDEFINE of a method …` | Take the word away if the method of the class of the object is to be executed whatever the object reference is described as. Otherwise give the method a name of its own |
| `not supported: ASYNC of a method …`, `not supported: ASYNC-VALUE of a method …`, `not supported: ASYNC-VOID of a method …` | Take the word away if the caller can wait until the method is finished |
| `not supported: OPERATOR-ID …, as only managed COBOL has operators …` | [Take the operator away, or write a method](#operator-id) |
| `a method with GET PROPERTY has no USING and has RETURNING …` | Write `PROCEDURE DIVISION RETURNING …` with the item which has the value |
| `a method with SET PROPERTY has one parameter after USING and no RETURNING …` | Write `PROCEDURE DIVISION USING …` with one item, which gets the value |

## PRIVATE

A subclass has a method with the name of a `PRIVATE` one of its superclass. No page of Micro Focus tells which of the two `INVOKE SELF` in the superclass executes for an object of the subclass, so this is refused by default ([UDT058](../unspecified-behaviour.md#registered-points)).

- If the method of the superclass is meant: give the method of the subclass another name.
- If the method of the subclass is meant: write `PROTECTED` in place of `PRIVATE`.
- To have the method of the subclass executed without changing the source, with a warning and without a guarantee that Micro Focus does the same:

```sh
cobaltite run --dialect MF --unspecified UDT058=unguaranteed PROG.cbl
```

In a project, `cobaltite.toml` has it:

```toml
[unspecified]
rules = { UDT058 = "unguaranteed" }
```

## STATIC

A method with `STATIC` is one of the class, not of its objects. This class is refused:

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
OBJECT.
METHOD-ID. "rate" STATIC.
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION RETURNING L.
    MOVE 3 TO L
    EXIT METHOD.
END METHOD "rate".
END OBJECT.
END CLASS Account.
```

This one runs, with `INVOKE Account "rate" RETURNING …`:

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
CLASS-OBJECT.
METHOD-ID. "rate".
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION RETURNING L.
    MOVE 3 TO L
    EXIT METHOD.
END METHOD "rate".
END CLASS-OBJECT.
END CLASS Account.
```

## STATIC on an item

`STATIC` on an item is refused by default where each object or each call has a copy of its own ([UDT065](../unspecified-behaviour.md#registered-points)): no page of Micro Focus tells whether all then share one item. Older versions of Cobaltite ran such a program as if the word were not there, without telling it.

**Who is affected:** programs with `STATIC` on an item in one of these places. `run`, `compile` and `java` refuse them; `check` alone says nothing.

| The item is in | Message |
| --- | --- |
| the `OBJECT-STORAGE SECTION` of `OBJECT`, or its `WORKING-STORAGE` with `OOCTRL(+W)` | `not supported: STATIC of N in the OBJECT paragraph, where each object has a copy of its own …` |
| the `LOCAL-STORAGE SECTION` of a program or method, or the `WORKING-STORAGE` of a method with `OOCTRL(+W)` | `not supported: STATIC of N in local storage, of which each call has a copy of its own …` |
| the `WORKING-STORAGE` of a program with `INITIAL`, or of one contained in it | `not supported: STATIC of N in a program with INITIAL, whose items each call finds in their initial state …` |

**What to do:**

- Each object or call is to have its own item: take `STATIC` away. The program does what it did before.
- All objects are to share one: move the item to the `WORKING-STORAGE SECTION` directly below `CLASS-CONTROL`, where `STATIC` is allowed.
- All calls are to share one: move the item to the `WORKING-STORAGE SECTION` of a program without `INITIAL`.
- To run it as before without changing the source, with a warning and without a guarantee that Micro Focus does the same:

```sh
cobaltite run --dialect MF --unspecified UDT065=unguaranteed PROG.cbl
```

## An item named by its class

In a method of the class `C`, `C::N`, `TYPE C::N` and `N OF C` are the `STATIC` item `N` of `C`, or its constant of level 78 (HRLHLHCLANU911, GUID-CF8F85BD), also with a subscript, `C::T(2)`. `SELF::N` is the item `N` of the object, also as a literal, `SELF::"N"` (GUID-C5989ABA). An item of the method with the same name is another one.

| | Older versions | Now |
| --- | --- | --- |
| `run`, `compile`, `java` | refused: `not supported: N here`, `not supported: TYPE C::N`, `not supported: SELF::N` | runs, if `C` is in `CLASS-CONTROL`; else `C is not a class in the CLASS-CONTROL paragraph` |
| `check`, if `C` is not in `CLASS-CONTROL` | `N OF C is not defined` | nothing |
| `check`, if `N` has no `STATIC` | `N OF C is not defined`, only without `C` in `CLASS-CONTROL` | the same, but nothing in a class with `INHERITS`, which can have inherited it: write `N` or `SELF::N` |

**What to do:**

- Name `C` in the `CLASS-CONTROL` paragraph of the class itself, as in the example: `check` does not ask for it, but `run`, `compile` and `java` do.
- Write a condition-name (level 88) and an item with a reference modifier, `N(2:3)`, without `C::` and `SELF::`: no page has these forms after the name of a class or `SELF`, and they are refused. So is a literal after the name of a class, `C::"N"`: write `C::N`.
- An item of another class, `D::N`, is not executed yet. It is refused with `N, which belongs to another program` where `D` lets it be used (`PUBLIC`, `INTERNAL`, or `PROTECTED` in a class which inherits). Otherwise the message is `not supported: N here`, or `not supported: TYPE D::N`. Use a method of `D` which gives it.
- Where the class has a method or property `N` too, `C::N` is that one, and is refused: write `N` for the item.
- Write `N` for an item of the `CLASS-OBJECT` or `OBJECT` paragraph. `C::N` is refused for it, as a class which inherits, or each object, has its own.

This class gives 35 (3 of the class, not 9 of the method):

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
WORKING-STORAGE SECTION.
01 N PIC 9 VALUE 3 STATIC.
78 M VALUE 5.
CLASS-OBJECT.
METHOD-ID. "rate".
LOCAL-STORAGE SECTION.
01 N PIC 9 VALUE 9.
LINKAGE SECTION.
01 L PIC 9(4).
PROCEDURE DIVISION RETURNING L.
    COMPUTE L = Account::N * 10 + Account::M
    EXIT METHOD.
END METHOD "rate".
END CLASS-OBJECT.
END CLASS Account.
```

## OPERATOR-ID

An operator, `OPERATOR-ID +`, is a part of managed COBOL (HRLHLHPDFX11), which Cobaltite does not execute. A class with one is refused as a whole.

**Who is affected:** a class for native code, with `CLASS-CONTROL`, in which an `OPERATOR-ID` stands. Older versions ran it as if the operator were not there, without telling it.

| | Older versions | Now |
| --- | --- | --- |
| `run`, `compile`, `java` | run, the operator is ignored | refused: `not supported: OPERATOR-ID +, as only managed COBOL has operators …` |
| `check` | `A is not defined` for an operand described in the header | nothing: the operands are known in the operator |

**What to do:** if nothing in the program needs the operator, take it away: the program does what it did before. If something does, write a method and invoke it.

This class is refused:

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
CLASS-OBJECT.
METHOD-ID. "sum".
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 C PIC 9(4).
PROCEDURE DIVISION USING A B RETURNING C.
    ADD A B GIVING C
    EXIT METHOD.
END METHOD "sum".
END CLASS-OBJECT.
OPERATOR-ID + .
LINKAGE SECTION.
01 A OBJECT REFERENCE.
01 B OBJECT REFERENCE.
01 C OBJECT REFERENCE.
PROCEDURE DIVISION USING A B RETURNING C.
    SET C TO A.
END OPERATOR.
END CLASS Account.
```

This one shows `0035` with `INVOKE Account "sum" USING M K RETURNING R` for 20 and 15. Give the result an item of its own: with `RETURNING M`, A and C are one storage, and the `ADD` [stops the program](overlapping-operands.md).

```cobol
CLASS-ID. Account INHERITS FROM Base.
OBJECT SECTION.
CLASS-CONTROL.
    Account IS CLASS "account"
    Base IS CLASS "base".
CLASS-OBJECT.
METHOD-ID. "sum".
LINKAGE SECTION.
01 A PIC 9(4).
01 B PIC 9(4).
01 C PIC 9(4).
PROCEDURE DIVISION USING A B RETURNING C.
    ADD A B GIVING C
    EXIT METHOD.
END METHOD "sum".
END CLASS-OBJECT.
END CLASS Account.
```
