#!/usr/bin/env python3
"""The sample project of the AI loop rehearsal (docs/ai/ai-loop.md): Harbor Books, a Micro Focus
COBOL order batch with shared copybooks, Pro*COBOL SQL programs and MFUnit tests.

    python3 tools/ai-loop/gen.py --out <folder>     write the project
    python3 tools/ai-loop/gen.py --check            the committed sample is what this writes

Nothing here is from a vendor. The programs, copybooks, data and answers are made up for the
rehearsal. The layout is one that a Micro Focus team often has:

    cobaltite.toml   the settings: MF dialect, fixed format, Pro*COBOL
    copy/            shared copybooks, some with COPY REPLACING ==:TAG:==
    src/common/      callable utilities (UTIL00n)
    src/batch/       the order batch (ORD00n, ORD001 the main program)
    src/sql/         Pro*COBOL programs (SQL00n) with EXEC SQL
    src/tests/       MFUnit suites (TESTn)
    input/ORD001.toml  what run --input gives the batch: files, the answers of the SQL
    data/orders.dat  the orders which the batch reads
    out/             where the report goes (made by the drill)
"""

import argparse
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SAMPLE = HERE / "sample"


LONG = []


class TooLong(Exception):
    pass


def fixed(lines, seq=True):
    """Fixed format: columns 1-6 sequence numbers, 7 indicator, 8-72 the text. A line without a
    leading space is in area A (column 8); one with four spaces is in area B (column 12); one
    starting with * is a comment; one starting with $ is a directive at column 7."""
    out = []
    n = 100
    for item in lines:
        if item == "":
            out.append("")
            continue
        if item.startswith("*"):
            line = (f"{n:06d}*" if seq else "      *") + item[1:]
            n += 10
        elif item.startswith("$"):
            line = "      " + item
        else:
            if item.startswith(" "):
                code = item.strip()
                prefix = (f"{n:06d} " if seq else "       ") + "    "
                n += 10
            else:
                code = item
                prefix = f"{n:06d} " if seq else "       "
                n += 10
            line = prefix + code
        if len(line) > 72:
            LONG.append(f"{len(line)} > 72: {line}")
        out.append(line)
    return "\n".join(out) + "\n"


def copybook(lines):
    return fixed(lines, seq=False)


# ---------------------------------------------------------------- copybooks

CONST = """\
* CONST: the constants of the batch.
78  MAX-LINES       VALUE 2.
78  MAX-ORDERS      VALUE 6.
78  TAX-NONE        VALUE 0.
"""

ERRS = """\
* ERRS: why an order is rejected; UTIL004 gives the texts.
78  ERR-NONE        VALUE "0000".
78  ERR-CUST        VALUE "E001".
78  ERR-ITEM        VALUE "E002".
78  ERR-QTY         VALUE "E003".
78  ERR-STATE       VALUE "E004".
78  ERR-CREDIT      VALUE "E005".
"""

ORDHEAD = """\
* ORDHEAD: the header of an order, copied by the batch and tests.
01  ORD-HEADER.
    05  ORD-ID            PIC X(8).
    05  ORD-CUST-ID       PIC X(6).
    05  ORD-STATE         PIC X(2).
    05  ORD-CLASS         PIC X(1).
    05  ORD-DATE          PIC X(8).
    05  ORD-TOTAL         PIC S9(7)V99 COMP-3.
    05  ORD-STATUS        PIC X(1).
        88  ORD-OK        VALUE "O".
        88  ORD-REJECTED  VALUE "R".
"""

ORDLINE = """\
* ORDLINE: the lines of an order, at most two.
01  ORD-LINES.
    05  ORD-LINE-COUNT    PIC 99.
    05  ORD-LINE OCCURS 2 TIMES.
        10  LINE-ITEM     PIC X(6).
        10  LINE-QTY      PIC 9(3).
        10  LINE-PRICE    PIC S9(5)V99 COMP-3.
        10  LINE-CATEGORY PIC X(2).
        10  LINE-AMOUNT   PIC S9(7)V99 COMP-3.
"""

CUSREC = """\
* CUSREC: a customer as ORD007 SEARCH-CUSTOMER gives it.
01  CUS-RECORD.
    05  CUS-ID            PIC X(6).
    05  CUS-NAME          PIC X(30).
    05  CUS-CITY          PIC X(20).
    05  CUS-CLASS         PIC X(1).
        88  CUS-GOLD      VALUE "G".
        88  CUS-SILVER    VALUE "S".
        88  CUS-STANDARD  VALUE "N".
    05  CUS-CREDIT        PIC S9(7)V99 COMP-3.
"""

# A template copied with COPY REPLACING ==:PFX:== BY ==...== (docs: partial word replacement).
MSGFMT = """\
* MSGFMT: a template, COPY REPLACING ==:PFX:== BY ==RPT==.
78  :PFX:-MSG-LEN    VALUE 100.
01  :PFX:-MSG        PIC X(100).
"""

TAXRATE = """\
* TAXRATE: tax rates by state; COPY REPLACING ==:P:== BY ==TAX==.
01  :P:-RATES.
    05  :P:-RATE-CA  PIC V99 VALUE 0.07.
    05  :P:-RATE-NY  PIC V99 VALUE 0.08.
    05  :P:-RATE-TX  PIC V99 VALUE 0.06.
    05  :P:-RATE-WA  PIC V99 VALUE 0.09.
    05  :P:-RATE-OT  PIC V99 VALUE 0.05.
"""

# The parameters of the CALLs, in the working-storage of the callers; the called programs
# declare theirs in LINKAGE with the same names, pictures and order. check compares them.
LKAREA = """\
* LKAREA: the items the batch passes to the called programs.
01  LK-REASON         PIC X(4).
01  LK-RESULT.
    05  LK-SUBTOTAL   PIC S9(7)V99 COMP-3.
    05  LK-TAX        PIC S9(7)V99 COMP-3.
    05  LK-FREIGHT    PIC S9(7)V99 COMP-3.
    05  LK-TOTAL      PIC S9(7)V99 COMP-3.
01  LK-DISCOUNT       PIC S9(7)V99 COMP-3.
01  LK-STOCK.
    05  LK-SHORT      PIC X.
    05  LK-SHORT-COUNT PIC 99.
01  LK-AMOUNT         PIC S9(7)V99 COMP-3.
01  LK-TAXABLE        PIC S9(7)V99 COMP-3.
01  LK-CLASS          PIC X(1).
01  LK-STATE          PIC X(2).
01  LK-CUST-ID        PIC X(6).
01  LK-FOUND          PIC X.
01  LK-CUST-NAME      PIC X(30).
01  LK-SQLCODE        PIC S9(9) COMP.
01  LK-ITEM           PIC X(6).
01  LK-QTY            PIC 9(3).
01  LK-ORDER-ID       PIC X(8).
01  LK-TOTAL-QTY      PIC 9(4) COMP.
01  LK-AUDIT-SEQ      PIC 9(4) VALUE 0.
01  LK-AUDIT-TEXT     PIC X(60).
01  LK-REPORT-IN.
    05  LK-RPT-ORDER    PIC X(8).
    05  LK-RPT-NAME     PIC X(30).
    05  LK-RPT-AMOUNT   PIC S9(7)V99 COMP-3.
    05  LK-RPT-STATUS   PIC X(1).
    05  LK-RPT-REASON   PIC X(4).
01  LK-REPORT-OUT     PIC X(100).
01  LK-MONEY-TEXT     PIC X(16).
01  LK-MESSAGE-CODE   PIC X(4).
01  LK-MESSAGE-TEXT   PIC X(40).
01  LK-DIGIT          PIC 9.
"""

