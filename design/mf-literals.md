# Literals and `< >` of Micro Focus

Control literals, literals without a character, hexadecimal literals of characters with an odd number of digits, octal literals, and "not equal" written with a space. What a user sees: [the compatibility tables](../docs/dialects/compatibility/README.md#control-literals-of-micro-focus). Cases: [cases/mf-literals.tsv](cases/mf-literals.tsv).

## Purpose and limits

- A literal becomes its bytes when the program is lowered, so run, compiled programs and Java have the same ones.
- For Micro Focus only. The other prefixes (`Z`, `N`, `G`, `U`, `B`, `H`) are not described here.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-core/src/sources/separation.rs` | `string`: where a literal ends. After the word C, right before the quote, a backslash and the character after it do not end it |
| `crates/cobaltite-grammars/kg/CobolPreprocessing.kg` | `controlLiteral`, from 12.0 on; `alphanumericHexadecimal` |
| `crates/cobaltite-grammars/kg/Cobol.kg` | `unequalToOp` with `< >`; `octalLiteral` with `o"52"`, read so that it can be refused with its page |
| `crates/cobaltite-semantics/src/syntax.rs` | `control_literal`: the characters; `EMPTY_LITERAL`: what `""` and `c""` are; `hexadecimal_bytes` with `OddDigits`: the bytes. Used by the length of constants, call prototypes, CURRENCY SIGN and the lowering |
| `crates/cobaltite-semantics/src/syntax.rs` | `control_literal_refused`, `octal_literal_refused`: the points UDT062 and UDT064, for the lowering, the currency sign and `check` |
| `crates/cobaltite-semantics/src/build.rs` | The remark `DAT012` at each `X"…"` with an odd number of digits, and `DAT013` at each `""` and `c""`; `currency_literal`: the currency sign and symbol |
| `crates/cobaltite-semantics/src/constant_expressions.rs` | `without_literals`: the words of a clause outside its literals, which end where the split ends them |
| `crates/cobaltite-ir/src/operands.rs` | `literal_text`: the operand, and the refusals |

## Data and states

The text of a literal stays as it is written, in constants too, until its characters or bytes are asked for.

## Steps

1. The line is split into tokens; a control literal is the word C and one string.
2. The grammar joins them, by the version of the dialect.
3. The escape sequences are replaced from left to right, two delimiters by one; the characters then go to the encoding of the program as those of every literal.

## Decisions

- **The split does not ask for the dialect.** No dialect has another meaning for a quote right after the word C, and the grammar refuses such a literal where there is none.
- **A literal without a character is one space** (message 1010, COBCH1178), `""` as `c""`, wherever its length or characters are asked for: the operand, `LENGTH OF` in a constant, the picture taken from a `VALUE`, the lengths which `check` and call prototypes compare. It is a remark, as the odd number of digits.
- **An odd number of digits is no error** (HRLHLHCLANU014F001, box MF): one zero comes before them (message 1080). It is a remark of check and lint, not of run, as the other messages of the compiler which change nothing. `check` asks the same rule (`OddDigits::of`) for the error of a wrong literal, `check.literals.hexadecimal` (LIT-031).
- **With DIALECT"ACU" the zero comes after them** (iCfMDn2pcNIdSX2dqfx_6w of ACUCOBOL-GT 9.2.5), without a remark, as that page has no message.
- **`< >` is `<>`**: the examples of FS_STATUS write it so three times and more, in several books, and no page gives it another meaning.

## Refusals

In `literal_text`, and for the currency sign in `currency_literal`, before anything runs:

- an escape sequence which is not in Table 1 of the page;
- an escape sequence with CHARSET"EBCDIC", as the codes on the page are those of ASCII: UDT062, at every level ([search record](../docs/evidence/micro-focus.md#mf-control-literals));
- `o"52"`: only pages on managed COBOL have it ([search record](../docs/evidence/micro-focus.md#mf-octal-literals)): UDT064, at every level. `check` tells it with the same text (`octal_literal_refused`).

## Known limits

- `G""` and `N""`: not yet, though message 1011 has one DBCS space for them.
- A control literal which goes on on the next line, with an escaped delimiter in the continued part: not yet, as no page shows one; the parse reports it.
