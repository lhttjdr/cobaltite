# T1328 S1: what the guide has to say (en; zh and ja the same, in the same commit as the code)

| Place | Now | Then |
| --- | --- | --- |
| `docs/using/calls.md:30` (table of messages; zh, ja line 30) | "`…, which is a parameter of a method`, or `…, and the parameter … of the method has the same storage`" for every dialect | the last two with "(Micro Focus)" behind them |
| `docs/using/calls.md:726` (zh, ja 738) | "With RECURSIVE, THREAD and in a method the Language Reference gives it none either, but Cobaltite still keeps it" | stays: it is about an item which is no parameter |
| `docs/using/calls.md:735` (zh, ja 747) | "a parameter of a method: … With Micro Focus write …; with IBM use a LINKAGE record which is no parameter" | "for Micro Focus, a parameter of a method: … Write `SET ADDRESS OF A`, and B follows (not in Java yet, see below)"; the part on IBM goes |
| `docs/using/calls.md:736` (zh, ja 748) | "an item whose storage is a parameter of a method which itself has `REDEFINES`" | "for Micro Focus, …" |
| behind `docs/using/calls.md:736` | - | the new part below |
| `docs/using/other-results.md`, the table | - | the first and the third line of "Who is affected", linked to the new part |
| `address_beside_parameters.rs::the_guide_on_setting_the_address_of_a_redefining_item_p443` | the messages of the page | stay: they are still in it, for Micro Focus |
| `docs/dialects/compatibility/README.md:1241`, `:1353` | classes of IBM in Java: not | still true |

## New part, `### The address of a parameter of an IBM method`, anchor `address-of-a-parameter-of-an-ibm-method`

**In a method of an IBM class a parameter has the value of its argument from the start of each `INVOKE` on, in storage of its own, also if the method uses `ADDRESS OF` it** (Enterprise COBOL 6.4 Language Reference, pp. 262 and 364: "only a temporary copy"). `ADDRESS OF` it is not NULL. After `SET ADDRESS OF` it is at the new address until the method ends; the next `INVOKE` has its argument again (p. 18). This holds for `run`; compiled programs and Java do not do classes of IBM.

Example: the program of CALLS-2105 (`IF ADDRESS OF A = NULL SET ADDRESS OF A TO ADDRESS OF W`), then what `cobaltite run --dialect IBM` shows, then the changed line of CALLS-2105-remedy with its result. The test takes program and output from the page in the three languages, and changes the line as the page says.

| Who is affected (IBM, a method with `ADDRESS OF` a parameter, or of an item with its storage) | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| Any use of `ADDRESS OF` it | the value of the argument was written over the first item of the method's `LOCAL-STORAGE` or `WORKING-STORAGE`, without a message; or the run stopped with `A is used, but it has no address` | the item keeps its value, and A has the argument | nothing; check the data which such a run wrote |
| `IF ADDRESS OF A = NULL SET ADDRESS OF A TO ADDRESS OF W` | true: A was W | not true: A is the argument | if A is to be W, write the `SET` without the `IF` |
| The parameter B redefines A, and A, or D which redefines A too, is used as data behind `IF ADDRESS OF D = NULL … ELSE` | true, so the use was never reached, or the run stopped there | refused before the run: `not supported: D, as it does not have storage of its own, nor is it a parameter` (p. 264) | use B, or write `SET ADDRESS OF D TO ADDRESS OF B` before it |
| `SET ADDRESS OF` B which redefines the parameter A, or of an item beside the parameter which redefines it | refused: `not supported yet: setting the address of B, …` | runs | nothing |
