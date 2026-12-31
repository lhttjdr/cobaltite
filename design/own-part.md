# The reference modification which is the operand's own

Which part, and which function, belongs to an operand, and which only stands in one of its subscripts or arguments. One question, with one function for all places in `cobaltite-semantics`. Cases: [cases/own-part.tsv](cases/own-part.tsv).

## Purpose and limits

- A reference modification belongs to the identifier which it follows, and is evaluated after the subscripts of that (HRLHLHCLANU045F005; Enterprise COBOL 6.4 Language Reference, PDF p. 104). So `T (FUNCTION NUMVAL (P (1:1)))` is the whole element of T, with the class and length of T; the part is one of P.
- **The rule for every statement and kind of item: the answer is that of the plain form, `T (I)` or `T (FUNCTION NUMVAL (Q))`.** What the plain form runs, runs; what it is refused for, or what `check` tells of it, holds here too, whatever ran before by accident.
- IBM: the format of a subscript has no function (Enterprise COBOL 6.4 Language Reference, PDF p. 102). That Cobaltite takes one there is ours, and not a matter of this page.
- For all dialects, as the function reads only the tree. No rule file and no directive counts.
- Not here: what the name of an operand is (`own_name`, [format-lint](format-lint.md)), whether a dialect takes a function in a subscript, and new findings on parts.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `syntax.rs` of cobaltite-semantics: `own_below`, `own_part`, `has_part` | the question | all places below |
| `types.rs`, `prototypes.rs` | class and length of an operand. Their problems also stop `run`, compiled programs and Java (`errors` of `crates/cobaltite-ir/src/prototypes.rs`) | all ways, check, lint |
| `calls.rs`, `given.rs`, `uses.rs` | arguments, names of programs, bytes used, what a routine reaches | check, lint, graph |
| `texts.rs` | the text of dynamic SQL | `cobaltite sql`, the desktop application |

## The function

```rust
/// The first node with one of these names which belongs to the operand itself: not one in a subscript, in an argument of a function or method,
/// or in the reference modification.
pub(crate) fn own_below(node: &Rc<Tree>, names: &[&str]) -> Option<Rc<Tree>>
/// The reference modification of the operand itself.
pub(crate) fn own_part(node: &Rc<Tree>) -> Option<Rc<Tree>>
pub(crate) fn has_part(node: &Rc<Tree>) -> bool
```

1. `own_below` goes through the children in their order. A child with one of `names` is the answer. A child of the list `WITHIN` is passed over with all that is in it: `subscript`, `qualifiedSubscript`, `plainSubscript`, `argument`, `managedArguments`, `referenceModifier`. Into any other child it goes on.
2. The name is compared before the list, so `referenceModifier` can be asked for. The grammar makes no node of `qualifiedSubscript` and `plainSubscript` at present (`Cobol.kg`, private definitions): what they have is `subscript`.
3. `own_part` is `own_below (node, ["referenceModifier"])`, and `has_part` is `own_part (node).is_some ()`. It exists once.

Why `argument` is in the list and `function` is not:

- `FUNCTION TRIM (A) (1:3)` has its part beside the node `function`, and a function without the word FUNCTION has it inside `functionWithoutKeyword`, behind the arguments. Both are found this way without a case of their own (OWP-057).
- `T (I (1) + 1)` is read as `functionWithoutKeyword` by the grammar. `table_elements.rs` makes it an element with subscripts before anything here asks.

## Places

| Place | Asks | Rows |
| --- | --- | --- |
| `types.rs`, `operand` | `own_part`; the length is that of this part | OWP-001 to 009, 011 to 015, 060 to 091 |
| `types.rs`, `local_of` | `has_part` | no effect |
| `types.rs`, `initialize` | `has_part` | OWP-016, 017 |
| `types.rs`, `is_number`: the class of an argument of `UPPER-CASE`, `REVERSE` and the like by its own function | `own_below (argument, &["function", "functionWithoutKeyword"])`. An item written with `::` comes here, as `sole` does not know it | OWP-092 |
| `prototypes.rs`, `given`, `COMPUTED` | `own_below (&identifier, &COMPUTED)`. USING and RETURNING come here, of a CALL with a call prototype and of one by the header of the program (`prototypes/called_as.rs`) | OWP-018, 020 to 039 |
| `prototypes.rs`, `given`, the part | `own_part` | OWP-025, 027, 028, 036 to 039 |
| `calls.rs`, `misused`: `is_text`, `is_whole` | `has_part` | OWP-040, 041 |
| `calls.rs`, `arguments` | `has_part`. It gives `size`, `room` and `number` of the argument, which are read by `misused` (faults of the library routines by size, length and flags), by the comparison with the parameter (bytes, form, decimals, byte order) and by the remark on the description of an argument of a routine | OWP-042 to 044, 093 to 095 |
| `calls.rs`, `in_item`, and `values` for a MOVE to the name | `has_part` | OWP-045, 046 |
| `given.rs`, `bytes_of` | `own_part`. The node can be an `arg` or a `lengthOf`; `own_below` goes through both | OWP-047 to 049 |
| `uses.rs`, `says_part` | see below | OWP-050 to 053 |
| `texts.rs`, `value`: the function | `own_below (node, &["function", "functionWithoutKeyword"])` | OWP-055 |
| `texts.rs`, `value`: the part, twice | `own_part` | OWP-054 to 056 |
| `texts.rs`, `change`, twice | `own_part`, `has_part` | no effect |
| `resolve.rs`, `screen_dereference` | `own_part`. The subscripts are walked before it, so nothing is read twice | OWP-058 |