# A paragraph which a program copies into its PROCEDURE DIVISION: its statements are in the
# copybook, so positions, the CFG and coverage all carry the COPY at ORD001.
FOOTER = """\
REPORT-FOOTER.
    MOVE SPACES TO WS-LINE
    STRING "ORDERS " WS-ORDER-COUNT
           " REJECTED " WS-REJECT-COUNT
        INTO WS-LINE
    END-STRING
    WRITE REPORT-RAW FROM WS-LINE
    MOVE "END OF REPORT" TO WS-LINE
    WRITE REPORT-RAW FROM WS-LINE.
"""

# ---------------------------------------------------------------- programs

UTIL001 = """\
* UTIL001: discount of an order total by class of the customer.
IDENTIFICATION DIVISION.
PROGRAM-ID. UTIL001.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-RATE           PIC V999 VALUE 0.
LINKAGE SECTION.
01  LK-CLASS          PIC X(1).
01  LK-SUBTOTAL       PIC S9(7)V99 COMP-3.
01  LK-DISCOUNT       PIC S9(7)V99 COMP-3.
PROCEDURE DIVISION USING LK-CLASS LK-SUBTOTAL LK-DISCOUNT.
    EVALUATE LK-CLASS
        WHEN "G"
            MOVE 0.10 TO WS-RATE
        WHEN "S"
            MOVE 0.05 TO WS-RATE
        WHEN OTHER
            MOVE 0 TO WS-RATE
    END-EVALUATE
    COMPUTE LK-DISCOUNT ROUNDED = LK-SUBTOTAL * WS-RATE
    GOBACK.
END PROGRAM UTIL001.
"""

UTIL002 = """\
* UTIL002: tax of an amount in a state. COPY REPLACING TAX.
IDENTIFICATION DIVISION.
PROGRAM-ID. UTIL002.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY TAXRATE REPLACING ==:P:== BY ==TAX==.
01  WS-RATE           PIC V99 VALUE 0.
LINKAGE SECTION.
01  LK-STATE          PIC X(2).
01  LK-TAXABLE        PIC S9(7)V99 COMP-3.
01  LK-TAX            PIC S9(7)V99 COMP-3.
PROCEDURE DIVISION USING LK-STATE LK-TAXABLE LK-TAX.
    EVALUATE LK-STATE
        WHEN "CA"
            MOVE TAX-RATE-CA TO WS-RATE
        WHEN "NY"
            MOVE TAX-RATE-NY TO WS-RATE
        WHEN "TX"
            MOVE TAX-RATE-TX TO WS-RATE
        WHEN "WA"
            MOVE TAX-RATE-WA TO WS-RATE
        WHEN OTHER
            MOVE TAX-RATE-OT TO WS-RATE
    END-EVALUATE
    COMPUTE LK-TAX ROUNDED = LK-TAXABLE * WS-RATE
    GOBACK.
END PROGRAM UTIL002.
"""

UTIL003 = """\
* UTIL003: an amount as text for a report line, with currency.
IDENTIFICATION DIVISION.
PROGRAM-ID. UTIL003.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-EDITED         PIC $$$,$$$,$$9.99.
LINKAGE SECTION.
01  LK-AMOUNT         PIC S9(7)V99 COMP-3.
01  LK-MONEY-TEXT     PIC X(16).
PROCEDURE DIVISION USING LK-AMOUNT LK-MONEY-TEXT.
    MOVE LK-AMOUNT TO WS-EDITED
    MOVE WS-EDITED TO LK-MONEY-TEXT
    GOBACK.
END PROGRAM UTIL003.
"""

UTIL004 = """\
* UTIL004: reason text; COPY REPLACING ==:PFX:== BY ==MSG==.
IDENTIFICATION DIVISION.
PROGRAM-ID. UTIL004.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY MSGFMT REPLACING ==:PFX:== BY ==MSG==.
LINKAGE SECTION.
01  LK-MESSAGE-CODE   PIC X(4).
01  LK-MESSAGE-TEXT   PIC X(40).
PROCEDURE DIVISION USING LK-MESSAGE-CODE LK-MESSAGE-TEXT.
    MOVE SPACES TO LK-MESSAGE-TEXT
    EVALUATE LK-MESSAGE-CODE
        WHEN "E001"
            MOVE "CUSTOMER NOT FOUND" TO LK-MESSAGE-TEXT
        WHEN "E002"
            MOVE "ITEM MISSING" TO LK-MESSAGE-TEXT
        WHEN "E003"
            MOVE "QUANTITY OUT OF RANGE" TO LK-MESSAGE-TEXT
        WHEN "E004"
            MOVE "STATE NOT SERVED" TO LK-MESSAGE-TEXT
        WHEN "E005"
            MOVE "CREDIT LIMIT EXCEEDED" TO LK-MESSAGE-TEXT
        WHEN OTHER
            MOVE "ORDER ACCEPTED" TO LK-MESSAGE-TEXT
    END-EVALUATE
    GOBACK.
END PROGRAM UTIL004.
"""

UTIL005 = """\
* UTIL005: the check digit of a customer id, C00001 to C99999:
* digits with weights 6 to 2, sum mod 11, 11 less, 0 if below 2.
IDENTIFICATION DIVISION.
PROGRAM-ID. UTIL005.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-I              PIC 99.
01  WS-SUM            PIC 9(4) VALUE 0.
01  WS-WEIGHT         PIC 9.
01  WS-BYTE           PIC X.
01  WS-DIGIT-IN       PIC 9.
01  WS-REM            PIC 99.
LINKAGE SECTION.
01  LK-CUST-ID        PIC X(6).
01  LK-DIGIT          PIC 9.
PROCEDURE DIVISION USING LK-CUST-ID LK-DIGIT.
    MOVE 0 TO WS-SUM
    PERFORM VARYING WS-I FROM 2 BY 1 UNTIL WS-I > 6
        COMPUTE WS-WEIGHT = 8 - WS-I
        MOVE LK-CUST-ID(WS-I:1) TO WS-BYTE
        MOVE WS-BYTE TO WS-DIGIT-IN
        COMPUTE WS-SUM = WS-SUM + WS-DIGIT-IN * WS-WEIGHT
    END-PERFORM
    COMPUTE WS-REM = FUNCTION MOD(WS-SUM, 11)
    IF WS-REM < 2
        MOVE 0 TO LK-DIGIT
    ELSE
        COMPUTE LK-DIGIT = 11 - WS-REM
    END-IF
    GOBACK.
END PROGRAM UTIL005.
"""

