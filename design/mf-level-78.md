# Operators of level 78 constants of Micro Focus

In which order the operators in the VALUE of a level 78 are carried out. What a user sees: [the guide](../docs/using/directives.md#operators-of-level-78-with-level78-prec) and [the compatibility tables](../docs/dialects/compatibility/options.md). Cases: [cases/mf-level-78.tsv](cases/mf-level-78.tsv).

## Purpose and limits

- The value is worked out once, in the semantics, so run, compiled programs, Java, check and graph have the same.
- LEVEL78-PREC is there from Visual COBOL 11.0 on (chq1747658133654).

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-semantics/src/constant_expressions.rs` | `Evaluation`: the pieces of the expression, `from_rank` for the order, `is_untold` for UDT059; `after_layout` for constants which need the layout |
| `crates/cobaltite-ir/src/operands.rs` | The refusal where a statement uses a constant without a value |

## Data and states

- Each constant has the directives in effect at its line: a `$SET` between two constants counts for the later one.
- A constant without a value keeps the code of its point, and a constant which names it gets the same.

## Steps

1. The keywords of the clause go, and `* *` becomes `**`.
2. Without the directive the operators go from left to right, with parentheses first (HRLHLHPDF40R).
3. With it, by rank: `**`, `*` and `/`, `+` and `-`, B-AND, B-XOR, B-OR (3vJulV6IiNNG6rwOOvyK~w); equal ranks from left to right.
4. Before an expression or the inside of parentheses is worked out in that order, `is_untold` looks at its operators outside further parentheses.

## Decisions

- **AND, OR, EXCLUSIVE OR and NOT have no rank** ([search record](../docs/evidence/micro-focus.md#mf-level78-prec)). They are taken only where the order cannot matter: one operator throughout.
- **NOT is taken only before the last operand.** With an operator after its operand it can be of that operand or of all what follows: `6 AND NOT 3 AND 5` is 4 or 6.
- **An intermediate result below zero has no value** (HRLHLHPDF40R), in the order in effect only.

- **A constant in the VALUE of a condition-name is as its literal** (HRLHLHCLANU014F005), in each place of a literal, FALSE too: the grammar has a rule of its own for level 88 (`valuesWithConstants`), as after the value of another item a name can start the next clause; the lowering takes the literal of the entry of the constant, so class, codes and checks are those of the literal, and the value worked out for an expression or `$SET CONSTANT`. ALL with a constant of a text is ALL with its literal everywhere. Cases: CTL-286 to CTL-300 of [cases/control-flow.tsv](cases/control-flow.tsv).

## Refusals

- UDT059: where the constant is used, in the procedure division and in PICTURE, OCCURS and VALUE, at every level of the policy, as no value is recorded.
- The other reasons for a constant without a value (`B-NOT` between two operands, 0 ** 0, over 63 bits): where it is used.
- A constant which is used before its entry, `LENGTH OF`, `SIZE OF` or `START OF` an item which comes later, and `LENGTH OF` or `SIZE OF` a group which is not complete: at the entry or the name, whether the constant is used or not ([data-descriptions.md](data-descriptions.md#constants-redefines-and-names-of-level-78-which-the-pages-forbid)).

## Known limits

- `B-NOT` between two operands, as the picture of 11.0 draws it: not yet.
