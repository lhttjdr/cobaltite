# When a phrase of METHOD-ID is refused (Micro Focus)

What to write instead when Cobaltite refuses a class because of a phrase of `METHOD-ID`.

Related: [methods and INVOKE, with the evidence](../dialects/compatibility/oo-micro-focus.md#methods-and-invoke) · [when a CALL is refused](calls.md) · [all docs](../README.md)

**What Cobaltite cannot execute is refused before anything runs, by `run`, `compile` and `java`.** Change the source; only for a method with the name of a `PRIVATE` one there is [a setting](#private).

- `check` alone does not report these refusals: a source without errors in it can still be refused by the three. `check --json --for run,compile,java` reports them ([json.md](json.md#what-run-compile-and-java-refuse)).
- `ABSTRACT` and `PRIVATE` methods are checked among the sources given to the command. A superclass which is not among them is not checked, so give all classes together.

**Executed:** `ABSTRACT`, `GET PROPERTY` and `SET PROPERTY`. The program invokes the methods of a property by `GET` or `SET` and the name of the property in upper case: `INVOKE A "GETSIZE"` for `METHOD-ID. GET PROPERTY Size.`

**Accepted, as they change nothing in a correct program:** `PUBLIC`, `PRIVATE`, `PROTECTED`, `INTERNAL`, `FINAL`, `OVERRIDE`, `SYNC`, and `STATIC` in the `CLASS-OBJECT` paragraph.

- Cobaltite does not check that a program keeps to them: an `INVOKE` of a `PRIVATE` method from another class is executed.
- `SYNC` keeps other threads out of the method. A program has only one thread in Cobaltite: what starts another is refused.

## From the message to the remedy

| The message has | What to do |
| --- | --- |
| `not supported: STATIC of a method in the OBJECT paragraph …` | [Move the method](#static) to the `CLASS-OBJECT` paragraph |
| `not supported: EXTENSION of a method …` | Write the method in the class itself, or in a class extension (`CLASS-ID. … EXTEND …`), and use `SELF` for the first parameter |
| `… has a PRIVATE method of this name, and it is not known which of the two INVOKE SELF executes there …` (`UDT058`) | [Give one of the two methods another name](#private) |
| `the class … has no method …, while that of …, which it inherits, is ABSTRACT …` | Write a method of this name in the class, or `IS ABSTRACT` in its `CLASS-ID` if no object of it is made |
| `the class … has the ABSTRACT method … and is not ABSTRACT itself …` | Write `IS ABSTRACT` in the `CLASS-ID` of the class |
| `ABSTRACT of a method in the CLASS-OBJECT paragraph …`, `not supported: ABSTRACT of the method … in the class extension …` | Take the word away and write what the method does |
| `not supported: REDEFINE of a method …` | Take the word away if the method of the class of the object is to be executed whatever the object reference is described as. Otherwise give the method a name of its own |
| `not supported: ASYNC of a method …`, `not supported: ASYNC-VALUE of a method …`, `not supported: ASYNC-VOID of a method …` | Take the word away if the caller can wait until the method is finished |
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
