# Names in JSON and XML of Micro Focus

Which name an item has in what `JSON GENERATE`, `XML GENERATE` and `JSON PARSE` write and match. What a user sees: [the guide](../docs/using/json-names.md) and [the compatibility tables](../docs/dialects/compatibility/execution.md#json-of-micro-focus). Cases: [cases/json-xml-names.tsv](cases/json-xml-names.tsv)

## Purpose and limits

- The name is worked out once, when the statement is lowered, so run, compiled programs and Java have the same.
- The conversion of the values and the codes are not here.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-ir/src/markup.rs` | `element` gives each `Element` its name; `check_names` refuses two items with one name in a group |

## Data and states

- `Element` has the name as it is written or matched, and whether `NAME` gave it: `JSON PARSE` matches such a name with its case.

## Steps

1. A name from `NAME` is taken as it is written, and the steps 2 to 6 are left out.
2. The name as it is in the data description entry.
3. Micro Focus: one `#` at its start goes.
4. XML of Micro Focus: a name which now starts with `xml` is refused (UXJ013).
5. NOPRESERVECASE: upper case.
6. XML: `_` before a digit.
7. XML of Micro Focus: a name which still starts with `#` is refused.

## Decisions

- **One `#` goes, not all**: this is our own reading for `##a`. The pages have "prefixed with a # character, the character is omitted" (c5hUvFM3~REdTprn24lLIg) and names which begin with one `#`; none has a name with two ([search record](../docs/evidence/micro-focus.md#mf-hash-in-names)).
- **Every level of Micro Focus has the rule**, though only the English pages of 11.0 and 12.0 have the sentence: the older ones do not say another thing.
- **Two names are compared without the `#`**, as they are the same in the text.

- **`#1st` is one name** (`justAName` of `Cobol.kg`, for Micro Focus only): no page has it, it follows from two rules ([search record](../docs/evidence/micro-focus.md#mf-hash-in-names)). In XML its name is `_1st`.

## Refusals

- `##a` in XML: `#a` is no XML name, and a name has to be a valid XML local name (literal-6, Su1UnFQnEH6nn8hS27gU_Q).

## Known limits

- A data name with `#` behind its first character is not read as one name.
- **A `#` after the start is told as such** (`number_signs.rs` of cobaltite-semantics, Micro Focus only): the grammar reads `a#c` as the names `a` and `#c`, so the tokens are looked at, and what only follows from the two names is not told. The numbers of ACUCOBOL-GT with `ACU`, such as `X#1F`, are no names. Embedded languages, pictures and the texts of `COPY` and `REPLACE` are left out.
