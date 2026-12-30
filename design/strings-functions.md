# STRING, UNSTRING, INSPECT, reference modification and functions

## Purpose and limits

How characters are joined, taken apart, counted and replaced, how a part of an item is taken, and what the intrinsic functions give, for programs of Micro Focus with the default directives.

- Cases: [cases/strings-functions.tsv](cases/strings-functions.tsv). Each row is a program in `apps/cobaltite-cli/tests/strings_cases.txt`; `strings_cases` runs it with `run`, compiled and in Java, and `the_table_has_the_cases` keeps table and programs the same.
- Cases of the registered point UAR012 (UAR-041 to UAR-053): [cases/unspecified-arithmetic.tsv](cases/unspecified-arithmetic.tsv). Its programs are the cases STF-132 to STF-148, STF-174, STF-178 and STF-397 of `strings_cases.txt`, extended or added there, and the tests `micro_focus.rs`, `gnucobol.rs` and `check_for.rs` which it names.
- The pages here are those of Visual COBOL 11.0 in Japanese, and in the table too where a row names no other edition. Rows with `not looked at` have not run that way.
- Not here: moves and numbers ([move-arithmetic.md](move-arithmetic.md)), items of dynamic length, other dialects ([strings-dialects.md](strings-dialects.md)), the level of Micro Focus from which a function exists ([national-dbcs.md](../docs/dialects/compatibility/national-dbcs.md)), which forms of the diagrams are parsed.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/strings.rs` | The three statements, and what is refused in them | run, compiled, Java |
| `crates/cobaltite-ir/src/functions.rs` | Which function a dialect has, its arguments and the kind of its result | run, compiled, Java |
| `crates/cobaltite-ir/src/operands.rs` (`modifier`, `subscript`) | Reference modification and subscripts | run, compiled, Java |
| `crates/cobaltite-interp/src/strings.rs`, `lib.rs` (`part`) | The statements at run time | run |
| `crates/cobaltite-native/src/strings.rs`, `calls.rs`, `lib.rs` (`cbl_part`) | The same for compiled programs | compiled |
| `crates/cobaltite-runtime/src/functions.rs`, `statements.rs` (`reference_part`) | The values of the functions; the limits of a part | run, compiled |
| `crates/cobaltite-runtime/src/forty.rs`, `exact.rs`, `calls.rs` | The 40-digit register, the cut of a function result to 39 digits, and which functions UAR012 refuses and which return 39 digits | run, compiled |
| `crates/cobaltite-ir/src/functions.rs`, `operands.rs`, `arithmetic.rs`, `lib.rs` | The predicates of an approximate result, of a trigonometric function and of the functions of UAR012; the decision at lowering | run, compiled, Java, check |
| `crates/cobaltite-java/src/strings.rs`, `texts.rs`, `functions.rs`, `Functions.java`, `Cobol.java`, `numbers.rs` | A second implementation of all of it, with `Cobol.thirtyNine`, `Cobol.fortyQuotient` and `Functions.mfMean`, `mfMedian`, `mfMidrange`, `mfVariance`, `mfStandardDeviation`, `mfAnnuity`, `mfPresentValue`, `mfPresentValueOfAll` | Java |
| `crates/cobaltite-rules/unspecified/arithmetic.toml`, `crates/cobaltite-java/src/Unspecified.java` | The points UAR012 and UAR028 (value `39-digits`), and their copy in Java | run, compiled, Java |

## Data and states

| Statement | What it keeps while it runs |
| --- | --- |
| STRING | the relative position, in the item of POINTER if there is one; it is raised by 1 for each character moved, and by nothing else |
| UNSTRING | the relative position, the number of receivers which got something, and for each of them what was examined and the delimiter |
| INSPECT | the ranges of BEFORE and AFTER, fixed before the first comparison; which characters were matched already |
| RANDOM | the seed; 0 if the first reference has none |

A function gives an item of its own, with its own length: MAX and MIN that of the argument chosen, TRIM what is left, which can be 0.

## Steps

### STRING (HRLHLHPDFC07)

1. The senders are taken in their order, each up to its delimiter or its end.
2. Before each character the position is compared with the receiver. Below 1 or behind its end, the statement stops there with ON OVERFLOW.
3. The rest of the receiver keeps its characters; nothing is filled.

### UNSTRING (HRLHLHPDFC0B)

1. A position below 1 or behind the item is an overflow, and nothing is changed.
2. For each receiver the characters are examined up to a delimiter; the delimiters are tried in their order at each place. Without DELIMITED BY as many are taken as the receiver has.
3. What was examined is moved as MOVE does, also into a number of any usage and into an edited item, then DELIMITER IN and COUNT IN are filled.
4. Receivers used up with characters left are an overflow; what was moved stays.

### INSPECT (HRLHLHPDF90C)

1. The ranges of BEFORE and AFTER are found.
2. At each place the texts are compared in the order of the statement. The first one that fits counts or replaces, and the next place is behind it.
3. TALLYING with REPLACING is one after the other on the same item. CONVERTING is a REPLACING ALL for each character.

### Reference modification (HRLHLHCLANU045F005)

1. The subscripts are evaluated, right after them the start and the length.
2. The part has to be within the item.
3. A start or length which is no integer is cut if it is in fixed point, and rounded if it is in floating point: a COMP-1 or COMP-2 item, NUMVAL-F, a function with an approximate result (`NumberFunction::is_approximate`), and NUMVAL, NUMVAL-C, MAX, MIN, RANGE, REM and SUM where their result is no integer (STF-291, 307, 308) (`position_in_item`).
4. The part is alphanumeric, also of a number or an edited item, and not justified.

### A numeric function with ARITHMETIC"MF" (HRLHLHCLANU038, pzm1742953020927)

The representation of an integer or numeric function is `PIC SV9(39)ES9(4)` (39 decimal digits with a sign and a 4-digit exponent) when it is not trigonometric and no argument is COMP-2 (HRLHLHCLANU038, `pzm1742953020927`, VC 12.0 en).

1. Before the run (`crates/cobaltite-ir/src/functions.rs`), at `Precision::Forty`:
   - A trigonometric function (SIN, COS, TAN, ASIN, ACOS, ATAN) is refused at every level: `not supported: {name}, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet`. This is a not-implemented refusal, not a value of UAR012.
   - The ten functions whose accuracy no page tells (SQRT, LOG, LOG10, EXP, EXP10, VARIANCE, STANDARD-DEVIATION, ANNUITY, PRESENT-VALUE, RANDOM) are decided as `UAR012`: default and `measured` refuse before the run, `unguaranteed` accepts with one warning. The place text is `not supported: {name}, as no page tells how many of its 39 digits are right for Micro Focus`, and for RANDOM `not supported: RANDOM, as no page tells which numbers it gives for Micro Focus`.
   - MEAN, MEDIAN and MIDRANGE are not decided: their pages give the value (smh1742952184402, fzh1742952184503, alv1742952184588, VC 12.0 en). E and PI keep their literal values of 18 digits (xjn1742952182451, jaz1742952185536, VC 12.0 en). A function with a COMP-1 or COMP-2 argument stays refused as UAR001 before these decisions.
   - An exact numeric function whose `form` can have more than 39 digits (`form.integer + form.decimals > 39`, as SUM of eleven 38-digit items: the representation page reaches every integer and numeric function, `pzm1742953020927`/`HRLHLHCLANU038`, and no page tells the cut or a size error above 39 digits) is the new registered point `UAR028`: default and `measured` refuse before the run with `not supported: {name}, as its exact result can have more than the 39 digits of a numeric function for Micro Focus`; `unguaranteed` accepts with one warning (value `39-digits`), and the result is cut to 39 digits. A function whose form has at most 39 digits is not decided.
2. At run time (`crates/cobaltite-runtime/src/calls.rs::number_function_of`, used by run and compiled programs; a second implementation in `crates/cobaltite-java/src/functions.rs::approximated` and `Functions.java`): for the thirteen functions `is_approximate_decimal` (the ten above and MEAN, MEDIAN, MIDRANGE) at `Precision::Forty`, the arguments are taken as `Forty` with `Forty::of_exact(n.exact())`, `computed_function::<Forty>` computes the function — every intermediate result truncated to 40 significant digits (HRLHLPDF603S005, zqh1742953045959, VC 12.0 en) — and the result is cut to 39 significant digits toward zero with `Forty::result`, then given back as `N::of_exact(result.exact())`. The `Exact` computation stays for the dialects which use it. The functions are:
   - MEAN: sum from 0 by `Forty::sum` (each cut to 40), divided by the count by `Forty::quotient` (40 significant digits). Java: `Functions.mfMean` with `Cobol.forty` after each add and `Cobol.fortyQuotient`.
   - MEDIAN: the middle element, or MEAN of the two middle ones; MIDRANGE: MEAN of the least and the greatest.
   - VARIANCE: the mean of the squares of the differences from the MEAN, each sum, difference, product and mean in the 40-digit register; STANDARD-DEVIATION: the square root of that variance, the result in the 40-digit register.
   - ANNUITY: 1 at a rate of 0 divided by the periods; otherwise `rate / (1 - (1 + rate) ** -periods)` with each product in the loop cut to 40.
   - PRESENT-VALUE: the sum of `amount / (1 + rate) ** n`, each product, quotient and sum cut to 40.
   - RANDOM: `functions::random` (15 decimals, unchanged).
   - SQRT, LOG, LOG10, EXP, EXP10: the elementary function computed with `Exact`, its result cut to 40 by `Forty`, then to 39. Java computes the elementary function as today, then `Cobol.forty` and `Cobol.thirtyNine`.
   - Java's `Functions.mfMean` sums with `Cobol.forty(sum.add(x))` and divides with `Cobol.fortyQuotient`; `mfMedian`, `mfMidrange` and `mfVariance` use `mfMean` and `Cobol.forty` for each difference and product; `mfStandardDeviation` is `Cobol.forty(root(mfVariance(all)))`; `mfAnnuity` keeps the validity checks of `annuity` (`valid(rate, rate.signum() >= 0)`, periods 1 to 10000 and `intValueExact()`), the 1-at-zero-rate quotient in `Cobol.fortyQuotient`, and otherwise sets `step = Cobol.forty(BigDecimal.ONE.add(rate))`, loops `factor = Cobol.forty(factor.multiply(step))` and `rest = Cobol.forty(BigDecimal.ONE.add(Cobol.fortyQuotient(BigDecimal.ONE, factor).negate()))`, returning `Cobol.fortyQuotient(rate, rest)`; `mfPresentValue` and `mfPresentValueOfAll` take `step = Cobol.forty(BigDecimal.ONE.add(rate))`, validate `valid(rate, step.signum() > 0)`, and for each amount do `factor = Cobol.forty(factor.multiply(step))` and `sum = Cobol.forty(sum.add(Cobol.fortyQuotient(amount, factor)))` (the quotient is `Cobol.fortyQuotient`, not `Cobol.quotient`). In `approximated`, when `self.is_forty()` the method choice is the `mf` one (`mean` -> `mfMean`, `median` -> `mfMedian`, `midrange` -> `mfMidrange`, `variance` -> `mfVariance`, `standardDeviation` -> `mfStandardDeviation`, `annuity` -> `mfAnnuity`, `presentValue` -> `mfPresentValue`, `presentValueOfAll` -> `mfPresentValueOfAll`), the five elementary functions keep their method wrapped `Cobol.forty`, and `Cobol.thirtyNine(...)` wraps the code of every one of the thirteen, **before** the early return for RANDOM (so RANDOM is wrapped too; its 15 decimals do not change). GnuCOBOL (`!self.is_forty()`) keeps its present code and methods, and `is_approximated` is not changed. For an exact function whose `call.form.integer + call.form.decimals > 39` and `self.is_forty()`, the generated result is wrapped `Cobol.forty` then `Cobol.thirtyNine` (for SUM each add is `Cobol.forty`), matching the Forty computation of Rust.
3. Somewhere in the result: `Forty::result` (Rust) and `Cobol.thirtyNine` (Java) cut to 39 significant digits, keeping the scale. `Forty::new` cuts to 40: for `count(value) > DIGITS` it replaces `value` by `value / 10^(count - DIGITS)` (truncated toward zero) and `scale` by `scale - (count - DIGITS)`. `Forty::result(self)` applies the same rule with 39 in place of 40, so negative scales are handled as by `Forty::new`; `Cobol.thirtyNine` is `value.round(new MathContext(39, RoundingMode.DOWN)).setScale(value.scale())`, as `Cobol.forty` with 40. Numbers of at most 39 digits are unchanged. This cut at the 39th digit is ours (D2, the page is silent; the register truncates).

## Decisions

- **A numeric function with ARITHMETIC"MF" has 39 digits, and its intermediates are the 40-digit register** (HRLHLHCLANU038, `pzm1742953020927`; HRLHLPDF603S005, zqh1742953045959). The representation is `PIC SV9(39)ES9(4)`, and every intermediate result is truncated to 40 digits. **The result is cut at the 39th digit, not rounded**: the pages do not tell which, and the register truncates (D2). MEAN, MEDIAN and MIDRANGE are settled by their pages and need no point; the ten approximations stay UAR012 with the value `39-digits`.
- **The predicate `NumberFunction::is_approximate()` is not narrowed.** It keeps deciding the floating-point result of IBM and GnuCOBOL (`ir/arithmetic.rs`, `Expression::is_float`, Java `is_approximated`) and the rounding of a fractional position of Micro Focus (`operands.rs::has_approximate`). Two new predicates do the rest: `is_approximate_decimal` (the thirteen functions with a 39-digit decimal result: the five elementary SQRT, EXP, EXP10, LOG, LOG10, MEAN, MEDIAN, MIDRANGE, VARIANCE, STANDARD-DEVIATION, ANNUITY, PRESENT-VALUE, RANDOM) and `is_untold_approximation` (those of them which UAR012 refuses: the ten without MEAN, MEDIAN, MIDRANGE). `is_trigonometric` names the six COMP-2 functions. Java does not narrow `is_approximated` either.
- **The trigonometric functions are refused at every level**, also at `UAR012=unguaranteed`: their result is COMP-2 (HRLHLHCLANU038, `pzm1742953020927`), and a function which gives COMP-2 is not implemented yet (it belongs with UAR001). A program which ran with `UAR012=unguaranteed` and SIN, COS, TAN, ASIN, ACOS or ATAN now stops; the guide tells it.
- **Exact functions whose result can have more than 39 digits are the new point `UAR028`.** The representation page reaches every integer and numeric function (HRLHLHCLANU038, `pzm1742953020927`), but no page tells the cut or a size error beyond 39 digits. Default and `measured` refuse before the run; `unguaranteed` (value `39-digits`) cuts the result to 39, so `FUNCTION SUM` of eleven 38-digit items divided by 11 is cut to 39 before the division and shows ...998 in a `PIC 9(38)` item (instead of the 38 nines of today), while ten such items divided by 10 (form 39) show 38 nines; a program with such a function which ran silently on main now stops by default (D9).
- **A part which is not within its item stops the run.** The page calls the result undefined and says that other items can be destroyed. Nothing is destroyed here, and the message has the three numbers.
- **An argument which the page does not allow stops the run**: the value is undefined (HRLHLHPDF790).
- **A text is no number for NUMVAL**, and spaces are none: TEST-NUMVAL gives a place for both (GUID-BDDC067E), so they do not conform.
- **The delimiters of UNSTRING are tried in their order**, not the longest first (HRLHLHPDFC0B): with `";" OR ";;"` the second one is never found.
- **The subscripts of a receiver of UNSTRING are evaluated right before its transfer**, as the general rule says. Rule 22, marked ANS85, has them evaluated once right before the search for the delimiter. The two differ only where a receiver changes the subscript of a later part of the statement; these rows are `unsettled`.
- **A counter of INSPECT which is too small stops the run.** The page does not tell what it gets (`unsettled`).
- **INSPECT with TALLYING and REPLACING evaluates the subscripts of the second part after the first one has counted.** The page has every subscript evaluated once at the start, and the statement executed as two statements one after the other (HRLHLHPDF90C). The two sentences differ only where a counter is a subscript in REPLACING, or that of the item. They stand together in every edition from Net Express 3.0 (`lrpdf9.htm`) to Visual COBOL 12.0, so these rows are `unsettled`. Among the counters of one TALLYING nothing speaks against the start: that is a defect.
- **The rules of CONVERTING for equal lengths, figurative constants and a character given twice** stand in "Syntax rules for format 4", which the books have up to 6.0 and not from 7.0 on. Equal lengths are asked for at every release; a character given twice counts the first time (`unsettled` from 7.0 on, a defect up to 6.0, where it is forbidden).
- **STRING looks at the position only before it moves a character**, so that an empty sender behind a full receiver is no overflow. A pointer of 0 breaks another rule, that it is 1 or more at the start, and no page tells what follows where nothing is moved: we take it as an overflow (`unsettled`).
- **Results which are no integers keep all their digits.** The pages of NUMVAL, NUMVAL-C, MAX, MIN, SUM, RANGE and REM have them in floating point, and none tells its digits. Only a result with more digits than floating point has can differ.
- **Items which overlap** are undefined where two entries describe them (HRLHLHDPF60RU031); the pages of UNSTRING and INSPECT have it so for one entry too, that of STRING does not say so, and its characters go one at a time. By default the run stops there (URR061, [operands which share storage](move-arithmetic.md)).

- **UNSTRING without DELIMITED BY into a number which is not DISPLAY is refused at every level (UAR019).** The page takes as many characters as the receiver has, and does not tell how many a COMP-3 or COMP item has.
- **NUMVAL, NUMVAL-C, MAX, MIN, RANGE, REM or SUM among other operands in a start or length** is in floating point only where its own result has decimals: `NUMVAL("5") / 2` is cut to 2, `NUMVAL("2.6") * 1` rounded to 3.

- **The rules for the target, the POINTER, DELIMITER IN and COUNT IN, REVERSE, UPPER-CASE and LOWER-CASE hold for every dialect of Micro Focus**: each edition read has them, Object COBOL 4.1, Net Express 3.0 to 5.1, Server Express 1.0 to 5.1, Visual COBOL and Enterprise Developer 2.1 to 12.0. The rule of TRIM is in those from 7.0 on, the first with its page.
- **A function of the user named as one of these** is not checked.
- **A part of a group is an elementary item**, so `STRING ... INTO G(1:5)` is allowed (HRLHLHCLANU045F005). A national group is treated as an elementary item.
- **A POINTER is measured by its digits, or by its bytes** where nothing cuts it to its picture: COMP-5, COMP-X, and COMP with NOTRUNC. The run stops where a COMP-5 or COMP-X item described with 9s gets more digits than its picture has, as no page tells that it holds them (`unsettled`). A size which is not always the same is not checked.

## User guide and docs

- `docs/using/strings-functions.md` and its translations `docs/zh/using/strings-functions.md` and `docs/ja/using/strings-functions.md` get a section "Functions with an approximate result (UAR012)" after the STRING section (before the code blocks after the first six; the guide test reads them by `PROGRAM-ID`). It says what runs (`MEAN`, `MEDIAN`, `MIDRANGE`), what is refused (`SQRT`, `LOG`, `LOG10`, `EXP`, `EXP10`, `VARIANCE`, `STANDARD-DEVIATION`, `ANNUITY`, `PRESENT-VALUE`, `RANDOM` at default and `measured`, with `--unspecified UAR012=unguaranteed` or `[unspecified]` in `cobaltite.toml` to accept them, warning `39-digits`; the accuracy of the digits and the numbers of `RANDOM` are ours), the trigonometric functions refused at every level, the 39 digits computed in the 40-digit register and cut at the 39th digit, the exact functions over 39 digits as the point UAR028 (refused by default, cut to 39 at `UAR028=unguaranteed`), and `E` and `PI` not points. It has a table of results which changed, old and new:

  | Program | Before | Now |
  | --- | --- | --- |
  | `FUNCTION MEAN(1 2 4)` with ARITHMETIC"MF", default | refused (UAR012) | `     2.3333`, no setting |
  | `(1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38` in `PIC 9V9(4)`, `UAR012=unguaranteed` on main | `10000` (1.0000, 38 threes) | `01000` (0.1000, 39 threes), also at default |
  | `(FUNCTION SQRT(2) - 1) * 10 ** 38 ROUNDED` in `PIC 9(38)`, `UAR012=unguaranteed` | `41421356237309504880168872420969807857` (40 digits) | `41421356237309504880168872420969807856` (39 digits) |
  | `FUNCTION SIN(1)` with `UAR012=unguaranteed` | runs, shows `084147098480789650` in `PIC 9V9(17)` | refused at every level |
  | `FUNCTION SUM` of eleven `PIC 9(38)` items of 38 nines divided by 11, default | runs, `99999999999999999999999999999999999999` | refused (UAR028); with `UAR028=unguaranteed` `99999999999999999999999999999999999998` |

  The code blocks, identical in the three languages, are:
  - `AVERAGE`: `COMPUTE SHOWN ROUNDED = FUNCTION MEAN(1 2 5)` with `SHOWN PIC -(5)9.9(4)`, showing `     2.6667`.
  - `ROOT`: `COMPUTE SHOWN ROUNDED = FUNCTION SQRT(2)`, refused at the default with the message beginning `not supported: SQRT, as no page tells how many of its 39 digits are right for Micro Focus` (the parenthetical names `UAR012` and what was searched; the guide quotes that beginning and says the message goes on with the point).
  - `SINE`: `COMPUTE SHOWN ROUNDED = FUNCTION SIN(1)` with `SHOWN PIC -(5)9.9(4)`, refused at the default and also with `--unspecified UAR012=unguaranteed` and UAR012=measured, with the message `not supported: SIN, whose result for Micro Focus is COMP-2 (pzm1742953020927, HRLHLHCLANU038), which is not implemented yet` (tested at both levels in the guide test); the table above says what it showed before.
  - the command `cobaltite run --dialect MF --unspecified UAR012=unguaranteed ROOT.cbl`, the `cobaltite.toml` with `rules = { UAR012 = "unguaranteed" }` and `cobaltite run --project . ROOT.cbl`, showing `     1.4142` with the warning;
  - in the text, `COMPUTE N = (1 - FUNCTION MEAN(0 0 1) * 3) * 10 ** 38` in `PIC 9V9(4)` shows `01000` (0.1000; 39 threes); and `UAR028` with the command `--unspecified UAR028=unguaranteed` for `FUNCTION SUM` of eleven 38-digit items divided by 11, or a smaller count so that it fits.
  A test in `apps/cobaltite-cli/tests/strings_cases.rs` runs `AVERAGE`, `ROOT` and `SINE` in all three ways, the command and the TOML (`cobaltite run --project . ROOT.cbl`), checks the quoted messages (including `SINE` refused at default and `UAR012=unguaranteed`), that `UAR012` and `39-digits` are in the warning, and that the table lines above are in the three pages.
- `docs/translation/java.md` (and `zh`, `ja`) lines on the functions without an exact result and Micro Focus results: state that the digits for GnuCOBOL are up to 96, but for Micro Focus each result of the thirteen functions is computed in `Functions.mfMean`, `mfMedian`, `mfMidrange`, `mfVariance`, `mfStandardDeviation`, `mfAnnuity`, `mfPresentValue`, `mfPresentValueOfAll` (with `Cobol.forty` and `Cobol.fortyQuotient`) and cut to 39 digits by `Cobol.thirtyNine`, that the other Micro Focus arithmetic stays cut to 40 digits, and that an exact function whose form can have more than 39 digits (UAR028) is refused by default and cut to 39 with `Cobol.thirtyNine` at `unguaranteed`.
- `docs/execution/semantic-rules.md` (and `zh`, `ja`): the unknown list of `UAR001` drops "the precision of functions such as `SQRT`" (the representation page settles it: `pzm1742953020927`/`HRLHLHCLANU038`, point UAR012 for approximations; guide `using/strings-functions.md`); `arithmetic = "40-digits"` stays at the register line (en line 761; zh/ja the same).
- `docs/unspecified-behaviour.md` (and `zh`, `ja`) UAR012 bullet: replace the 40-digit text by the 39-digit value, the 40-digit register, the settled `MEAN`, `MEDIAN`, `MIDRANGE`, the trigonometric refusal at every level; add the UAR028 bullet (exact function result over 39 digits, default refuse, unguaranteed `39-digits`, new point); keep the tests line and add the test names below. The registry `crates/cobaltite-rules/unspecified/arithmetic.toml` UAR012: the old `what` named `MEAN` and the old `searched` said the function pages tell no digits; new `what` is "how many of the 39 digits of an approximate numeric function with ARITHMETIC\"MF\" are right (SQRT, LOG, VARIANCE, ANNUITY, ...), and which numbers RANDOM gives", new `searched` cites `pzm1742953020927`, `HRLHLHCLANU038` (representation), `zqh1742953045959`, `HRLHLPDF603S005` (40-digit register), the function pages, and that MEAN/MEDIAN/MIDRANGE are defined by theirs; `values = ["39-digits"]`; `unguaranteed.why` says computed in the 40-digit register (each intermediate truncated to 40), result cut to 39 (our cut), accuracy and RANDOM ours. Add `[UAR028]` (new code, class unknown, scope MF, what "what a numeric function with an exact result does with ARITHMETIC\"MF\" when the result has more than 39 digits", searched names the representation and register pages and that no page tells a cut or size error, `values = ["39-digits"]`, `UAR028.unguaranteed` value `39-digits`, why the result cut to 39 as the representation says and the register truncates). `docs/unspecified-inventory.tsv`: UAR012 row status `registered: refused by default; unguaranteed: 39-digits`, message `not supported: {name}, as no page tells how many of its 39 digits are right for Micro Focus` (one message per row; RANDOM's distinct place `not supported: RANDOM, as no page tells which numbers it gives for Micro Focus` is pinned in `approximate_functions_uar012_hrlhlpdf603s005_hrlhlhpdf70f_hrlhlhpdf715`); add a UAR028 row with status `registered: refused by default; unguaranteed: 39-digits` and message `not supported: {name}, as its exact result can have more than the 39 digits of a numeric function for Micro Focus`.
- `docs/dialects/compatibility/README.md` (and `zh`, `ja`) Java table: replace the row of the twenty functions by four rows: `MEAN`, `MEDIAN`, `MIDRANGE` (◐ for IBM and GnuCOBOL; ✔ for Micro Focus with `pzm1742953020927` and `HRLHLHCLANU038`); the ten approximations of UAR012 (◐ for IBM and GnuCOBOL; for Micro Focus only where `UAR012` is `unguaranteed`); the six trigonometric functions (◐ for IBM and GnuCOBOL; ✘ for Micro Focus, their result is COMP-2 and not implemented yet); and UAR028 exact functions over 39 digits (✔ for IBM and GnuCOBOL as before; ✘ for Micro Focus by default, run only at `UAR028=unguaranteed`). The subscript `ALL` row adds `MEAN`, `MEDIAN`, `MIDRANGE` for Micro Focus (already listed).
- `docs/evidence/micro-focus.md` section `mf-points-in-12-0`: correct the "Functions which approximate" bullet (the representation page gives `PIC SV9(39)ES9(4)` and its words reach every integer and numeric function; the 40-digit register is `zqh1742953045959`, `HRLHLPDF603S005`; what stays open is the accuracy of the digits, `RANDOM`, and the cut or round of the 39th digit). `docs/evidence/README.md` gets the search record of that point: the pages read, the grep of `SV9(39)` in the books (only the representation pages and numeric literals), the examples (none prints the digits of SQRT or MEAN), and the web searches (Yahoo! JAPAN in English, Japanese and Chinese; DuckDuckGo 403; Bing no readable hits; WebSearch with community.rocketsoftware.com alone; Wayback 429; microfocus.com 403; Google not tried).
- `crates/cobaltite-java/src/Unspecified.java` is regenerated from the registry with `COBALTITE_WRITE_UNSPECIFIED=1`.
- Tests to add or extend in the code loop: `mean_median_midrange_39_digits_pzm1742953020927_hrlhlhclanu038` in `crates/cobaltite-interp/tests/micro_focus.rs` (the probes of UAR-041 with MIDRANGE(1 9 2)=5.0000, UAR-043, UAR-049 and no notice); the existing `approximate_functions_uar012_hrlhlpdf603s005_hrlhlhpdf70f_hrlhlhpdf715` (ten functions refused by name at default and measured with the SQRT message and RANDOM's own message pinned, trig at every level with its message, MEAN/MEDIAN/MIDRANGE accepted with no notice, warning contains `39-digits`, E/PI no notice); the existing `floating_items_unguaranteed_limits_uar001_hrcdrhcdir8r_hrlhlhdpf60r_hrlhlhclanu038_hrcdrhcdir8c` (SIN, SQRT, MEAN with a COMP-2 argument); `strings_cases.txt` (STF-132, 133, 134, 135, 144, 145 unchanged, 146 with 5.0000, 147, 148 extended for UAR-046, new STF-397 for UAR-041/UAR-048); `strings_dialects.rs` for IBM and GnuCOBOL three ways; the existing `all_refusals_of_a_program_udt042_hrlhlhpdf60a_udt043_hrlhlhpdfc07` in `apps/cobaltite-cli/tests/check_for.rs` extended with the check JSON of UAR-053 at default, `measured` and `unguaranteed` (and lint without `--unspecified`, graph unchanged). Every page ID cited in the docs (pzm1742953020927, zqh1742953045959, smh1742952184402, fzh1742952184503, alv1742952184588, xjn1742952182451, jaz1742952185536, qah1742952186436, ylg1742952184056) is named in a test name or comment.

## Refusals

| What | Where | Page |
| --- | --- | --- |
| A sender, receiver or counter of another class or usage than its rule allows | before the run, `strings.rs` in `cobaltite-ir` | HRLHLHPDFC07, HRLHLHPDFC0B, HRLHLHPDF90C |
| STRING into a group; a POINTER which cannot hold the size and 1; DELIMITER IN or COUNT IN without DELIMITED BY (Micro Focus) | before the run, an error of `check`: `types.rs` in `cobaltite-semantics` | HRLHLHPDFC07, HRLHLHPDFC0B |
| REVERSE, UPPER-CASE, LOWER-CASE and TRIM of a number (Micro Focus) | the same | HRLHLHPDF71A, HRLHLHPDF71H, HRLHLHPDF70S, GUID-9DE0BF67 |
| Texts of two lengths in REPLACING and CONVERTING; BEFORE or AFTER twice | before the run | HRLHLHPDF90C |
| Functions with approximate results of UAR012 (SQRT, LOG, LOG10, EXP, EXP10, VARIANCE, STANDARD-DEVIATION, ANNUITY, PRESENT-VALUE, RANDOM): refused by default and at `measured`; `unguaranteed` gives 39 digits | before the run, `functions.rs` in `cobaltite-ir` | [unspecified-behaviour.md](../docs/unspecified-behaviour.md) |
| SIN, COS, TAN, ASIN, ACOS, ATAN with ARITHMETIC"MF", at every level: their result is COMP-2, not implemented yet | before the run, `functions.rs` in `cobaltite-ir` | HRLHLHCLANU038, pzm1742953020927 |
| A function with a COMP-1 or COMP-2 argument (UAR001, unchanged) | before the run, `functions.rs` in `cobaltite-ir` | HRLHLHCLANU038 |
| An exact numeric function whose form can have more than 39 digits (UAR028): refused by default and at `measured`; `unguaranteed` cuts the result to 39 digits | before the run, `functions.rs` in `cobaltite-ir` | pzm1742953020927, HRLHLHCLANU038 |
| UNSTRING without DELIMITED BY into a number which is not DISPLAY, UAR019, at every level | before the run, `strings.rs` in `cobaltite-ir` | HRLHLHPDFC0B |
| NUMVAL-F of a number whose exponent has no sign, or with more than 16 digits before it | when the statement is reached | GUID-5166B535, HRLHLHPDF790 |
| A start or length outside the item: a literal, or a value | before the run; when the statement is reached | HRLHLHCLANU045F005 |
| An argument outside its range | when the statement is reached | HRLHLHPDF790 |

## Known limits

- National items and their functions are not executed for Micro Focus: its manuals do not tell their bytes.
- `SIN`, `COS`, `TAN`, `ASIN`, `ACOS` and `ATAN` of Micro Focus are not executed: their result is COMP-2, and a function which gives COMP-2 is not implemented yet (UAR001).
- Exact numeric functions whose form can have more than 39 digits (UAR028) are refused by default and run only with `UAR028=unguaranteed` (cut to 39 digits): a program which ran on main, as `FUNCTION SUM` of eleven 38-digit items divided by 11, now stops by default.
- LENGTH-AN, UUID4 and the functions of UTF-8 text (ULENGTH, UPOS, USUBSTR, USUPPLEMENTARY, UVALID, UWIDTH) are not executed yet.
- Java does not have TEST-NUMVAL, TEST-NUMVAL-C, TEST-NUMVAL-F, a part of the result of TRIM, ALL for functions of characters, items of class DBCS, nor the characters of a number with decimals yet.
- Items which share storage in one of the three statements are the point URR061 for Micro Focus and IBM (`cobaltite_ir::shared`, [move-arithmetic](move-arithmetic.md)). GnuCOBOL has no point: UNSTRING reads the sender and the delimiters again for each item (NUM-445); where they are is found once (NUM-510), and a function as delimiter is evaluated once (NUM-515).
- The rows with the state `defect` in the table are known to be wrong.