ORD007 = """\
* ORD007: SEARCH-CUSTOMER: a customer of the table, by its id.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD007.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-CUSTOMERS.
    05  WS-CUST OCCURS 4 TIMES.
        10  WS-CUST-ID     PIC X(6).
        10  WS-CUST-NAME   PIC X(30).
        10  WS-CUST-CITY   PIC X(20).
        10  WS-CUST-CLASS  PIC X(1).
        10  WS-CUST-LIMIT  PIC S9(7)V99 COMP-3.
01  WS-I              PIC 99.
LINKAGE SECTION.
01  LK-CUST-ID        PIC X(6).
COPY CUSREC.
01  LK-FOUND          PIC X.
PROCEDURE DIVISION USING LK-CUST-ID CUS-RECORD LK-FOUND.
    PERFORM INIT-CUSTOMERS
    MOVE "N" TO LK-FOUND
    MOVE 1 TO WS-I
    PERFORM UNTIL WS-I > 4 OR LK-FOUND = "Y"
        IF WS-CUST-ID(WS-I) = LK-CUST-ID
            MOVE "Y" TO LK-FOUND
            MOVE WS-CUST-ID(WS-I) TO CUS-ID
            MOVE WS-CUST-NAME(WS-I) TO CUS-NAME
            MOVE WS-CUST-CITY(WS-I) TO CUS-CITY
            MOVE WS-CUST-CLASS(WS-I) TO CUS-CLASS
            MOVE WS-CUST-LIMIT(WS-I) TO CUS-CREDIT
        ELSE
            ADD 1 TO WS-I
        END-IF
    END-PERFORM
    GOBACK.
INIT-CUSTOMERS.
    INITIALIZE WS-CUSTOMERS
    MOVE "C00001" TO WS-CUST-ID(1)
    MOVE "ALICE MARTIN" TO WS-CUST-NAME(1)
    MOVE "BOSTON" TO WS-CUST-CITY(1)
    MOVE "G" TO WS-CUST-CLASS(1)
    MOVE 5000.00 TO WS-CUST-LIMIT(1)
    MOVE "C00002" TO WS-CUST-ID(2)
    MOVE "BOB WILSON" TO WS-CUST-NAME(2)
    MOVE "NEW YORK" TO WS-CUST-CITY(2)
    MOVE "S" TO WS-CUST-CLASS(2)
    MOVE 2500.00 TO WS-CUST-LIMIT(2)
    MOVE "C00003" TO WS-CUST-ID(3)
    MOVE "CAROL TAN" TO WS-CUST-NAME(3)
    MOVE "AUSTIN" TO WS-CUST-CITY(3)
    MOVE "N" TO WS-CUST-CLASS(3)
    MOVE 1000.00 TO WS-CUST-LIMIT(3)
    MOVE "C00004" TO WS-CUST-ID(4)
    MOVE "DAVID LEE" TO WS-CUST-NAME(4)
    MOVE "SEATTLE" TO WS-CUST-CITY(4)
    MOVE "G" TO WS-CUST-CLASS(4)
    MOVE 8000.00 TO WS-CUST-LIMIT(4).
END PROGRAM ORD007.
"""

ORD002 = """\
* ORD002: VALIDATE-ORDER: checks customer, state and items, and
* gives the reason code why an order is rejected, "0000" if not.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD002.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY ERRS.
COPY CUSREC.
01  WS-FIND           PIC X(6).
01  WS-FOUND          PIC X.
01  WS-I              PIC 99.
LINKAGE SECTION.
COPY ORDHEAD.
COPY ORDLINE.
01  LK-REASON         PIC X(4).
PROCEDURE DIVISION USING ORD-HEADER ORD-LINES LK-REASON.
    INITIALIZE CUS-RECORD
    MOVE ERR-NONE TO LK-REASON
    IF ORD-ID = SPACES
        MOVE ERR-ITEM TO LK-REASON
    END-IF
    MOVE ORD-CUST-ID TO WS-FIND
    CALL "ORD007" USING WS-FIND CUS-RECORD WS-FOUND
    IF WS-FOUND NOT = "Y"
        MOVE ERR-CUST TO LK-REASON
    ELSE
        IF ORD-CLASS NOT = CUS-CLASS
            MOVE ERR-CUST TO LK-REASON
        END-IF
    END-IF
    EVALUATE ORD-STATE
        WHEN "CA"
            CONTINUE
        WHEN "NY"
            CONTINUE
        WHEN "TX"
            CONTINUE
        WHEN "WA"
            CONTINUE
        WHEN OTHER
            MOVE ERR-STATE TO LK-REASON
    END-EVALUATE
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 2
        IF LINE-ITEM(WS-I) = SPACES
            MOVE ERR-ITEM TO LK-REASON
        END-IF
        IF LINE-QTY(WS-I) = 0
            MOVE ERR-QTY TO LK-REASON
        END-IF
    END-PERFORM
    GOBACK.
END PROGRAM ORD002.
"""

ORD009 = """\
* ORD009: PROMO: three books of a line for the price of two.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD009.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-I              PIC 99.
01  WS-GROUPS         PIC 9(3).
01  WS-FREE           PIC S9(7)V99 COMP-3.
LINKAGE SECTION.
COPY ORDLINE.
PROCEDURE DIVISION USING ORD-LINES.
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 2
        IF LINE-CATEGORY(WS-I) = "BK" AND LINE-QTY(WS-I) >= 3
            DIVIDE LINE-QTY(WS-I) BY 3 GIVING WS-GROUPS
            COMPUTE WS-FREE ROUNDED =
                WS-GROUPS * LINE-PRICE(WS-I)
            COMPUTE LINE-AMOUNT(WS-I) =
                LINE-AMOUNT(WS-I) - WS-FREE
        END-IF
    END-PERFORM
    GOBACK.
END PROGRAM ORD009.
"""

ORD003 = """\
* ORD003: PRICE-ORDER: the amount of each line, with ORD009.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD003.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-I              PIC 99.
LINKAGE SECTION.
COPY ORDHEAD.
COPY ORDLINE.
01  LK-RESULT.
    05  LK-SUBTOTAL   PIC S9(7)V99 COMP-3.
    05  LK-TAX        PIC S9(7)V99 COMP-3.
    05  LK-FREIGHT    PIC S9(7)V99 COMP-3.
    05  LK-TOTAL      PIC S9(7)V99 COMP-3.
PROCEDURE DIVISION USING ORD-HEADER ORD-LINES LK-RESULT.
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 2
        COMPUTE LINE-AMOUNT(WS-I) ROUNDED =
            LINE-QTY(WS-I) * LINE-PRICE(WS-I)
    END-PERFORM
    CALL "ORD009" USING ORD-LINES
    GOBACK.
END PROGRAM ORD003.
"""

