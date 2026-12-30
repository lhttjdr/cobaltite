# The reference modification which is the operand's own

Which part, and which function, belongs to an operand, and which only stands in one of its subscripts or arguments. One question, with one function for all places in `cobaltite-semantics`. Cases: [cases/own-part.tsv](cases/own-part.tsv).

State: not in the code yet. Rows which are wrong today are `defect`; rows `no-test` are right today and have to stay so.

## Purpose and limits

- A reference modification belongs to the identifier which it follows, and is evaluated after the subscripts of that (HRLHLHCLANU045F005; Enterprise COBOL 6.4 Language Reference, PDF p. 104). So `T (FUNCTION NUMVAL (P (1:1)))` is the whole element of T, with the class and length of T; the part is one of P.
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
2. The name is compared before the list, so `referenceModifier` can be asked for.
3. `own_part` is `own_below (node, ["referenceModifier"])`, and `has_part` is `own_part (node).is_some ()`. It exists once.

Why `argument` is in the list and `function` is not:

- `FUNCTION TRIM (A) (1:3)` has its part beside the node `function`, and a function without the word FUNCTION has it inside `functionWithoutKeyword`, behind the arguments. Both are found this way without a case of their own (OWP-057).
- `T (I (1) + 1)` is read as `functionWithoutKeyword` by the grammar. `table_elements.rs` makes it an element with subscripts before anything here asks.

## Places

| Place | Asks today | Asks then | Rows |
| --- | --- | --- | --- |
| `types.rs`, `operand` | `first_below (…, "referenceModifier")` | `own_part`; the length is that of this part | OWP-001 to 009, 011 to 015 |
| `types.rs`, `local_of` | the same, behind the question for a subscript | `has_part` | no effect |
| `types.rs`, `initialize` | the same | `has_part` | OWP-016, 017 |
| `prototypes.rs`, `given`, `COMPUTED` | any function, address or length below the identifier | `own_below (&identifier, &COMPUTED)`. USING and RETURNING come here, of a CALL with a call prototype and of one by the header of the program (`prototypes/called_as.rs`) | OWP-020 to 035 |
| `prototypes.rs`, `given`, the part | `first_below` | `own_part` | OWP-025, 027, 028 |
| `calls.rs`, `misused`: `is_text`, `is_whole` | `first_below` | `has_part` | OWP-040, 041 |
| `calls.rs`, `arguments` | `first_below` | `has_part` | OWP-042 to 044 |
| `calls.rs`, `in_item`, and `values` for a MOVE to the name | `first_below` | `has_part` | OWP-045, 046 |
| `given.rs`, `bytes_of` | `first_below` | `own_part`. The node can be an `arg` or a `lengthOf`; `own_below` goes through both | OWP-047 to 049 |
| `uses.rs`, `says_part` | goes up from the name to the statement and asks each identifier | see below | OWP-050 to 053 |
| `texts.rs`, `value`: the function | the first function anywhere below | `own_below (node, &["function", "functionWithoutKeyword"])` | OWP-055 |
| `texts.rs`, `value`: the part, twice | `first_below` | `own_part` | OWP-054 to 056 |
| `texts.rs`, `change`, twice | `first_below`, behind the question for a subscript | `own_part`, `has_part` | no effect |
| `resolve.rs`, `screen_dereference` | `first_below` | `own_part`. The subscripts are walked before it, so nothing is read twice | OWP-058 |

`says_part` goes up from a name. It looks at the nodes of `path (node)` from the name to the statement and ends at the first one of the list `WITHIN`, which is shared with `own_below`. An identifier before that with `has_part` makes the answer yes. So:

- L in `T OF L (1:1)` and in `L (1:1)`: yes.
- L in `X2 (L) (1:1)`, in `B (L:1)` and in `FUNCTION TRIM (L) (1:1)`: no. The number, or the argument, is read whole.

After this, no place of `cobaltite-semantics` asks `first_below (…, "referenceModifier")`.

