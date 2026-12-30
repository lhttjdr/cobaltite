# T1193: text for the guide, in the commits of the code

No program which runs today stops, but for the graph and the words nothing changes for those.

| Page (en, zh, ja) | Change |
| --- | --- |
| docs/using/program-names.md, "ADDRESS OF PROGRAM" | "It is a value for `SET` and conditions" gets "for `EVALUATE`, as subject or after `WHEN`, and after `BY` of `INITIALIZE … REPLACING PROGRAM-POINTER`". zh: "也可作 `EVALUATE` 的主体或写在 `WHEN` 之后，以及 `INITIALIZE … REPLACING PROGRAM-POINTER` 的 `BY` 之后". ja: "`EVALUATE` の主体や `WHEN` の後ろ、`INITIALIZE … REPLACING PROGRAM-POINTER` の `BY` の後ろにも書ける" |
| docs/using/data-descriptions.md, "What Cobaltite does not do yet" (35 to 40) | The part on INITIALIZE goes to the table above it as valid: "`INITIALIZE` of a group leaves an item of a type with `CONSTANT` as it is (HRLHLHPDF90B)". In the row of line 16 "of a group with it" gets "but by `INITIALIZE`" |
| the same page | "`01 CONSTANT` is an item without a name from level 21 on: the word is reserved (fac1742952204520). Give the item another name, or write `$SET REMOVE"CONSTANT"` before the program", with the message and an example; a test runs both |
| docs/using/input/openesql.md, line 125 | "The parameters of `CALL` and `EXECSP` can stand in parentheses or without them (dbesql.htm of Net Express 5.1)". zh: "`CALL` 和 `EXECSP` 的参数可以写在括号内，也可以不写括号". ja: "`CALL` と `EXECSP` のパラメーターは括弧に入れても入れなくてもよい" |
| docs/dialects/compatibility/README.md 182, 971; compatibility-notes/diagrams.md | ADDRESS OF PROGRAM in EVALUATE and INITIALIZE; INITIALIZE with a constant |
| design rows | CALLS-1054, PGA-052, PGA-134, DAT-637, DAT-638 become ok with their results; DAT-542 becomes `refused` at the latest level (DAT-925) |

`Changed-results:` lines for the commit: `Changed-results: data_cases.txt::DAT-542, program_address_cases.txt::PGA-052, program_address_cases.txt::PGA-134 (MF): the word CONSTANT from level 21 is told with the table and REMOVE; ADDRESS OF PROGRAM is parsed in EVALUATE and INITIALIZE (docs/using/data-descriptions.md, docs/using/program-names.md)`.
