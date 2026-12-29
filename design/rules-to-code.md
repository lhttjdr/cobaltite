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

## Known limits

- Rows with `defect` are not done yet, and those with `no-test` have no test yet.