`says_part` goes up from a name. It looks at the nodes of `path (node)` from the name to the statement and ends at the first one of the list `WITHIN`, which is shared with `own_below`. An identifier before that with `has_part` makes the answer yes. So:

- L in `T OF L (1:1)` and in `L (1:1)`: yes.
- L in `X2 (L) (1:1)`, in `B (L:1)` and in `FUNCTION TRIM (L) (1:1)`: no. The number, or the argument, is read whole.

No place of `cobaltite-semantics` asks `first_below (…, "referenceModifier")`.

## Places which stay

| Place | Why |
| --- | --- |
| `graph/src/data.rs` `whole`, `graph/src/address.rs`, `ir/src/cics.rs` | they ask for a subscript in the same condition, or the item is in a table, so the answer is the same |
| `ir/src/one_storage.rs` `how` | ADDRESS OF a record; one with subscripts gives the same result by each way |
| `ir/src/operands.rs`, `functions.rs`, `booleans.rs`, `debugging.rs`, `currency.rs`, `activations.rs`, `graph/src/shared.rs`, `pro_cobol.rs`, `table_elements.rs`, `parts.rs`, `user_functions.rs` | they ask the direct child |
| `overlaps.rs`, `forbidden.rs`, `counts.rs`, `registers.rs` | they go up from a name and stop at a subscript, or ask only for a name which is written to, which is never in a subscript |
| `first_below (…, "subscript")` in `calls.rs`, `given.rs`, `prototypes.rs`, `texts.rs` | asked only where there is no part, or where a subscript in the start of the part makes the text or length unknown anyway |

## Decisions

- **The lowering needs no change.** It asks the direct child, and executes the operand as it does with `T (2)`: the same operand written `G::T (…)`, which `types.rs` does not look at, runs right in all three ways (OWP-010). An argument with a prototype is passed by the code of a CALL without one (`prototyped_argument`).
- **IBM keeps its refusal of an expression with a function as a subscript** (OWP-008); only the wrong message beside it goes.
- **A part of the operand itself is still a part** when a subscript has one too, and its own length counts, not that of the inner one (OWP-009, 012, 014, 027, 049, 051).
- **A function or a length in the operand's own part does not make the operand a function** (OWP-036 to 039). `own_below` passes over `referenceModifier` when it is asked for `COMPUTED`, and `length_of_part` finds the bytes: with an integer as the length they are known, whatever the start is; with a function as the length its value is not known before the run, and with `LENGTH OF` or `FUNCTION LENGTH` as the length Cobaltite does not work it out yet (OWP-039). The result is that of the same part with an item N.
- Ruled out: a second function for functions without FUNCTION, and a stop at `function`, which needs one.

## What changes for users

Affected are only programs with a reference modification within a subscript, and a `CALL` with a prototype whose argument has a function or a length in its subscript or part.

**Programs which were refused run** (OWP-001 to 007, 018, 020 to 024, 028, 030, 032, 033, 035, 036, 060 to 068, 092, 094): arithmetic, `PERFORM TIMES` and `VARYING`, `GO TO DEPENDING ON`, `SET UP BY`, `POINTER` and `COUNT IN`, `INSPECT`, `SET` of pointers. cobc 3.2 takes all of these without a prototype.

**Programs which ran by accident stop before the run**, as the plain form does. cobc 3.2 refuses those marked GC too.

| Dialects | Statement | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- | --- |
| MF, IBM, GC | `MOVE` of a number or an edited item to an item `PIC A`, and back (OWP-070) | ran: `001` | `T (…) is numeric, so it cannot be moved to AA, which is alphabetic` | describe `AA` with `PIC X`, or move over an item `PIC X` |
| MF, IBM, GC | `MOVE` of a number, `12`, `-1`, `ZERO` or an edited item to an element `PIC A`, and of that to a number (OWP-071) | ran, or stopped at the `MOVE` | `N is numeric, so it cannot be moved to AL (…), which is alphabetic` | describe `AL` with `PIC X`; `FUNCTION NUMVAL (AL (…))` for the number |
| IBM; GC to and from `PIC A` only | `MOVE` with an element of `USAGE INDEX` (OWP-072) | ran | `IDX (…) is an index, so it cannot be moved to TX` | `SET J TO IDX (…)`, then `SET N TO J` |
| MF, IBM | `UPPER-CASE`, `REVERSE`, `TRIM` of a number of `USAGE DISPLAY` (OWP-073) | ran | `T (…) is a number, but the argument of UPPER-CASE has to be of letters or other characters` | move the number to an item `PIC X`, and take the function of that |
| MF | `STRING … INTO` a group (OWP-074) | ran | `GR (…) is a group, but the target of STRING has to be an elementary alphanumeric item (HRLHLHPDFC07)` | name an item of the group, or a part, `GR (…) (1:4)` |