## Places which stay

| Place | Why |
| --- | --- |
| `graph/src/data.rs` `whole`, `graph/src/address.rs`, `ir/src/cics.rs` | they ask for a subscript in the same condition, or the item is in a table, so the answer is the same |
| `ir/src/one_storage.rs` `how` | ADDRESS OF a record; one with subscripts gives the same result by each way |
| `ir/src/operands.rs`, `functions.rs`, `booleans.rs`, `debugging.rs`, `currency.rs`, `activations.rs`, `graph/src/shared.rs`, `pro_cobol.rs`, `table_elements.rs`, `parts.rs`, `user_functions.rs` | they ask the direct child |
| `overlaps.rs`, `forbidden.rs`, `counts.rs`, `registers.rs` | they go up from a name and stop at a subscript, or ask only for a name which is written to, which is never in a subscript |
| `first_below (…, "subscript")` in `calls.rs`, `given.rs`, `prototypes.rs`, `texts.rs` | asked only where there is no part, or where a subscript in the start of the part makes the text or length unknown anyway |

## Decisions

- **The lowering needs no change.** It asks the direct child, and executes the operand as it does with `T (2)`: the same operand written `G::T (…)`, which `types.rs` does not look at, runs right today in all three ways (OWP-010). An argument with a prototype is passed by the code of a CALL without one (`prototyped_argument`).
- **IBM keeps its refusal of an expression with a function as a subscript** (OWP-008); only the wrong message beside it goes.
- **A part of the operand itself is still a part** when a subscript has one too, and its own length counts, not that of the inner one (OWP-009, 012, 014, 027, 049, 051).
- **`has_part` now sees the part of a function without FUNCTION.** Those who ask it already, the operands of STRING and UNSTRING (`string_part`) and the receiver of RETURN-CODE (`address_size.rs`), get what they get with the word FUNCTION.
- Ruled out: a second function for functions without FUNCTION, and a stop at `function`, which needs one.

## What changes for users

- Programs which were refused run. None that runs stops.
- False findings go: DAT005, DAT006, CAL001 "is part of an item", and problems on routines of the library.
- Findings which were lost come. Three messages are problems, with which `check` ends with status 1 (OWP-013 and 016; 043; 050, 052 and 053). The section "Findings on operands whose subscript has a part" of `docs/using/lint.md` (en, zh, ja) names them, each with its message and what to do, and a test runs its examples:

| Message | What to do |
| --- | --- |
| `"ab" does not represent an integer, so zero is moved to T (HRLHLHPDFA02)` | move ZERO, or a number |
| `LN (…) is binary, but L of S is DISPLAY` | describe L as LN is |
| `S uses 7 bytes of L, but A has only 5 bytes` | make A as long as L |

## Tests

| Rows | Test |
| --- | --- |
| OWP-001 to 010, 020 to 035 | programs of `call_cases.txt`, run in three ways, in a table function of their own as `linkage_part_cases`; a case for each dialect named |
| OWP-011 to 017, 040 to 053, 058 | `crates/cobaltite-semantics/tests/types.rs` and `calls.rs`; status and words of `check` and `lint` in `apps/cobaltite-cli/tests/lint.rs` |
| OWP-047, 048 | also `graph_cases` |
| OWP-054 to 056 | `crates/cobaltite-semantics/tests/dataflow.rs`; OWP-054 with `cobaltite sql` too |
| OWP-057 | a unit test in `syntax.rs`: each form with its part |

## Order of the work

1. `syntax.rs`, `types.rs`, `prototypes.rs`: OWP-001 to 035, 057. Valid programs run.
2. The other places: OWP-040 to 056, 058, and the guide for all problems which are new. OWP-013 and 016 come with step 1, so their lines of the guide do too.

## Known limits

- `local_of` of `types.rs` takes the local item in `FUNCTION ABS (D)` for the operand. No wrong finding by it is known.
- The size of an argument which is a part is not compared with the parameter (OWP-044).
