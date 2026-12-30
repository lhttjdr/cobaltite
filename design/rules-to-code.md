# Rules which the pages settle and the code does not have yet

Rows written from the manuals before the code. Cases: [cases/rules-to-code.tsv](cases/rules-to-code.tsv). Sources: [evidence](../docs/evidence/micro-focus.md).

## Purpose and limits

- Each subject below belongs to an area which has its own page and table. Its rows go there, with their ids, together with the code and the case programs. When the last row has gone, this page goes too.
- `defect` is what the pages settle and the program does not do, `no-test` what it does already and no test of these rows holds.
- "A new point" is a [point of unspecified behaviour](../docs/unspecified-behaviour.md) which has no code yet: refused by default.

## $IF P64 SET (Micro Focus)

MDR-521: true with `platform = "unix"`, not true with `windows`, refused without a platform. The rest is in [mf-p64.md](mf-p64.md).

## JSON of a group with a count item behind a variable table (Micro Focus)

TLK-025: stays refused, a test is missing. The rest is in [tables-and-linkage.md](tables-and-linkage.md).

## Operands which share storage (ILE COBOL)

NUM-448, beside NUM-420 to 447 in [move-arithmetic.md](move-arithmetic.md). Evidence: [overlapping-operands](../docs/evidence/micro-focus.md#overlapping-operands).

- **The rule** is that of Micro Focus for operands of one data description, and `MOVE` has no such exception. It is not carried out, as the storage of ILE is not known.

## Texts in a block and in SQL (Pro\*COBOL)

PLB-050, 051, 063 and 066 to 068, beside PLB-070 to 077 and PLB-011 in [plsql-binds.md](plsql-binds.md). Evidence: [procobol-text-tables-of-a-block](../docs/evidence/sql.md#procobol-text-tables-of-a-block), [procobol-text-of-32767-bytes](../docs/evidence/sql.md#procobol-text-of-32767-bytes).

- Each of them runs so already; a test is missing.

## cblproto.cpy and cbltypes.cpy (Micro Focus)

MLF-124 to 139. Slice A (MLF-120 to MLF-123) is in [program-structure.md](program-structure.md#a-copy-before-the-program-which-was-not-read). Evidence: [mf-cblproto-copybook](../docs/evidence/micro-focus.md#mf-cblproto-copybook). The cut into slices:

| Slice | Subject | Rows |
| --- | --- | --- |
| A | A program behind a `COPY` which is not read: its `PROGRAM-ID` is read as its own, directly behind the `COPY` without `IDENTIFICATION DIVISION`; the study cut names MLF-123 alone, this design takes the leading-COPY valid and control rows with it | MLF-120 to 123, in [program-structure.md](program-structure.md#a-copy-before-the-program-which-was-not-read) and [cases/program-structure.tsv](cases/program-structure.tsv) |
| B | Our own `cbltypes.cpy`: the types and groups of the pages | MLF-124 to 129 |
| C | Our own `cblproto.cpy`: one prototype for each routine executed, checked as every call prototype | MLF-130 to 135 |
| D | Pro\*COBOL refuses it with the sentence of the page; OpenESQL runs it | MLF-136, MLF-137 |
| E | `MF` and `LANGLEVEL` below 21 with it is an error | MLF-138 |
| B, C | Graph, data flow and the copybook list name our copybook as ours, its prototypes are no programs of the source | MLF-139 |

- **Not shipped:** the files of Micro Focus (its licence forbids to distribute them, above all for a compiler or interpreter) and those of GCC (`libgcobol/compat/gnu/cpy`, no notice in the file). Nobody copies from either.
- **Ours** is written from the pages of the library routines alone, as text in `crates/cobaltite-copybooks`, each type with its page ID in a comment; a file of the user goes before it.
- **Prototypes** only for the routines which Cobaltite executes, from the "Syntax" and "Parameters" of their pages; types for all which the pages define. So it grows with each routine.
- **The names of routines** are upper case in the prototypes (HRCLRHCALL18).

| Type | Description on the pages |
| --- | --- |
| cblt-x1-compx, cblt-x2-compx, cblt-x4-compx, cblt-x8-compx | X, X(2), X(4), X(8) COMP-X |
| cblt-x1-comp5, cblt-x2-comp5, cblt-x4-comp5, cblt-x8-comp5 | X, X(2), X(4), X(8) COMP-5 |
| cblt-sx1-comp5, cblt-sx2-comp5, cblt-sx4-comp5 | S9(2), S9(4), S9(9) COMP-5; one page has S9 for the first (HRCLRHCALL5W, HRCLRHCALL3B) |
| cblt-os-size, cblt-os-flags | X(4) COMP-5, or X(8) COMP-5 in 64-bit programs |
| cblt-os-ssize | S9(9) COMP-5, or S9(18) COMP-5 |
| cblt-pointer, cblt-ppointer | POINTER, PROCEDURE-POINTER |
| cblt-vfile-handle, cblt-vfile-status | X(2) COMP-5, X(2) COMP-X |
| cblt-bytestream-handle | X(4) COMP-5 |
| cblt-hwnd, cblt-hinstance, cblt-pi-printer-handle | X(4) COMP-X, POINTER, X(4) COMP-5 (Windows only) |

Groups with a full listing (pages of Enterprise Developer 7.0): cblt-cancel-proc-params (HRCLRHCALL1F), cblt-exit-info-params (HRCLRHCALL2D), cblt-exit-params (HRCLRHCALL22), cblt-fileexist-buf (HRCLRHCALL1I), cblt-generic-attr-information (HRCLRHCALL3W), cblt-generic-attr-rgb-values (HRCLRHCALL3S), cblt-generic-attr-value (HRCLRHCALL3X), cblt-get-scr-graphics-buffer (HRCLRHCALL2L), cblt-get-scr-line-draw-buffer (HRCLRHCALL2M), cblt-mouse-pos (HRCLRHCALL2G), cblt-node-name (HRCLRHCALL2O), cblt-os-info-params (HRCLRHCALL2I), cblt-printer-default (HRCLRHCALL65), cblt-printer-name (HRCLRHCALL5R), cblt-printer-properties (HRCLRHCALL5W), cblt-prog-info-params (HRCLRHCALL2J), cblt-screen-position (HRCLRHCALL2B), cblt-splitjoin-buf (HRCLRHCALL2S), cblt-subsys-params (HRCLRHCALL4E), cblt-trc-event (HRCLRHCALL7W), cblt-trc-notif-install (HRCLRHCALL7Z).

## Known limits

- Rows with `defect` are not done yet, and those with `no-test` have no test yet.