ORD010 = """\
* ORD010: the freight of an order by state, free from 250.00 on.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD010.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-BASE           PIC S9(5)V99 COMP-3 VALUE 0.
LINKAGE SECTION.
01  LK-STATE          PIC X(2).
01  LK-SUBTOTAL       PIC S9(7)V99 COMP-3.
01  LK-FREIGHT        PIC S9(7)V99 COMP-3.
PROCEDURE DIVISION USING LK-STATE LK-SUBTOTAL LK-FREIGHT.
    EVALUATE LK-STATE
        WHEN "CA"
            MOVE 7.50 TO WS-BASE
        WHEN "NY"
            MOVE 9.95 TO WS-BASE
        WHEN "TX"
            MOVE 6.25 TO WS-BASE
        WHEN "WA"
            MOVE 8.50 TO WS-BASE
        WHEN OTHER
            MOVE 12.00 TO WS-BASE
    END-EVALUATE
    IF LK-SUBTOTAL >= 250.00
        MOVE 0 TO WS-BASE
    END-IF
    MOVE WS-BASE TO LK-FREIGHT
    GOBACK.
END PROGRAM ORD010.
"""

ORD008 = """\
* ORD008: ORDER-TOTALS: subtotal, tax, freight and total.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD008.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-I              PIC 99.
LINKAGE SECTION.
COPY ORDHEAD.
COPY ORDLINE.
01  LK-RESULT.
    05  LK-SUBTOTAL   PIC S9(7)V99 COMP-3.
    05  LK-TAX        PIC S9(7)V99 COMP-3.
    05  LK-FREIGHT    PIC S9(7)V99 COMP-3.
    05  LK-TOTAL      PIC S9(7)V99 COMP-3.
PROCEDURE DIVISION USING ORD-HEADER ORD-LINES LK-RESULT.
    MOVE 0 TO LK-SUBTOTAL LK-TAX LK-FREIGHT LK-TOTAL
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 2
        ADD LINE-AMOUNT(WS-I) TO LK-SUBTOTAL
    END-PERFORM
    CALL "UTIL002" USING ORD-STATE LK-SUBTOTAL LK-TAX
    CALL "ORD010" USING ORD-STATE LK-SUBTOTAL LK-FREIGHT
    COMPUTE LK-TOTAL = LK-SUBTOTAL + LK-TAX + LK-FREIGHT
    GOBACK.
END PROGRAM ORD008.
"""

ORD004 = """\
* ORD004: APPLY-DISCOUNT: the discount by class, off the total.

IDENTIFICATION DIVISION.
PROGRAM-ID. ORD004.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-CLASS          PIC X(1).
LINKAGE SECTION.
COPY ORDHEAD.
01  LK-RESULT.
    05  LK-SUBTOTAL   PIC S9(7)V99 COMP-3.
    05  LK-TAX        PIC S9(7)V99 COMP-3.
    05  LK-FREIGHT    PIC S9(7)V99 COMP-3.
    05  LK-TOTAL      PIC S9(7)V99 COMP-3.
01  LK-DISCOUNT       PIC S9(7)V99 COMP-3.
PROCEDURE DIVISION USING ORD-HEADER LK-RESULT LK-DISCOUNT.
    MOVE ORD-CLASS TO WS-CLASS
    CALL "UTIL001" USING WS-CLASS LK-SUBTOTAL LK-DISCOUNT
    COMPUTE LK-TOTAL = LK-TOTAL - LK-DISCOUNT
    GOBACK.
END PROGRAM ORD004.
"""

SQL002 = """\
* SQL002: STOCK-UPDATE: takes the quantity off the stock.
IDENTIFICATION DIVISION.
PROGRAM-ID. SQL002.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01  WS-ITEM           PIC X(6).
01  WS-QTY            PIC 9(3).
LINKAGE SECTION.
01  LK-ITEM           PIC X(6).
01  LK-QTY            PIC 9(3).
01  LK-SQLCODE        PIC S9(9) COMP.
PROCEDURE DIVISION USING LK-ITEM LK-QTY LK-SQLCODE.
    EXEC SQL WHENEVER SQLERROR GO TO SQL-ERROR END-EXEC
    MOVE LK-ITEM TO WS-ITEM
    MOVE LK-QTY TO WS-QTY
    EXEC SQL
        UPDATE STOCK
           SET QTY_ON_HAND = QTY_ON_HAND - :WS-QTY
         WHERE ITEM_ID = :WS-ITEM
    END-EXEC
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
SQL-ERROR.
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
END PROGRAM SQL002.
"""

ORD005 = """\
* ORD005: CHECK-STOCK: stocks of the lines; calls SQL002 to take
* the quantities off the stock.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD005.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-STOCK-TABLE.
    05  WS-STOCK OCCURS 6 TIMES.
        10  WS-STOCK-ITEM  PIC X(6).
        10  WS-STOCK-QTY   PIC 9(3).
01  WS-I              PIC 99.
01  WS-J              PIC 99.
01  WS-ITEM           PIC X(6).
01  WS-QTY            PIC 9(3).
01  WS-SQL-CODE       PIC S9(9) COMP.
LINKAGE SECTION.
COPY ORDLINE.
01  LK-STOCK.
    05  LK-SHORT       PIC X.
    05  LK-SHORT-COUNT PIC 99.
PROCEDURE DIVISION USING ORD-LINES LK-STOCK.
    PERFORM INIT-STOCK
    MOVE "N" TO LK-SHORT
    MOVE 0 TO LK-SHORT-COUNT
    PERFORM VARYING WS-I FROM 1 BY 1 UNTIL WS-I > 2
        MOVE LINE-ITEM(WS-I) TO WS-ITEM
        MOVE LINE-QTY(WS-I) TO WS-QTY
        PERFORM CHECK-ONE
        CALL "SQL002" USING WS-ITEM WS-QTY WS-SQL-CODE
        IF WS-SQL-CODE < 0
            MOVE "Y" TO LK-SHORT
            ADD 1 TO LK-SHORT-COUNT
        END-IF
    END-PERFORM
    GOBACK.
CHECK-ONE.
    PERFORM VARYING WS-J FROM 1 BY 1 UNTIL WS-J > 6
        IF WS-STOCK-ITEM(WS-J) = WS-ITEM
            IF WS-QTY > WS-STOCK-QTY(WS-J)
                MOVE "Y" TO LK-SHORT
                ADD 1 TO LK-SHORT-COUNT
            END-IF
        END-IF
    END-PERFORM.
INIT-STOCK.
    MOVE "BK0001" TO WS-STOCK-ITEM(1)
    MOVE 10 TO WS-STOCK-QTY(1)
    MOVE "BK0002" TO WS-STOCK-ITEM(2)
    MOVE 5 TO WS-STOCK-QTY(2)
    MOVE "BK0003" TO WS-STOCK-ITEM(3)
    MOVE 4 TO WS-STOCK-QTY(3)
    MOVE "ST0001" TO WS-STOCK-ITEM(4)
    MOVE 20 TO WS-STOCK-QTY(4)
    MOVE "ST0002" TO WS-STOCK-ITEM(5)
    MOVE 30 TO WS-STOCK-QTY(5)
    MOVE "GM0001" TO WS-STOCK-ITEM(6)
    MOVE 3 TO WS-STOCK-QTY(6).
END PROGRAM ORD005.
"""

SQL001 = """\
* SQL001: CUST-NAME: the name of a customer (Pro*COBOL).
IDENTIFICATION DIVISION.
PROGRAM-ID. SQL001.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01  WS-CUST           PIC X(6).
01  WS-NAME           PIC X(30).
LINKAGE SECTION.
01  LK-CUST-ID        PIC X(6).
01  LK-CUST-NAME      PIC X(30).
01  LK-SQLCODE        PIC S9(9) COMP.
PROCEDURE DIVISION USING LK-CUST-ID LK-CUST-NAME LK-SQLCODE.
    EXEC SQL WHENEVER SQLERROR GO TO SQL-ERROR END-EXEC
    MOVE LK-CUST-ID TO WS-CUST
    MOVE SPACES TO WS-NAME
    EXEC SQL
        SELECT CUST_NAME INTO :WS-NAME
          FROM CUSTOMER
         WHERE CUST_ID = :WS-CUST
    END-EXEC
    MOVE WS-NAME TO LK-CUST-NAME
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
SQL-ERROR.
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
END PROGRAM SQL001.
"""

SQL003 = """\
* SQL003: ORDER-INSERT: the header of an order (Pro*COBOL).
IDENTIFICATION DIVISION.
PROGRAM-ID. SQL003.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01  WS-ORDER          PIC X(8).
01  WS-CUST           PIC X(6).
01  WS-TOTAL          PIC S9(7)V99 COMP-3.
LINKAGE SECTION.
01  LK-ORDER-ID       PIC X(8).
01  LK-CUST-ID        PIC X(6).
01  LK-AMOUNT         PIC S9(7)V99 COMP-3.
01  LK-SQLCODE        PIC S9(9) COMP.
PROCEDURE DIVISION USING LK-ORDER-ID LK-CUST-ID LK-AMOUNT
                         LK-SQLCODE.
    EXEC SQL WHENEVER SQLERROR GO TO SQL-ERROR END-EXEC
    MOVE LK-ORDER-ID TO WS-ORDER
    MOVE LK-CUST-ID TO WS-CUST
    MOVE LK-AMOUNT TO WS-TOTAL
    EXEC SQL
        INSERT INTO ORDER_HEADER
            (ORDER_ID, CUST_ID, TOTAL_AMOUNT)
        VALUES (:WS-ORDER, :WS-CUST, :WS-TOTAL)
    END-EXEC
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
SQL-ERROR.
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
END PROGRAM SQL003.
"""

SQL004 = """\
* SQL004: LINE-CURSOR: order lines by cursor (Pro*COBOL);
* returns how many items they have together.
IDENTIFICATION DIVISION.
PROGRAM-ID. SQL004.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01  WS-ORDER          PIC X(8).
01  WS-ITEM           PIC X(6).
01  WS-QTY            PIC 9(3).
01  WS-TOTAL          PIC 9(4) COMP VALUE 0.
LINKAGE SECTION.
01  LK-ORDER-ID       PIC X(8).
01  LK-TOTAL-QTY      PIC 9(4) COMP.
01  LK-SQLCODE        PIC S9(9) COMP.
PROCEDURE DIVISION USING LK-ORDER-ID LK-TOTAL-QTY LK-SQLCODE.
    EXEC SQL WHENEVER SQLERROR GO TO SQL-ERROR END-EXEC
    MOVE LK-ORDER-ID TO WS-ORDER
    MOVE 0 TO WS-TOTAL
    EXEC SQL
        DECLARE LINE-CUR CURSOR FOR
            SELECT ITEM_ID, QTY
              FROM ORDER_LINE
             WHERE ORDER_ID = :WS-ORDER
    END-EXEC
    EXEC SQL OPEN LINE-CUR END-EXEC
    PERFORM UNTIL SQLCODE NOT = 0
        EXEC SQL
            FETCH LINE-CUR INTO :WS-ITEM, :WS-QTY
        END-EXEC
        IF SQLCODE = 0
            ADD WS-QTY TO WS-TOTAL
            DISPLAY "CURSOR " WS-ITEM " " WS-QTY
        END-IF
    END-PERFORM
    EXEC SQL CLOSE LINE-CUR END-EXEC
    MOVE WS-TOTAL TO LK-TOTAL-QTY
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
SQL-ERROR.
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
END PROGRAM SQL004.
"""

SQL005 = """\
* SQL005: AUDIT-INSERT: a line of the audit trail (Pro*COBOL).
IDENTIFICATION DIVISION.
PROGRAM-ID. SQL005.
DATA DIVISION.
WORKING-STORAGE SECTION.
    EXEC SQL INCLUDE SQLCA END-EXEC.
01  WS-SEQ            PIC 9(4).
01  WS-ORDER          PIC X(8).
01  WS-TEXT           PIC X(60).
LINKAGE SECTION.
01  LK-AUDIT-SEQ      PIC 9(4) VALUE 0.
01  LK-ORDER-ID       PIC X(8).
01  LK-AUDIT-TEXT     PIC X(60).
01  LK-SQLCODE        PIC S9(9) COMP.
PROCEDURE DIVISION USING LK-AUDIT-SEQ LK-ORDER-ID LK-AUDIT-TEXT
                         LK-SQLCODE.
    EXEC SQL WHENEVER SQLERROR GO TO SQL-ERROR END-EXEC
    MOVE LK-AUDIT-SEQ TO WS-SEQ
    MOVE LK-ORDER-ID TO WS-ORDER
    MOVE LK-AUDIT-TEXT TO WS-TEXT
    EXEC SQL
        INSERT INTO AUDIT_LOG (SEQ_NO, ORDER_ID, STATUS)
        VALUES (:WS-SEQ, :WS-ORDER, :WS-TEXT)
    END-EXEC
    EXEC SQL
        EXECUTE IMMEDIATE
            'DELETE FROM AUDIT_LOG WHERE SEQ_NO < 0'
    END-EXEC
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
SQL-ERROR.
    MOVE SQLCODE TO LK-SQLCODE
    GOBACK.
END PROGRAM SQL005.
"""

ORD011 = """\
* ORD011: AUDIT-FORMAT: the text of an audit line for an order.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD011.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  WS-MONEY          PIC X(16).
01  WS-TEXT           PIC X(60).
LINKAGE SECTION.
01  LK-ORDER-ID       PIC X(8).
COPY ORDHEAD.
01  LK-AUDIT-TEXT     PIC X(60).
PROCEDURE DIVISION USING LK-ORDER-ID ORD-HEADER LK-AUDIT-TEXT.
    CALL "UTIL003" USING ORD-TOTAL WS-MONEY
    MOVE SPACES TO WS-TEXT
    STRING "ORDER " LK-ORDER-ID " STATUS " ORD-STATUS
           " TOTAL " WS-MONEY
        INTO WS-TEXT
    END-STRING
    MOVE WS-TEXT TO LK-AUDIT-TEXT
    GOBACK.
END PROGRAM ORD011.
"""

ORD006 = """\
* ORD006: BUILD-REPORT: the report line of an order, or why not.
* COPY REPLACING ==:PFX:== BY ==RPT== gives RPT-MSG.
IDENTIFICATION DIVISION.
PROGRAM-ID. ORD006.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY MSGFMT REPLACING ==:PFX:== BY ==RPT==.
01  WS-MONEY          PIC X(16).
01  WS-MSG-CODE       PIC X(4).
01  WS-MSG            PIC X(40).
LINKAGE SECTION.
01  LK-REPORT-IN.
    05  LK-RPT-ORDER  PIC X(8).
    05  LK-RPT-NAME   PIC X(30).
    05  LK-RPT-AMOUNT PIC S9(7)V99 COMP-3.
    05  LK-RPT-STATUS PIC X(1).
    05  LK-RPT-REASON PIC X(4).
01  LK-REPORT-OUT     PIC X(100).
PROCEDURE DIVISION USING LK-REPORT-IN LK-REPORT-OUT.
    MOVE LK-RPT-REASON TO WS-MSG-CODE
    CALL "UTIL004" USING WS-MSG-CODE WS-MSG
    CALL "UTIL003" USING LK-RPT-AMOUNT WS-MONEY
    MOVE SPACES TO RPT-MSG
    STRING "ORDER " LK-RPT-ORDER " " LK-RPT-STATUS " "
           LK-RPT-NAME(1:20) " " WS-MONEY " " WS-MSG
        INTO RPT-MSG
    END-STRING
    MOVE RPT-MSG TO LK-REPORT-OUT
    GOBACK.
END PROGRAM ORD006.
"""

ORD001 = """\
* ORD001: ORD-MAIN, the Harbor Books batch: reads orders.dat,
* validates, prices, totals, discounts and checks stock; Pro*COBOL
* gives the customer, order, lines and audit; writes the report.

IDENTIFICATION DIVISION.
PROGRAM-ID. ORD001.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT ORDER-FILE ASSIGN TO "ORDERIN"
        ORGANIZATION IS LINE SEQUENTIAL.
    SELECT REPORT-FILE ASSIGN TO "REPORTOUT"
        ORGANIZATION IS LINE SEQUENTIAL.
FILE SECTION.
FD  ORDER-FILE.
01  ORDER-RAW         PIC X(80).
FD  REPORT-FILE.
01  REPORT-RAW        PIC X(100).
WORKING-STORAGE SECTION.
COPY CONST.
COPY ERRS.
COPY ORDHEAD.
COPY ORDLINE.
COPY LKAREA.
01  WS-LINE           PIC X(100).
01  WS-EOF            PIC X VALUE "N".
    88  AT-EOF        VALUE "Y".
01  WS-ITEM           PIC X(6).
01  WS-PRICE-TEXT     PIC X(8).
01  WS-PRICE REDEFINES WS-PRICE-TEXT PIC 9(6)V99.
01  WS-ORDER-COUNT    PIC 999 VALUE 0.
01  WS-REJECT-COUNT   PIC 999 VALUE 0.
PROCEDURE DIVISION.
MAIN-PARA.
    OPEN INPUT ORDER-FILE OUTPUT REPORT-FILE
    MOVE "HARBOR BOOKS - ORDER REPORT" TO WS-LINE
    WRITE REPORT-RAW FROM WS-LINE
    PERFORM UNTIL AT-EOF
        READ ORDER-FILE
            AT END
                MOVE "Y" TO WS-EOF
            NOT AT END
                PERFORM PROCESS-ORDER
        END-READ
    END-PERFORM
    PERFORM REPORT-FOOTER
    CLOSE ORDER-FILE REPORT-FILE
    DISPLAY "ORDERS " WS-ORDER-COUNT " REJECTED " WS-REJECT-COUNT
    STOP RUN.
PROCESS-ORDER.
    ADD 1 TO WS-ORDER-COUNT
    INITIALIZE ORD-HEADER ORD-LINES
    MOVE ORDER-RAW(1:8) TO ORD-ID
    MOVE ORDER-RAW(9:6) TO ORD-CUST-ID
    MOVE ORDER-RAW(15:2) TO ORD-STATE
    MOVE ORDER-RAW(17:1) TO ORD-CLASS
    MOVE ORDER-RAW(18:6) TO LINE-ITEM(1)
    MOVE ORDER-RAW(24:3) TO LINE-QTY(1)
    MOVE ORDER-RAW(27:8) TO WS-PRICE-TEXT
    MOVE WS-PRICE TO LINE-PRICE(1)
    MOVE ORDER-RAW(35:6) TO LINE-ITEM(2)
    MOVE ORDER-RAW(41:3) TO LINE-QTY(2)
    MOVE ORDER-RAW(44:8) TO WS-PRICE-TEXT
    MOVE WS-PRICE TO LINE-PRICE(2)
    MOVE 2 TO ORD-LINE-COUNT
    MOVE LINE-ITEM(1) TO WS-ITEM
    MOVE WS-ITEM(1:2) TO LINE-CATEGORY(1)
    MOVE LINE-ITEM(2) TO WS-ITEM
    MOVE WS-ITEM(1:2) TO LINE-CATEGORY(2)
    CALL "ORD002" USING ORD-HEADER ORD-LINES LK-REASON
    IF LK-REASON NOT = ERR-NONE
        MOVE "R" TO ORD-STATUS
        MOVE 0 TO ORD-TOTAL
        ADD 1 TO WS-REJECT-COUNT
        MOVE "UNKNOWN" TO LK-CUST-NAME
    ELSE
        MOVE "O" TO ORD-STATUS
        CALL "ORD003" USING ORD-HEADER ORD-LINES LK-RESULT
        CALL "ORD008" USING ORD-HEADER ORD-LINES LK-RESULT
        CALL "ORD004" USING ORD-HEADER LK-RESULT LK-DISCOUNT
        MOVE LK-TOTAL TO ORD-TOTAL
        CALL "ORD005" USING ORD-LINES LK-STOCK
        MOVE ORD-CUST-ID TO LK-CUST-ID
        CALL "SQL001" USING LK-CUST-ID LK-CUST-NAME LK-SQLCODE
        CALL "SQL003" USING ORD-ID ORD-CUST-ID ORD-TOTAL
            LK-SQLCODE
        CALL "SQL004" USING ORD-ID LK-TOTAL-QTY LK-SQLCODE
    END-IF
    CALL "ORD011" USING ORD-ID ORD-HEADER LK-AUDIT-TEXT
    ADD 1 TO LK-AUDIT-SEQ
    CALL "SQL005" USING LK-AUDIT-SEQ ORD-ID LK-AUDIT-TEXT
        LK-SQLCODE
    MOVE ORD-ID TO LK-RPT-ORDER
    MOVE LK-CUST-NAME TO LK-RPT-NAME
    MOVE ORD-TOTAL TO LK-RPT-AMOUNT
    MOVE ORD-STATUS TO LK-RPT-STATUS
    MOVE LK-REASON TO LK-RPT-REASON
    CALL "ORD006" USING LK-REPORT-IN LK-REPORT-OUT
    WRITE REPORT-RAW FROM LK-REPORT-OUT.
COPY FOOTER.
END PROGRAM ORD001.
"""

# The suites are written in lower case as the Micro Focus template has them, with $set case.
def suite(name, entries):
    return fixed([
        "$set case",
        f"program-id. {name}.",
        "data division.",
        "working-storage section.",
        'copy "mfunit.cpy".',
        "01  ws-amount         pic s9(7)v99 comp-3 value 0.",
        "01  ws-text           pic x(16).",
        "01  ws-code           pic x(4).",
        "01  ws-msg            pic x(40).",
        "01  ws-class          pic x(1).",
        "01  ws-subtotal       pic s9(7)v99 comp-3 value 0.",
        "01  ws-discount       pic s9(7)v99 comp-3 value 0.",
        "01  ws-state          pic x(2).",
        "01  ws-taxable        pic s9(7)v99 comp-3 value 0.",
        "01  ws-tax            pic s9(7)v99 comp-3 value 0.",
        "01  ws-ident          pic x(6).",
        "01  ws-digit          pic 9.",
        "procedure division.",
        "goback.",
    ] + entries + [
        f"end program {name}.",
    ])


def failure(msg):
    return [
        f'    call MFU-ASSERT-FAIL-Z using',
        f'        by reference z"{msg}"',
        "    goback returning 1",
    ]


TESTMATH = suite("TESTMATH", [
    'entry MFU-TC-PREFIX & "GoldDiscount".',
    '    move "G" to ws-class',
    "    move 200.00 to ws-subtotal",
    '    call "UTIL001" using ws-class ws-subtotal ws-discount',
    "    if ws-discount not = 20.00",
] + failure("gold discount of 200.00") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
    'entry MFU-TC-PREFIX & "StandardNoDiscount".',
    '    move "N" to ws-class',
    "    move 150.00 to ws-subtotal",
    '    call "UTIL001" using ws-class ws-subtotal ws-discount',
    "    if ws-discount not = 0",
] + failure("standard has no discount") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
    'entry MFU-TC-PREFIX & "CaliforniaTax".',
    '    move "CA" to ws-state',
    "    move 100.00 to ws-taxable",
    '    call "UTIL002" using ws-state ws-taxable ws-tax',
    "    if ws-tax not = 7.00",
] + failure("tax of California") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
    'entry MFU-TC-PREFIX & "OtherStateTax".',
    '    move "OR" to ws-state',
    "    move 100.00 to ws-taxable",
    '    call "UTIL002" using ws-state ws-taxable ws-tax',
    "    if ws-tax not = 5.00",
] + failure("tax of another state") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
])

TESTFMT = suite("TESTFMT", [
    'entry MFU-TC-PREFIX & "MoneyText".',
    "    move 1234.56 to ws-amount",
    '    call "UTIL003" using ws-amount ws-text',
    '    if ws-text not = "     $1,234.56"',
] + failure("money text") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
    'entry MFU-TC-PREFIX & "MessageOfCode".',
    '    move "E001" to ws-code',
    '    call "UTIL004" using ws-code ws-msg',
    '    if ws-msg(1:18) not = "CUSTOMER NOT FOUND"',
] + failure("message of E001") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
    'entry MFU-TC-PREFIX & "CheckDigit".',
    '    move "C00001" to ws-ident',
    '    call "UTIL005" using ws-ident ws-digit',
    "    if ws-digit not = 9",
] + failure("check digit of C00001") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
])

TESTORD = fixed([
    "$set case",
    "program-id. TESTORD.",
    "data division.",
    "working-storage section.",
    'copy "mfunit.cpy".',
    "copy ORDHEAD.",
    "copy ORDLINE.",
    "copy LKAREA.",
    "procedure division.",
    "goback.",
    'entry MFU-TC-PREFIX & "ValidOrder".',
    "    initialize ord-header ord-lines",
    '    move "ORD90001" to ord-id',
    '    move "C00001" to ord-cust-id',
    '    move "CA" to ord-state',
    '    move "G" to ord-class',
    '    move "BK0001" to line-item(1)',
    "    move 3 to line-qty(1)",
    "    move 25.00 to line-price(1)",
    '    move "ST0002" to line-item(2)',
    "    move 2 to line-qty(2)",
    "    move 4.50 to line-price(2)",
    '    call "ORD002" using ord-header ord-lines lk-reason',
    '    if lk-reason not = "0000"',
] + failure("a valid order was rejected") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
    'entry MFU-TC-PREFIX & "UnknownState".',
    "    initialize ord-header ord-lines",
    '    move "ORD90002" to ord-id',
    '    move "C00001" to ord-cust-id',
    '    move "ZZ" to ord-state',
    '    move "G" to ord-class',
    '    move "BK0001" to line-item(1)',
    "    move 1 to line-qty(1)",
    "    move 25.00 to line-price(1)",
    '    move "ST0002" to line-item(2)',
    "    move 1 to line-qty(2)",
    "    move 4.50 to line-price(2)",
    '    call "ORD002" using ord-header ord-lines lk-reason',
    '    if lk-reason not = "E004"',
] + failure("the state ZZ is not served") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
    'entry MFU-TC-PREFIX & "PricedWithPromo".',
    "    initialize ord-header ord-lines",
    '    move "ORD90003" to ord-id',
    '    move "BK" to line-category(1)',
    "    move 3 to line-qty(1)",
    "    move 25.00 to line-price(1)",
    '    move "ST" to line-category(2)',
    "    move 2 to line-qty(2)",
    "    move 4.50 to line-price(2)",
    '    call "ORD003" using ord-header ord-lines lk-result',
    "    if line-amount(1) not = 50.00",
] + failure("three books for the price of two") + [
    "    end-if",
    "    if line-amount(2) not = 9.00",
] + failure("line two") + [
    "    end-if",
    "    goback returning MFU-PASS-RETURN-CODE.",
    "end program TESTORD.",
])

# ---------------------------------------------------------------- input and data

ORDERS = [
    # order id, cust id, state, class, item1, qty1, price1 (6.2 digits), item2, qty2, price2
    ("ORD00001", "C00001", "CA", "G", "BK0001", "003", "00002500", "ST0002", "002", "00000450"),
    ("ORD00002", "C00002", "NY", "S", "BK0003", "001", "00001800", "GM0004", "001", "00004200"),
    ("ORD00003", "C00003", "TX", "N", "ST0001", "005", "00000225", "BK0002", "002", "00001500"),
    ("ORD00004", "C00004", "WA", "G", "GM0001", "001", "00006000", "BK0001", "006", "00002500"),
    ("ORD00005", "C00001", "ZZ", "G", "BK0001", "001", "00002500", "ST0002", "001", "00000450"),
    ("ORD00006", "C00002", "WA", "S", "BK0002", "003", "00001500", "ST0002", "010", "00000450"),
]

