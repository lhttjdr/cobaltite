# T1193: text for the guide, in the commits of the code

No program which runs today stops, but for the graph and the words nothing changes for those.

| Page (en, zh, ja) | Change |
| --- | --- |
| docs/using/program-names.md, "ADDRESS OF PROGRAM" | "It is a value for `SET` and conditions" gets "for `EVALUATE`, as subject or after `WHEN`, and after `BY` of `INITIALIZE … REPLACING PROGRAM-POINTER`". zh: "也可作 `EVALUATE` 的主体或写在 `WHEN` 之后，以及 `INITIALIZE … REPLACING PROGRAM-POINTER` 的 `BY` 之后". ja: "`EVALUATE` の主体や `WHEN` の後ろ、`INITIALIZE … REPLACING PROGRAM-POINTER` の `BY` の後ろにも書ける" |
| the same page, "Not yet, and refused before the run" | "in `EVALUATE P WHEN`" removed in en, zh, ja (it now runs) |
| docs/using/data-descriptions.md, "What Cobaltite does not do yet" (35 to 40) | The part on INITIALIZE goes to the table above it as valid: "`INITIALIZE` of a group leaves an item of a type with `CONSTANT` as it is (HRLHLHPDF90B)". In the row of line 16 "of a group with it" gets "but by `INITIALIZE`" |
| the same page, table row and "These run" bullet | The row "`INITIALIZE` of a group with an item of an elementary type with `CONSTANT` and another item which shares its storage" (`V0 PIC X`, `V1 REDEFINES V0 USAGE T`, `V2 PIC X`) with the message `V0 cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change` and the remedy "Leave `CONSTANT` out of the type, or initialize the items beside `V1` one by one (`V2`)". The heading says elementary type and points a group type to `UDT075`; the bullet says a group type is refused as `UDT075` |
| the same page, "An item with the name CONSTANT" | A bullet tells that `--dialect MF` with `--rules` of an older release still reserves the word and tells the message, while `--dialect MF:VC-2.3` runs; en, zh, ja |
| the same page | "`01 CONSTANT` is an item without a name from level 21 on: the word is reserved (fac1742952204520). Give the item another name, or write `$SET REMOVE"CONSTANT"` before the program", with the message and an example; a test runs both |
| docs/using/input/openesql.md, line 125 | "The parameters of `CALL` and `EXECSP` can stand in parentheses or without them (dbesql.htm of Net Express 5.1)"; then narrowed for other precompilers: a `CALL` with a host variable and without parentheses with Db2, HiRDB, Pro*COBOL and without a precompiler needs them; a `CALL` without a host variable (`CALL P 5`, `CALL P CURSOR`) is sent as written (OES-101). zh and ja the same |
| docs/dialects/compatibility/README.md 182, 971; compatibility-notes/diagrams.md | ADDRESS OF PROGRAM in EVALUATE and INITIALIZE; INITIALIZE with a constant |
| design rows | CALLS-1054, PGA-052, PGA-134, DAT-637, DAT-638 become ok with their results; DAT-542 becomes `refused` at the latest level (DAT-925) |
| docs/using/data-descriptions.md, CONSTANT below level 01 | The row says "with a name" and the run bullet tells `05 CONSTANT PIC X VALUE "Q"` at level 21 on has no name and is no constant, and `INITIALIZE G WITH FILLER` initializes it as FILLER; en, zh, ja |
| docs/using/input/openesql.md, ODBC Refused and Who is affected | Text after the parameters through ODBC (`CALL P (1) FOO`, `CALL P WITH FOO`, `EXECSP P (:N) FOO`) is refused with the CALL or EXECSP message; older builds ran and got `{call P WITH FOO()}`; remedy and that an answer in the description still sends text (OES-102); en, zh, ja |

`Changed-results:` lines for the commit: `Changed-results: data_cases.txt::DAT-542, program_address_cases.txt::PGA-052, program_address_cases.txt::PGA-134 (MF): the word CONSTANT from level 21 is told with the table and REMOVE; ADDRESS OF PROGRAM is parsed in EVALUATE and INITIALIZE (docs/using/data-descriptions.md, docs/using/program-names.md)`.
