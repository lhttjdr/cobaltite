# Harbor Books order batch

The sample project of the AI loop rehearsal (`tools/ai-loop`, docs/ai/ai-loop.md). Nothing here is
from a vendor; the programs and the data are made up.

- `src/batch/ORD001.cbl` is the main program: it reads `data/orders.dat`, validates each order
  (ORD002, ORD007), prices it (ORD003, ORD009), totals it (ORD008, ORD010, UTIL002), discounts it
  (ORD004, UTIL001), checks the stock (ORD005, SQL002), looks the customer up and writes the
  order, its lines and the audit line through Pro*COBOL (SQL001, SQL003, SQL004, SQL005), and
  writes `out/report.txt` (ORD011, ORD006, UTIL003, UTIL004).
- `copy/` holds the shared copybooks: records (ORDHEAD, ORDLINE, CUSREC), constants (CONST,
  ERRS), the parameters of the calls (LKAREA), templates copied with COPY REPLACING
  (`MSGFMT`, `TAXRATE`), and a paragraph (FOOTER).
- `src/tests/` holds the MFUnit suites TESTMATH, TESTFMT and TESTORD.
- `input/ORD001.toml` describes the batch run: the input and output files and the answers of the
  SQL statements.

    mkdir -p out
    cobaltite check --json --project . $(find src -name '*.cbl' | sort) > check.json
    cobaltite run --json --project . --input input/ORD001.toml $(find src -name '*.cbl' | sort)
    cobaltite test --json --project . -report:noprintfile src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl
