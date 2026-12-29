# Statements of vendor examples for Micro Focus

`EXHIBIT`, `EXIT PROGRAM RETURNING` a pointer, `EXIT PROGRAM RETURNING` a short alphanumeric item, `ASSIGN TO DISK FROM`, a currency string which is not ASCII, and `JSON PARSE WITH DETAIL`: forms which programs in the manuals of Micro Focus use. Cases: [cases/mf-statements.tsv](cases/mf-statements.tsv).

## Purpose and limits

- For Micro Focus only. `EXHIBIT` of GnuCOBOL and `WITH DETAIL` of IBM stay refused.
- What `GIVING` and `RETURNING` do in general: [giving.md](giving.md). `ASSIGN TO DISK` without a name is in [files.md](files.md).

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `Cobol.kg`: `exhibitStatement`, `diskClause` | Reads every form of `EXHIBIT`; behind `DISK FROM` only a name without qualifiers, which has to change | all |
| `crates/cobaltite-ir/src/statements.rs` | Lowers `EXHIBIT` to the operations of `DISPLAY` | run, compiled, Java |
| `crates/cobaltite-semantics/src/assigned.rs`: `device` | Leaves out `DISK FROM` | run, compiled, Java, check, graph |
| `crates/cobaltite-semantics/src/picture.rs`, `crates/cobaltite-runtime/src/edit.rs` | The size of an edited item, and editing with a currency string | run, compiled, Java |
| `crates/cobaltite-ir/src/markup.rs`: `parse_json`; `crates/cobaltite-description/src/markup.rs`: `Reason` | The line of the statement and the decision at `UXJ030`; the messages of `WITH DETAIL` | run, compiled |
| `crates/cobaltite-java/src/CobolMarkup.java`: `Reason` | The same messages | Java |

## Data and states

- `EXHIBIT CHANGED` keeps, for each statement and each identifier, what was shown last. The run unit has it, not the program, so that the statement knows after a `CANCEL` that it was executed before.
- `WITH DETAIL` keeps, while the statement runs, a reason for each code: the code, the name in the text and the way to its value. The offset is found from the way when the message is written.
- The other forms keep nothing.

## Steps

`EXHIBIT`:

1. Before the run: the operands are checked as those of `DISPLAY`, the literals by the rules of the page, and the names are made. Nothing of the statement is left for the run to refuse but a wrong subscript.
2. The line is put together from left to right, one space between two operands.
3. `CHANGED`: an identifier is compared with what is kept, and then kept anew. At the first execution each counts as changed (GC26-3857-3, p. 403). One that has not changed is as many spaces as its value has bytes; with `NAMED` it is left out with its name.
4. The line is shown as by one `DISPLAY`.

`ASSIGN TO DISK FROM`: at each `OPEN` the value of the item is the name, as with `ASSIGN DYNAMIC`; if it is all spaces, the name after `SELECT`.

The currency string is put in by its bytes in the encoding of the source. `JSON GENERATE` converts them to UTF-8.

`JSON PARSE WITH DETAIL`:

1. The statement runs as without the phrase, and collects the reasons: those of `JSON-STATUS` in the order of the text, an item without a name behind the members of its object, and that of `JSON-CODE` last.
2. No reason: nothing more happens.
3. With a reason the run ends at the default level, before the special registers are set. At `unguaranteed` each reason is a line on the error output.

## Decisions

- **`EXHIBIT` is lowered to `DISPLAY`**, not an operation of its own: the three ways then have one form of the values. The page calls the statement a display (HRLHLHPDF906).
- **All qualifiers for a name which the statement qualifies**: the picture of the tutorial shows `TOWN OF POSTALADDRESS OF COBOL-STRUCTURE` for `TOWN OF COBOL-STRUCTURE` (urd1742952287901).
- **`JSON-CODE` can be an operand**, against the sentence that only `TALLY` and `RETURN-CODE` can: the program of the newer tutorial has it (omh1742952288002).
- **The texts of the tables of codes are the messages of `WITH DETAIL`**: "JSON PARSE on line <line-num>, …" (XFDxownIyb4srCaYz71Jpw, fuBtLnZ~pzGPW_x~V7aQ5g) has what only a message can tell, the line, the name and the offset. The page of the statement speaks of run-time messages for the same cases (AseJ0ppO6JrB4gBS5rE5FA).
- **IBM's guide of OS/VS COBOL counts for `EXHIBIT` where the page is silent**: the first execution, and the columns of an item which has not changed (GC26-3857-3, p. 402 to 405; [evidence](../docs/evidence/micro-focus.md#mf-exhibit)). The statement comes from there.
- **An alphanumeric item up to the size of the system area is given back** by `EXIT PROGRAM` and `GOBACK` `RETURNING` to an item of the same type and size: the page asks for as many positions "as is required to hold the return value" (HRLHLHPDF907), and the example HRLHLHEXAM03 does it. Two different sizes are refused, except an integer, of which the item takes the first bytes.
- **An offset counts bytes from 1**, as reference modification does; no page tells it (`UXJ030`).

## Refusals

What no page settles is a registered point, refused at the default level, before the run where nothing else is said. Only `UXJ030` is registered yet, as only `WITH DETAIL` is executed yet:

| What | Level that accepts it | Case |
| --- | --- | --- |
| The name of an item in a group which the statement does not qualify | `unguaranteed`: all its groups | MFS-005, 078, 079 |
| The name of a subscripted item, and of a part of an item | none | MFS-006, 007, 080 |
| `EXHIBIT CHANGED` after a `CANCEL` of its program, or in an `INITIAL` program: at the second execution | `unguaranteed`: the values are kept | MFS-081 to 083 |
| Places which need the length of an item whose currency string has a character of several bytes | none | MFS-062 |
| A currency sign of several bytes without `PICTURE SYMBOL` | none | MFS-121 |
| An `EXTERNAL` file whose programs have other items after `DISK FROM`; `DISK FROM` with `VALUE OF FILE-ID` | none | MFS-113, 114 |
| `RETURN-CODE` after a short alphanumeric item | none | MFS-106 |
| The messages of `WITH DETAIL` (`UXJ030`): at the statement, if one is due | `unguaranteed`: the error output | MFS-071 to 074, 130 to 140 |

Refused without a point: literals which the page forbids, `UPON`, positions and `ERASE` of `MS`, `EXHIBIT` with `OUTDD`.

## Known limits

- Of these statements only `JSON PARSE WITH DETAIL` is executed yet. `EXHIBIT`, `DISK FROM`, a currency string which is not ASCII and `RETURNING` of a short alphanumeric item are refused, before the run or at the `CALL`.
- `CBL_ALLOC_MEM` is not there, so the example HRLHLHEXAM04 does not run as it is written.
- Java does not have records of the `LINKAGE SECTION` which are not parameters and get an address, and no currency string of `PICTURE SYMBOL`.
