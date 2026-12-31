# Statements of vendor examples for Micro Focus

`EXHIBIT`, `EXIT PROGRAM RETURNING` a pointer, `EXIT PROGRAM RETURNING` a short alphanumeric item, `ASSIGN TO DISK FROM`, a currency string which is not ASCII, and `JSON PARSE WITH DETAIL`: forms which programs in the manuals of Micro Focus use. Cases: [cases/mf-statements.tsv](cases/mf-statements.tsv).

## Purpose and limits

- For Micro Focus only. `EXHIBIT` of GnuCOBOL and `WITH DETAIL` of IBM stay refused.
- What `GIVING` and `RETURNING` do in general: [giving.md](giving.md). `ASSIGN TO DISK` without a name is in [files.md](files.md).

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `Cobol.kg`: `exhibitStatement`, `diskClause` | Reads every form of `EXHIBIT`, and behind `DISK FROM` a name with its qualifiers | all |
| `crates/cobaltite-ir/src/exhibit.rs` | Lowers `EXHIBIT` to the operations of `DISPLAY` | run, compiled, Java (not `CHANGED`) |
| `crates/cobaltite-semantics/src/assigned.rs`: `AssignedTo::DiskFrom` | The item of `DISK FROM` | run, compiled, Java, check, graph |
| `crates/cobaltite-ir/src/files.rs`: `name_if_blank`; `crates/cobaltite-runtime/src/outside.rs`: `named_or`; `Cobol.java`: `namedOr` | The name after `SELECT` while the item is all spaces | run, compiled, Java |
| `crates/cobaltite-ir/src/calls.rs`: `refused_given`, `refused_return_code` | What an item after `RETURNING` of a `CALL` can get, and when `RETURN-CODE` cannot | run, compiled, Java |
| `crates/cobaltite-semantics/src/picture.rs`, `crates/cobaltite-runtime/src/edit.rs` | The size of an edited item, and editing with the bytes of a currency string | run, compiled, Java |
| `crates/cobaltite-ir/src/currency.rs` | The editing of a picture with a currency string; refuses the places which need the length of a wide one | run, compiled, Java |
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

`ASSIGN TO DISK FROM`: at each `OPEN` the value of the item is the name, as with `ASSIGN DYNAMIC`, whatever the directive `ASSIGN` says; if it is all spaces, the name after `SELECT`.

The currency string is put in by its bytes in the encoding of the source. `JSON GENERATE` and `XML GENERATE` of the item end the run, as of all characters beyond ASCII (`UXJ025`).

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

What no page settles is a registered point, refused at the default level, before the run where nothing else is said:

| What | Level that accepts it | Case |
| --- | --- | --- |
| `URR065`: the name of an item in a group which the statement does not qualify | `unguaranteed`: all its groups | MFS-005, 078, 079 |
| `URR066`: the name of a subscripted item, and of a part of an item | none | MFS-006, 007, 080 |
| `URR067`: `EXHIBIT CHANGED` after a `CANCEL` of its program, or in an `INITIAL` program: at the second execution | `unguaranteed`: the values are kept | MFS-081 to 083 |
| `UDT066`: places which need the length of an item whose currency string has a character of several bytes | `unguaranteed`: its bytes | MFS-062, 144, 145 |
| `UDT067`: a currency sign of several bytes without `PICTURE SYMBOL`: its item has no length in the analysis either | none | MFS-121, 143 |
| `UCA050`: `RETURN-CODE` after a short alphanumeric item, when the program comes back | none | MFS-106 |
| The messages of `WITH DETAIL` (`UXJ030`): at the statement, if one is due | `unguaranteed`: the error output | MFS-071 to 074, 130 to 140 |

Refused without a point: literals which the page forbids, `UPON`, positions and `ERASE` of `MS`; `DISK FROM` with `VALUE OF FILE-ID` (HRLHLHPDF40S), for a sort file, and for an `EXTERNAL` file with other items or items which are not `EXTERNAL` (HRLHLHPDF209); another item in a second program is refused when that program is called.

## Known limits

- `EXHIBIT CHANGED` compares as a relation condition of texts does. Under an alphabet with `ALSO`, a change between two characters of the same rank is not seen.
- `EXHIBIT CHANGED` is not in Java yet, nor of an item whose length changes or of bits. `EXHIBIT` with `UPON`, a position or `ERASE` of `MS`, and `EXHIBIT` of the register `TALLY`, are not there yet.
- A part of an item after `GOBACK` and `EXIT PROGRAM` needs the size of the system area.
- The example HRLHLHEXAM04 needs `CBL_ALLOC_MEM` ([mf-library-memory.md](mf-library-memory.md)) and the parts behind an item of LINKAGE ([mf-linkage-parts.md](mf-linkage-parts.md)).
- A record of the `LINKAGE SECTION` which is not a parameter and gets an address runs in Java too, unlinked at each call and named when used without one ([calls.md](calls.md#a-record-of-linkage-which-gets-an-address-in-java); CALLS-1811 to 1824).