**`check` ends with status 1 where it ended with 0**, for the statements above and for these. Their run is as before: it was refused already, or, for text moved to a number, it gives its warning.

| Dialects | What is told | Rows | What to do |
| --- | --- | --- | --- |
| MF | `"ab" does not represent an integer, so zero is moved to T (HRLHLHPDFA02)`, for `MOVE` and `INITIALIZE` | OWP-013, 016, 082 | move ZERO, or a number |
| MF, IBM, GC | `MOVE` and `SET` of a pointer, `MOVE` of an index; IBM and GC: comparison of both with a text or number, MF: of an index with a text | OWP-080, 085, 087 | `SET`, and a comparison with another pointer or index |
| IBM, GC; MF to and from `PIC A` | `MOVE` of a number with decimals or in floating point to characters; IBM: comparison of a number with an item `PIC X` | OWP-081, 085 | an integer of `USAGE DISPLAY`, or an edited item |
| IBM, GC; MF for pointers and indexes | `STRING` of an item which is not of `USAGE DISPLAY` (in GC `STRING DELIMITED BY` takes a `COMP-5` number without a sign) | OWP-083 | move it to an item of `USAGE DISPLAY` |
| MF, IBM, GC | `INSPECT … REPLACING ALL "a" BY X (…)` of another length | OWP-084 | texts of the same length |
| MF, IBM | the functions above with a number of any usage | OWP-086 | an item `PIC X` |
| IBM, GC | `MOVE SPACES` to a numeric-edited item | OWP-088 | `MOVE ZERO`, or an item `PIC X` |
| MF, IBM, GC | `LN (…) is binary, but L of S is DISPLAY` | OWP-043 | describe L as LN is |
| MF, IBM, GC | `T (…) has 0 decimals, but L of S has 1`; `S uses 12 bytes of L, but X (…) has only 3 bytes` | OWP-095 | describe the argument as L is |
| MF | `CALL "CBL_CHECK_FILE_EXIST" with an item for file-details which is shorter than its 16 bytes`, and the like for each routine with a size on its page | OWP-093 | an item of that length |
| MF, IBM, GC | `S uses 7 bytes of L, but A has only 5 bytes` | OWP-050, 052, 053 | make A as long as L |

**Remarks** are those of the plain form (OWP-011, 012, 014, 015, 042, 045, 047 to 049, 090): some go, some come, with status 0.

**The guide** has a section "A reference modification within a subscript" in `docs/using/other-results.md`, with a line in its table, for what runs and what stops, and one in `docs/using/lint.md` for what `check` tells (en, zh, ja). They have the tables above and, for each line of the first one, a program to copy. A test runs the programs, compares the messages, and runs what the last column says.

## Tests

| Rows | Test |
| --- | --- |
| OWP-001 to 010, 017, 018, 020 to 039, 060 to 074, 092, 094 | `own_part_cases.txt`, run in three ways by `call_cases.rs::own_part_cases`; a case for each dialect named. `lint.rs::own_part_checks` runs `check` on them too |
| OWP-011 to 017, 040 to 053, 058, 093 to 095 | `own_part_checks.txt`: all that `check` tells, its status, and the same with `lint`, by `lint.rs::own_part_checks`; OWP-047 and 048 also with `analyze` there |
| OWP-060 to 091 | `crates/cobaltite-semantics/tests/types.rs` with `own_part_pairs.tsv`: 101 statements with 13 kinds in three dialects. The findings with a part in the subscript are those of the plain form, but for the text of the subscript, with the same certainty; the pairs of each row are counted |
| OWP-054 to 056 | `crates/cobaltite-semantics/tests/dataflow.rs`; OWP-054 with `cobaltite sql` too |
| OWP-057 | unit tests in `syntax.rs`: each form with its part, and each node of `WITHIN` |
| OWP-043, 050, 070 to 074 | `lint.rs`, the programs of both sections of the guide in three languages |

## Known limits

- A part whose length is `LENGTH OF` or `FUNCTION LENGTH` of an item has a length which is known by the page, and Cobaltite does not work it out yet: it is refused as not known before the run (OWP-039), as `known_number` has integers and constants of level 78 only.
- `local_of` of `types.rs` takes the local item in `FUNCTION ABS (D)` for the operand. No wrong finding by it is known.
- The size of an argument which is a part is not compared with the parameter (OWP-044).