# What SQL001 gives for each execution: the five accepted orders, in order.
SQL001_NAMES = ["ALICE MARTIN", "BOB WILSON", "CAROL TAN", "DAVID LEE", "BOB WILSON"]

# What SQL004 opens a cursor on for each accepted order: its two lines.
SQL004_ROWS = [
    [["BK0001", 3], ["ST0002", 2]],
    [["BK0003", 1], ["GM0004", 1]],
    [["ST0001", 5], ["BK0002", 2]],
    [["GM0001", 1], ["BK0001", 6]],
    [["BK0002", 3], ["ST0002", 10]],
]


def orders_dat():
    lines = []
    for oid, cid, st, cls, i1, q1, p1, i2, q2, p2 in ORDERS:
        line = f"{oid}{cid}{st}{cls}{i1}{q1}{p1}{i2}{q2}{p2}"
        assert len(line) == 51
        lines.append(line.ljust(80))
    return "\n".join(lines) + "\n"


def ord001_input():
    out = [
        "# What run --input gives the Harbor Books batch (docs/using/input/README.md).",
        "# The files are from the folder of this file; the SQL answers are for a database which",
        "# is not there, one for each execution.",
        "format = 1",
        'name = "Harbor Books: six orders, one rejected"',
        "other-sql = { sqlcode = 0 }",
        "",
        "[files]",
        'ORDERIN = "../data/orders.dat"',
        'REPORTOUT = "../out/report.txt"',
        "",
    ]
    for name in SQL001_NAMES:
        out += [
            "[[sql]]",
            'statement = "SELECT CUST_NAME INTO :WS-NAME FROM CUSTOMER WHERE CUST_ID = :WS-CUST"',
            f'rows = [["{name}"]]',
            "",
        ]
    for rows in SQL004_ROWS:
        cells = ", ".join(f'["{item}", {qty}]' for item, qty in rows)
        out += [
            "[[sql]]",
            'statement = "OPEN LINE-CUR"',
            f"rows = [{cells}]",
            "",
        ]
    return "\n".join(out)


COBALTITE_TOML = """\
# Harbor Books order batch: what Cobaltite reads for this project.
[project]
name = "harbor-orders"
sources = ["src"]

[source]
format = "fixed"
dialect = "mf"
sql = "oracle"
# The platform, which the ends of the lines of LINE SEQUENTIAL files depend on (platform.toml).
rules = ["platform.toml"]

[copybooks]
paths = ["copy"]
expand = true

[lint]
# Two style rules of the linter which the code follows on purpose: scopes end with the next
# statement, not END-CALL and the like; and LKAREA has the parameters of all CALLs, of which each
# program uses its own.
rules = { "lint.scope.implicit-end" = "off", "lint.data.unreferenced" = "off" }
"""

PLATFORM_TOML = """\
# The platform the batch is made for: UNIX, where lines of LINE SEQUENTIAL files end with x"0A" and a
# x"0D" before it is data (BKFHFHORGSS005), so data/*.dat stays LF in every checkout (.gitattributes);
# without a platform such files are neither read nor written (docs/execution/semantic-rules.md).
format = 1
name = "harbor-orders"
extends = ["MF"]
platform = "unix"
"""

README = """\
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
"""


def project():
    files = {}
    files["cobaltite.toml"] = COBALTITE_TOML
    files["platform.toml"] = PLATFORM_TOML
    files["README.md"] = README
    files["copy/CONST.cpy"] = copybook(CONST.splitlines())
    files["copy/ERRS.cpy"] = copybook(ERRS.splitlines())
    files["copy/ORDHEAD.cpy"] = copybook(ORDHEAD.splitlines())
    files["copy/ORDLINE.cpy"] = copybook(ORDLINE.splitlines())
    files["copy/CUSREC.cpy"] = copybook(CUSREC.splitlines())
    files["copy/LKAREA.cpy"] = copybook(LKAREA.splitlines())
    files["copy/MSGFMT.cpy"] = copybook(MSGFMT.splitlines())
    files["copy/TAXRATE.cpy"] = copybook(TAXRATE.splitlines())
    files["copy/FOOTER.cpy"] = copybook(FOOTER.splitlines())
    programs = {
        "src/common/UTIL001.cbl": UTIL001,
        "src/common/UTIL002.cbl": UTIL002,
        "src/common/UTIL003.cbl": UTIL003,
        "src/common/UTIL004.cbl": UTIL004,
        "src/common/UTIL005.cbl": UTIL005,
        "src/batch/ORD001.cbl": ORD001,
        "src/batch/ORD002.cbl": ORD002,
        "src/batch/ORD003.cbl": ORD003,
        "src/batch/ORD004.cbl": ORD004,
        "src/batch/ORD005.cbl": ORD005,
        "src/batch/ORD006.cbl": ORD006,
        "src/batch/ORD007.cbl": ORD007,
        "src/batch/ORD008.cbl": ORD008,
        "src/batch/ORD009.cbl": ORD009,
        "src/batch/ORD010.cbl": ORD010,
        "src/batch/ORD011.cbl": ORD011,
        "src/sql/SQL001.cbl": SQL001,
        "src/sql/SQL002.cbl": SQL002,
        "src/sql/SQL003.cbl": SQL003,
        "src/sql/SQL004.cbl": SQL004,
        "src/sql/SQL005.cbl": SQL005,
    }
    for name, text in programs.items():
        files[name] = fixed(text.splitlines())
    files["src/tests/TESTMATH.cbl"] = TESTMATH
    files["src/tests/TESTFMT.cbl"] = TESTFMT
    files["src/tests/TESTORD.cbl"] = TESTORD
    files["input/ORD001.toml"] = ord001_input()
    files["data/orders.dat"] = orders_dat()
    return files


def write(folder, files):
    folder = Path(folder)
    for name, text in files.items():
        p = folder / name
        p.parent.mkdir(parents=True, exist_ok=True)
        # The bytes as they are, LF alone: the sample runs with `platform = "unix"`, where a CR before
        # the LF would be data of the line (BKFHFHORGSS005).
        assert "\r" not in text, name
        p.write_bytes(text.encode("utf-8"))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--out", help="where to write the project")
    ap.add_argument("--check", action="store_true", help="the committed sample is what this writes")
    args = ap.parse_args()
    files = project()
    if LONG:
        print("\n".join(LONG), file=sys.stderr)
        return 1
    if args.check:
        bad = []
        for name, text in files.items():
            p = SAMPLE / name
            if not p.exists() or p.read_bytes() != text.encode("utf-8"):
                bad.append(name)
        have = {str(p.relative_to(SAMPLE)).replace("\\", "/") for p in SAMPLE.rglob("*") if p.is_file()} if SAMPLE.exists() else set()
        bad += sorted(have - set(files))
        if bad:
            print("the sample differs: " + ", ".join(bad), file=sys.stderr)
            return 1
        print(f"{len(files)} files")
        return 0
    if not args.out:
        ap.print_help()
        return 2
    write(args.out, files)
    print(f"{len(files)} files in {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
