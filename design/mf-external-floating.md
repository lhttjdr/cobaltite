# Micro Focus external floating-point items: picture, layout, MOVE and DISPLAY

The core of external floating-point items in Micro Focus COBOL: the data item with its PICTURE and
size, VALUE, elementary MOVE between it and numbers or another external float, group MOVE, DISPLAY
and reference modification, in run, compiled programs and Java. Cases:
[cases/mf-move-floating.tsv](cases/mf-move-floating.tsv), and each program of the refusals and of the values at their edge in [cases/mf-external-float-refusals.tsv](cases/mf-external-float-refusals.tsv). Sources: [evidence](../docs/evidence/README.md#mf-external-floating-point).

## Purpose and limits

- An external floating-point item (`PIC +9.9(3)E+99`, `-9.9(3)E-99`, `-.9(4)E-99`, `+9V9(3)E+99`,
  `+99.E-99`, 1 to 16 digits) stores decimal digits, two signs and a two-digit exponent as characters
  (HRLHLHPDF40G, diagram HRLHLHPDF401IMG).
- Micro Focus only, all levels: the picture form check (`floating_form`, already true in
  `dialects/MF.toml` and `dialects/IBM.toml`) plus `rules.surroundings == MicroFocus` decides it.
  `--dialect GC --rules MF` has the MF surroundings and accepts the item; `--dialect MF --rules GC`
  has GnuCOBOL surroundings and keeps refusing with `has the picture`; IBM keeps its refusal.
- Slice 1a does: the kind and layout; VALUE; MOVE between external float and numeric/numeric-edited/
  internal floating-point items (per exactness rules below); MOVE external float to external float;
  group moves as bytes; DISPLAY of the stored bytes; reference modification as alphanumeric.
- Not in 1a: INSPECT, SORT/MERGE keys and the distinct check/lint `ItemKind` (slice 1b); arithmetic,
  comparison, 88 test, SEARCH, ACCEPT, INITIALIZE, JSON/XML, EXEC SQL, STRING/UNSTRING and intrinsic
  functions (slice 2); elementary MOVE between external float and alphanumeric/alphanumeric-edited
  (unsettled: the MOVE table of HRLHLHPDFA02 has one column "Numeric-Edited External/Internal
  Floating Point"; refused "not yet" in both directions). Every place of these is refused before
  anything runs or at the point of use, as the table in "Refusals" says. An actual decimal point
  in a Micro Focus program with DECIMAL-POINT IS COMMA is refused "not yet" before the run: no
  page tells whether the point byte is then a comma (evidence search, comma point). IBM and
  GnuCOBOL keep their refusal of the picture (XEF-076, XEF-077). A statement outside 1a which
  takes a numeric operand by `number_of`/`integer_of` (PERFORM n TIMES, GO TO ... DEPENDING ON n,
  SET A UP BY n or SET I UP BY A, WRITE/SEND ... ADVANCING n, pointer UP BY n, ALLOCATE size n,
  LINAGE n, DISPLAY UPON ARGUMENT-NUMBER n, CICS/DLI numeric options, a section argument) is
  refused at compile with the old `not supported: A has the picture ...` message, as before 1a:
  it does not reach the run. START WITH SIZE n keeps its existing C05 not-elementary-integer
  refusal (`files.rs:2167`) first.

## Parts

- **Kind and metadata** (`cobaltite-runtime`): `Kind::ExternalFloat(ExternalFloat)` where

  ```rust
  pub enum SignChar { Plus, Minus }    // Plus: '+'/'-'; Minus: ' '/'-' (HRLHLHPDF40G)
  pub enum PointChar { Actual, Assumed }
  pub struct ExternalFloat { pub sign: SignChar, pub exponent_sign: SignChar,
      pub digits: u8, pub before: u8, pub point: PointChar }
  ```

  `digits` = number of `9` (1..=16); `before` = digit positions before the point (0..=digits);
  `point` Actual for `.`, Assumed for `V`. Size = `1 + digits + (Actual as u8) + 1 + 1 + 2`
  = digits + 5 + actual point; `V` takes no byte (HRLHLHPDF40G). The variant is serialized in
  `Meta::kinds` (serde), so compiled programs pass it to `cbl_move_to` and `cbl_display_item` by
  kind index with no new ABI entry. Helper `ExternalFloat::new(digits, before, point, sign,
  exponent_sign)` builds it; IR lowering and the Java translator both build it from the analysed
  `Picture` (`picture.digits`, `picture.scale`: `before = digits - scale`, `point` from `.`);
  runtime does not depend on semantics.
- **Runtime** (new module `external_float.rs` of crate cobaltite-runtime): format, parse and conversion
  rules; `moves.rs` routes MOVE/DISPLAY; `Fault::ExternalFloat(String)` carries the "not yet" text.
- **IR** (`crates/cobaltite-ir`): `kind_by_picture` returns the new kind for MF (otherwise the
  existing `has the picture` refusal); VALUE check; MOVE category check; one helper
  `refuse_external_float(node, statement, places)` called by every statement that does not handle
  the kind; check `--for` reports these compile refusals through the same lowering (`refusals.rs`).
- **Compiled** (`cobaltite-native`, `cobaltite-llvm`): no new ABI entry; `cbl_move_to` /
  `cbl_display_item` call the runtime functions; numeric accessors (`cbl_n_item`,
  `floating_decimal`) refuse "not yet" if reached.
- **Java** (`crates/cobaltite-java`, pure Java, second implementation): an external float item is
  stored as a Java `String` of its bytes (like PIC X), so group moves, REDEFINES, reference
  modification and DISPLAY of characters keep the bytes unchanged. `Format::ExternalFloat(ExternalFloat)`
  (from `Place.kind` and `Format::of_item` off the analysed picture) gives field type `String`.
  `Cobol.java` gets static methods mirroring the Rust rules with the same words: `externalFromNumber`,
  `externalToNumber`, `externalFromExternal`, `externalToFloat`/`externalFromFloat`,
  `externalCheck`; `texts.rs::moved` routes to them before the number/text branches; `sent.rs` takes
  an external float sender like a number sender only when no receiver can change it. Java throws
  `IllegalStateException` with the Rust text; `arithmetic_cases` compares the words and status.
- **Semantics/check/lint/graph**: unchanged in 1a (check/lint messages are slice 1b); plain check
  keeps `A is floating point, but has to be an integer` in an integer context. `semantics/types.rs`
  maps `Category::ExternalFloat` to `Kind::Float` / `ItemKind::FloatingPoint` as today, so plain
  check and lint messages, rules pairs, `probe.rs`, options-dump hashes and graph output do not
  change. Layout comes from picture positions. `test` (check --for) reports the new compile
  refusals because it lowers the program.

## Data and states

- **Stored form** (characters, local charset): `<sign><significand>[.<frac>]E<expsign><dd>`, where
  the sign and exponent sign are `+`/`-` (picture `+`) or space/`-` (picture `-`), digits are ASCII
  `0`-`9`, exponent is two digits `00`-`99` (HRLHLHPDF40G). `-` sign shows a blank for plus.
- **Value and exponent**: significand digits D (length `digits`, first digit the aligned leading
  digit), point after `before` digits; value = int(D) × 10^(E − (digits − before)). An aligned
  decimal value v with floor-exponent e (10^e ≤ |v| < 10^(e+1)) has `E = e + 1 − before`
  (CLANU036: "the leftmost non-zero digit, if one exists, is aligned on the leftmost digit
  position: the exponent is adjusted accordingly"). E must be in −99..=99.
- **Exact conversion to external float** (one function for numeric literal, numeric/numeric-edited
  item, COMP-1/COMP-2, external float):
  1. `v = 0` (including −0 and all-zero bytes) → refuse "not yet" (zero: no page tells digits or sign).
  2. Let `s` be the exact significant decimal digits of |v| (no trailing zeros removed only for
     zero; trailing zeros of an integer count as zeros to fill, e.g. 12.5 → `125`, 0.00125 → `125`).
     `cut` = first `digits` digits of the exact expansion truncated; `round` = the same rounded
     half away from zero at the `digits`-th digit (a first discarded digit of 5 or more carries,
     with carry out). If `cut != round` → refuse "not yet" (last digit cut or rounded: no page
     tells). Since the round is half away from zero, `cut == round` exactly when the first
     discarded digit is 0 to 4: the discarded tail is then below half a unit at the cut digit,
     and D = cut = round with no rounding needed (look-alikes that run: 1.2341 to 4 digits gives
     1234; 124 to 2 digits gives 12; COMP-1/2 0.00125 to 4 digits gives 1250). If the first
     discarded digit is 5 to 9 (the tail is half a unit or more), `cut != round` and the MOVE is
     refused: 1.2345 to 4 digits (1234 vs 1235), 125 to 2 digits (12 vs 13), 12345 to 4 digits,
     1.234 (binary 1.23399…) from COMP-1/2, 8.7 from COMP-1/2.
  3. `E = e + 1 − before`; if E < −99 or E > 99 → refuse "not yet" (exponent must be PIC 99, 40G;
     covers 1E+100 and 1E-101).
  4. A02: "the data is converted first to or from its equivalent internal floating-point value".
     No page tells whether that value is COMP-1 or COMP-2, so both must give D: format v as COMP-1
     (nearest f32) and as COMP-2 (nearest f64); each must be finite and non-zero (else refuse
     "overflow/underflow"), and rounded at `digits` significant digits each must give D (else refuse
     "COMP-1 and COMP-2 do not give the same digits"). 12.5 and 0.00125 (4 digits) pass; 0.1 at 16
     digits, 1234567890123456 at 16 digits and 4E+38 fail.
  5. Encode: sign character, D with the actual point inserted after `before` digits (or no point
     for V), `E`, exponent sign character, two digits of |E|.
- **Parse from external float** (external float → number, numeric-edited, internal float, external
  float): validate every byte against the picture (sign byte allowed set, point byte `.`, digits
  0-9, `E`, exponent sign allowed set, two digit exponent); invalid byte → refuse "not yet" with
  the byte and the picture, before any target byte changes. All significand digits zero → refuse
  "not yet" (zero). Value = signed int(D) × 10^(E − (digits − before)).
- **To number / numeric-edited**: standard alignment of CLANU036: align by decimal point, zero fill
  or truncation at either end, low-order digits cut (NUM-097: +1.250E+02 → 00125000; +1.250E-02 →
  00000012 into PIC 9(5)V9(3)). Sign of the receiver per its own rules.
- **To internal float COMP-1/COMP-2**: convert the decimal value directly to the receiver's
  precision, but only when both possible equivalent internal values lead to the same bytes: to
  COMP-1, `f32(v)` must equal `f32(f64(v))`; to COMP-2, `f64(v)` must equal `f64(f32(v))`. Else
  refuse "not yet" (0.1 to COMP-2 refused, to COMP-1 accepted; 12.5 both accepted).
- **External float to external float**: same exact-conversion function (steps 1-4, A02 applies to
  moves from and to external float) over the parsed value with the receiver's digits/before; more
  digits give cut != round → refuse "not yet". An exact 16-digit copy whose COMP-1 and COMP-2
  digits differ is refused by step 4, not run (e.g. a copy of `+1.000000000000000E-01` at 16
  digits); an exact copy whose value both precisions give (12.5, 125) runs (MFL-049).
- **Group moves**: when either operand is a group (not elementary), A02 says "Any move that is not
  an elementary move is treated exactly as if it were an alphanumeric to alphanumeric elementary
  move": bytes are copied, no conversion or validation. A group containing A, a group moved into A's
  group, and text moved to X REDEFINES A (redef.cbl) run bytes.
- **DISPLAY**: shows the stored bytes as they are (HRLHLHPDF40G); never `Floating::display_with_exponent`
  (which is for COMP-1/COMP-2, HRLHLHPDF80D).
- **Reference modification**: operates as an alphanumeric item of the same size (HRLHLHCLANU045F005):
  `A(2:3)` is characters as bytes; as a sending item it is text and follows the elementary text
  rules (to a number it is the characters as a number MOVE, not external float parsing; `1.2` to
  PIC 9(4) therefore stops with error 163 as NUM-220, not 0012, MFL-051; to an external float
  refused "not yet"). Where the item's sign is blank (`-` picture), the refmod includes or
  excludes that space by position as alphanumeric.

## Steps

1. Semantics: picture parsed (`Category::ExternalFloat`, form check under `floating_form`), layout
   sized from positions; JUSTIFIED check refuses for MF before lowering; VALUE literal not checked here.
2. Lowering: `kind_by_picture` builds the kind for MF (`rules.surroundings == MicroFocus`), else
   returns `not supported: <name> has the picture <text>`. A JUSTIFIED refusal stops lowering at
   once. VALUE of an external float is checked where the item is lowered: only a text literal equal
   to a valid exact external form is accepted and stored as its bytes (checked with the same parse
   rules, zero refused); every other literal or figurative constant is a compile refusal "not yet".
3. Lowering MOVE: group moves keep the raw bytes path (no check). An elementary MOVE is checked by
   `check_move`: allowed senders/receivers of external float are numeric literal (not zero? value
   zero is caught at run), numeric item, numeric-edited item, internal float, external float;
   elementary text/alphanumeric-edited on either side is refused "not yet" at compile, before any
   statement is built. No value-dependent refusal happens at compile (zero, digits, float
   agreement, exponent, invalid bytes are run-time faults), so check cannot disagree with run.
4. Lowering every other statement names its operands: if any operand (sender, receiver, key,
   subject, argument) is an external float in a statement not in slice 1a, it returns the "not yet"
   or page refusal at that statement's syntax node before the statement is built (list in
   Refusals). One helper in `cobaltite-ir` does this so a new statement cannot forget it.
   Statements which take a numeric operand through `Lowerer::number_of`, `integer_of` or
   `integer_receiver` without being arithmetic (PERFORM n TIMES, GO TO ... DEPENDING ON n, SET
   A UP BY n, SET I UP BY A, WRITE/SEND ... ADVANCING n, pointer UP BY n, ALLOCATE size n,
   LINAGE n, DISPLAY UPON ARGUMENT-NUMBER, CICS/DLI numeric options, section arguments) refuse
   at compile with the old `not supported: A has the picture <picture>` of the item's declaration
   (`external_float.rs::has_picture_refusal`), as they did before 1a; they never compile and stop
   at the run. START WITH SIZE n keeps its existing `HRLHLHPDFC05` not-elementary-integer refusal
   before `integer_of` (`files.rs:2167`). Plain check keeps the old semantics text `A is floating
   point, but has to be an integer` for integer contexts (check/lint messages are slice 1b). The
   arithmetic statements keep their "not yet" (slice 2) message and DIVIDE REMAINDER its page
   refusal, because they build expressions with `computed_of` and are guarded in `compute_for`.
5. Runtime MOVE (`moves::move_to`): new top branches for `Kind::ExternalFloat` as sender and/or
   receiver run the exact/parse rules; they return `Fault::ExternalFloat(text)` before writing any
   byte of the target (target is a fresh buffer or only written after the check succeeds). Compiled
   and run share this code; Java does the equivalent in `Cobol.java` and throws the same text.
   Interp executes the same runtime call.
6. DISPLAY (`display_as`): external float returns `bytes.to_vec()`; compiled and Java do the same.
7. Java translation mirrors steps 3-6; unsupported statement guards run at translation (compile
   refusal) with the same words as the Rust IR.

## Decisions

- **VALUE allowed for MF.** HRLHLHPDF40R is later than HRLHLHPDF40G and its `[MF]` line says the
  VALUE clause "may be used with external floating-point data items" (and 88 condition-names with
  external float are allowed, HRLHLHPDF60I). COBCH0635/0636 of Visual COBOL 11/12 messages conflict
  (error titles, dialect unnamed); 40R wins. DAT-151 leaves `unsettled` and runs only the exact
  text literal of the external form; other literal forms (numeric, floating, ZERO, SPACES, inexact
  text, zero) are refused "not yet" at compile.
- **JUSTIFIED refused by HRLHLHPDF40B and HRLHLHPDF40G** ("The following clauses are invalid with external floating-point
  items: BLANK WHEN ZERO JUSTIFIED VALUE"; HRLHLHPDF40B: JUSTIFIED cannot be specified for external or internal floating-point items): it runs today (just.cbl), so this stops a program that ran; MF only, IBM/GC unchanged. Message (id `check.data.justified`, new, in semantics beside `number_clauses.rs`): `A cannot have JUSTIFIED, as its picture +9.9(3)E+99 is an external floating-point item: leave the clause out`. The test and row use exactly these words.
- **BLANK WHEN ZERO** already refused today (`number_clauses.rs`); unchanged. **SIGN and
  SYNCHRONIZED** are documentary (HRLHLHPDF40M, 40G): accepted, no effect. **OCCURS (HRLHLHPDF40F), REDEFINES
  (HRLHLHPDF40K), RENAMES** are allowed by HRLHLHPDF40G: layout and moves work as for any item.
- **Group moves run bytes** (A02 non-elementary rule); only elementary moves convert.
- **Elementary alphanumeric/alphanumeric-edited ↔ external float refused "not yet"** both
  directions: the A02 MOVE table has one column "Numeric-Edited External/Internal Floating Point"
  with Alphanumeric → Yes/4b; whether that value is for internal or external floating point is not
  unambiguous, and no page found settles it. Refused at compile before bytes change, in run,
  compiled, Java and check --for.
- **Arithmetic and conditions**: HRLHLHPDF802 (ADD), HRLHLHPDFC08 (SUBTRACT), HRLHLHPDFA03 (MULTIPLY), HRLHLHPDF80E (DIVIDE formats 1-3) and HRLHLHPDFB01 (PERFORM arithmetic) are `[OSVS][VSC2][MF]` and allow floating-point items wherever a numeric item is allowed, not where an integer is required; they tell no precision or conversion for an external float, so such arithmetic is refused "not yet" (slice 2). HRLHLHPDF80E also says "When Format 4 or 5 is used, no floating-point data items or literals may be specified": DIVIDE with REMAINDER (formats 4, 5) is refused by the page, not "not yet". HRLHLHPDF903 (EVALUATE) is `[VSC2][MF]` with its own wording, "Where identifiers are permitted, they can reference floating-point data items", and tells no precision; EVALUATE with an external float is refused "not yet" (slice 2).
- **Unsettled cases never guessed** (evidence search recorded; policy refuse): zero (positive or
  negative), last digit cut vs round, COMP-1 vs COMP-2 equivalent, exponent beyond ±99,
  overflow/underflow, invalid bytes read, binary→external values whose cut and round differ. All are
  `Fault::ExternalFloat` at the point of use, told "not yet", same text in run, compiled, Java.
  Exact values whose float32 and float64 readings agree run (12.5, 0.00125 at 4 digits).
- **DISPLAY bytes, not exponent notation**: external float is characters; `Floating::display_with_exponent`
  (HRLHLHPDF80D) is for internal COMP-1/COMP-2 only.
- **Reference modification is alphanumeric** of the same size (HRLHLHCLANU045F005); it does not
  parse or validate the whole item.
- **CALL**: BY REFERENCE passes the address, BY CONTENT makes an additional item with the same
  description and contents passed BY REFERENCE (HRLHLHPDF804, General Rules): both run layout
  bytes and the callee may write them (then MOVE A TO N parses the new bytes). BY VALUE takes a
  class numeric, object or pointer item (HRLHLHPDF804) and external float is its own category
  "external floating-point" (HRLHLHPDFA02), so BY VALUE and literal are refused "not yet".
  Formal picture `+9.9(3)E+99` in LINKAGE builds the same kind and obeys the same rules (MFL-054).
- **MOVE external float to a number truncates low-order digits** because the numeric receiver
  rules align by decimal point with zero fill or truncation at either end (HRLHLHCLANU036); NUM-097
  shows 00000012 for 0.0125 into PIC 9(5)V9(3). No ROUNDED on MOVE.
- **DECIMAL-POINT IS COMMA refuses an actual point "not yet" at compile**: the evidence search
  (comma point) found no page telling whether the point byte is then a comma; an assumed point
  (`V`, no point byte) runs. The guard is at the item kind in `kind_with_any_characters`
  (`external_float::comma_point`), with a fallback in `kind_by_picture` for other callers.
- **check/lint keep the floating-point mapping in 1a** (PM decision); distinct `ItemKind` for
  external float, rule-table pairs and options-dump hashes are slice 1b.
- **Messages are unregistered "not yet"** (no UAR/UDI code): the guide tells them (docs/using en, zh,
  ja); no registry code is added in 1a.

## Refusals

All words are exact; tests name a stable part (in `--- told`). Compile refusals (IR/Java, at the
owning node, before anything runs; check --for prints them):

| Condition | Words (after `not supported: ` where shown) | Page | Row |
| --- | --- | --- | --- |
| Picture not MF | `A has the picture +9.9(3)E+99` (existing) | 40G | MFL-055 |
| DECIMAL-POINT IS COMMA with an actual point, Micro Focus only | `not yet: A is an external floating-point item with an actual decimal point, and the program has DECIMAL-POINT IS COMMA: no page tells whether its point byte is a comma (HRLHLHPDF40G)`; IBM and GnuCOBOL keep `A has the picture +9,9(3)E+99` | 40G; none: comma point | XEF-070, XEF-076, XEF-077 |
| Numeric operand outside 1a (PERFORM n TIMES, GO TO ... DEPENDING ON, SET UP BY, ADVANCING, pointer UP BY, ALLOCATE size, LINAGE, and the other `number_of`/`integer_of` places; START WITH SIZE keeps its C05 refusal) | `not supported: A has the picture +9.9(3)E+99` (as before 1a; XEF-062..069) | 40G | XEF-062..069 |
| JUSTIFIED | `A cannot have JUSTIFIED, as its picture +9.9(3)E+99 is an external floating-point item: leave the clause out` (id `check.data.justified`, semantics beside `number_clauses.rs`, MF only) | HRLHLHPDF40B, HRLHLHPDF40G | MFL-041 |
| VALUE not exact text form | `not yet: the VALUE of A is not yet a text literal of its external form (HRLHLHPDF40R)` / `not yet: the VALUE "..." of A is not the external form of its picture +9.9(3)E+99: <why>` / `not yet: a VALUE of zero for A (HRLHLHPDF40R)` | 40R | MFL-040 |
| MOVE elementary text/alphanumeric-edited → external (also MOVE SPACES, and MOVE CORRESPONDING where the corresponding item is text) | `not yet: this MOVE to A, as moving alphanumeric or alphanumeric-edited data to an external floating-point item is not yet done (HRLHLHPDFA02)` | A02 | MFL-050 |
| MOVE external → elementary text/alphanumeric-edited (also MOVE CORRESPONDING where the corresponding item is text) | `not yet: this MOVE from A, as moving an external floating-point item to alphanumeric or alphanumeric-edited data is not yet done (HRLHLHPDFA02)` | A02 | MFL-050 |
| MOVE CORRESPONDING group ↔ group containing A (plain group MOVE is bytes) | each pair is an elementary move by the MOVE rules above: external↔external exact runs, numeric↔external runs/not yet, text pair refused not yet | A02 | MFL-049, MFL-050 |
| SET condition-name TO TRUE / FALSE on an 88 of A (definition accepted, 40R, 60I) | TRUE moves the associated value by the MOVE rules: a numeric literal runs exact (12.5), a text literal of the external form is refused with the MOVE elementary text message; FALSE refused `not yet: SET OK TO FALSE, where OK is defined on the external floating-point item A: no page tells which bytes make it false`; testing OK (IF) refused as comparison | 40R, HRLHLHPDF60I | MFL-049, MFL-050, MFL-053 |
| ADD/SUBTRACT/MULTIPLY, DIVIDE formats 1-3, COMPUTE, PERFORM arithmetic with external float | `not yet: <ADD/SUBTRACT/...> with the external floating-point item A: the page allows floating-point items as numeric operands, and no page tells the precision of arithmetic with an external float (slice 2)` | HRLHLHPDF802, HRLHLHPDFC08, HRLHLHPDFA03, HRLHLHPDF80E, HRLHLHPDFB01 (`[OSVS][VSC2][MF]`) | MFL-052 |
| DIVIDE with REMAINDER (formats 4 and 5) with external float | `A cannot be used in DIVIDE with REMAINDER, as no floating-point data items or literals may be specified when Format 4 or 5 is used (HRLHLHPDF80E)` | HRLHLHPDF80E | MFL-052 |
| Comparison/condition, EVALUATE (`[VSC2][MF]`), 88 test | `not yet: <comparison> with the external floating-point item A: no page tells its precision (slice 2)` / `not yet: EVALUATE with the external floating-point item A: HRLHLHPDF903 allows it for VSC2 and MF and tells no precision (slice 2)` / `not yet: testing the condition-name OK, which is defined on A (slice 2)` | HRLHLHPDF903 (`[VSC2][MF]`; for EVALUATE) | MFL-053 |
| Class condition | `A cannot be used in a class condition, as class conditions cannot be used for external floating-point items` | 60H | MFL-053 |
| ACCEPT | `not yet: ACCEPT with the external floating-point item A: the page allows it (HRLHLHPDF801); slice 2` | 801 | MFL-053 |
| INSPECT | `not yet: INSPECT with the external floating-point item A: the page allows it (HRLHLHPDF90C); slice 1b` | 90C | MFL-053 |
| SORT/MERGE KEY | `not yet: SORT key E, an external floating-point item: the page allows it (HRLHLHPDFC04, HRLHLHPDFA01); slice 1b` | C04, A01 | MFL-053 |
| INITIALIZE (elementary, group/table containing A, and REPLACING) | `not yet: INITIALIZE of A (or of G, which has A): no page tells the initial value of an external floating-point item (HRLHLHPDF90B leaves it out)` — `refuse_external_float` descends into groups and tables before `zero_or_space` (lower.rs:3908) would give A spaces | HRLHLHPDF90B | MFL-053 |
| STRING/UNSTRING | `not yet: STRING with the external floating-point item A: no Micro Focus page tells it` | — | MFL-053 |
| SEARCH/SEARCH ALL | `not yet: SEARCH with the external floating-point item E (HRLHLHPDFC01); slice 2` | C01 | MFL-053 |
| CALL BY VALUE / literal | `not yet: CALL BY VALUE of the external floating-point item A: BY VALUE takes a class numeric, object or pointer item (HRLHLHPDF804)` | 804 | MFL-053 |
| Intrinsic function (any argument, text or numeric; e.g. TRIM, UPPER-CASE, SUM, LENGTH) | `not yet: FUNCTION <name> with the external floating-point item A (slice 2)` — guard in `functions.rs::function_with_arguments` after the name is known and before text/number dispatch; defense explicit arm in `strings.rs::characters_of`, so TRIM/UPPER-CASE cannot run on the bytes | — | MFL-053 |
| JSON/XML GENERATE | `not yet: JSON GENERATE with the external floating-point item A: the page defines the conversion (HRLHLHPDFC0G); slice 2` | C0G | MFL-053 |
| EXEC SQL host variable (elementary, group/table host or element, every precompiler: Oracle, OpenESQL/ODBC, DB2, HiRDB, none) | `not yet: EXEC SQL with the external floating-point host variable A (slice 2)` — ONE new guard `crates/cobaltite-ir/src/sql.rs::external_float_host(name, place, node)` called for every backend, before/with host item collection (not inside `if self.oracle.is_some()`), names the item; group/table expansion asks it for every element before a Host is built. `no_host_variable` is called only when `self.oracle.is_some()` (filters at 2170 and 3422) and returns `Option<&'static str>` without the item name, so it is NOT the place (Oracle gets the same guard; its Pro*COBOL reasons stay there) | — | MFL-053, MFL-055 |
| SCREEN SECTION item | `not yet: A on the screen, as an external floating-point item is not yet handled (the page forbids USING and TO: COBCH1958, Visual COBOL 12.0 messages)` | COBCH1958 | MFL-053 |
| REPORT WRITER item | `not yet: REPORT item A, an external floating-point item (slice 2)` | — | MFL-053 |
| READ INTO/WRITE FROM elementary external | goes through MOVE rules above (text record ↔ external refused "not yet") | A02 | MFL-054 |

Run-time refusals (before any target byte is written; `Fault::ExternalFloat(text)`, same text in
run, compiled, Java; check cannot know them):

| Condition | Words (start) | Row |
| --- | --- | --- |
| Zero value (literal 0, ZERO, item zero) | `not yet: MOVE of zero to the external floating-point item A: no page tells the digits or the sign of zero` | MFL-042 |
| Last digit cut vs round | `not yet: MOVE of <value> to A, which has <digits> digit positions: the last digit would be cut or rounded, and no page tells which` | MFL-043, MFL-046, MFL-049 |
| COMP-1 and COMP-2 differ | `not yet: MOVE of a value to A, whose picture ... has <digits> digits: COMP-1 and COMP-2 do not give the same digits, and no page tells which is the equivalent internal floating-point value (HRLHLHPDFA02)` | MFL-044 |
| Exponent/overflow/underflow | `not yet: MOVE of a value to A: the exponent must be a PIC 99 (HRLHLHPDF40G)` / `... overflow (COMP-1)` / `... underflow (COMP-1)` | MFL-045 |
| Invalid bytes read | `not yet: MOVE from the external floating-point item A, whose bytes <bytes> are not those of its picture <pic>: <why>` (why: sign byte, digit position, `.`, `E`, exponent sign, exponent digits) | MFL-048 |
| Zero bytes read | `not yet: MOVE from the external floating-point item A, which is zero: no page tells the value or the sign of zero` | MFL-042 |
| External → internal float, COMP-1/2 differ | `not yet: MOVE from A to the internal floating-point item F: no page tells whether the equivalent internal value is COMP-1 or COMP-2 (HRLHLHPDFA02)` | MFL-047 |
| Runtime guard of a statement refused at compile (if the IR guard is dropped) | the compile words with `not yet:` at the point of use; tested as the compile refusal | MFL-052, MFL-053 |

A compile refusal happens before anything runs: no initial value is stored, no statement is built.
A run-time refusal happens at the MOVE before the target bytes change and before the program prints
anything for that statement.

## Audit of places which read a kind

Every `Kind::Floating` site of the repository (151 lines in 49 files) has its 1a decision. A new
variant `Kind::ExternalFloat` is matched by no existing `Kind::Floating(_)` arm; arms with `_` or
`matches!` need the explicit decision given here. `kind_by_picture` callers: `ir/lower.rs:3335,
3357,3390`, `ir/prototypes.rs:199,310`, `ir/reports.rs:832`, `ir/screens.rs:1036` — all get
the new kind from `kind_by_picture`; LINKAGE runs (MFL-054), reports and screens refuse
"not yet" at the item (MFL-053).

| File | Lines | 1a decision |
| --- | --- | --- |
| `crates/cobaltite-description/src/given.rs` | 96 | description values: explicit `Kind::ExternalFloat` arm refuses 'not yet: a value in the description for <name>'; other classifications exclude ExternalFloat from Number/Floating (P1) |
| `crates/cobaltite-description/src/markup.rs` | 179, 323, 1142, 1201 | JSON/XML conversion helpers: explicit ExternalFloat arms at 179, 323, 1142 return false or the JSON/XML 'not yet' error, 1201 is_numeric false; IR refuses earlier (markup.rs:1196, 1274) |
| `crates/cobaltite-description/src/sql.rs` | 1230, 1457, 2733, 5505, 5506, 5507, 5577, 5578, 5579, 6575, 6834, 6868, 7070, 7334, 7337, 7345, 7356, 9877 | EXEC SQL backend: host-kind classification and conversions get an explicit ExternalFloat arm refusing 'not yet: EXEC SQL with the external floating-point host variable A'; the ONE compile refusal is cobaltite-ir/src/sql.rs::external_float_host (independent of Oracle), these are guards of the description layer |
| `crates/cobaltite-description/src/sql/to_database.rs` | 1415 | host value is_numeric: ExternalFloat excluded; host variable refused at ir/sql.rs::external_float_host |
| `crates/cobaltite-description/src/sql/to_odbc.rs` | 957, 958, 2039, 2047, 2376, 2403, 2428 | ODBC host receiving/sending: explicit ExternalFloat arm refuses 'not yet' (host variable refused at ir/sql.rs::external_float_host) |
| `crates/cobaltite-interp/src/lib.rs` | 2859 | value_of internal Kind::Floating; explicit ExternalFloat arm returns Fault::ExternalFloat('not yet') instead of falling to number() (statements using it are refused before) |
| `crates/cobaltite-ir/src/arithmetic.rs` | 73, 99 | arithmetic numeric-expression predicates exclude ExternalFloat; the arithmetic statement guard refuses 'not yet' (MFL-052) |
| `crates/cobaltite-ir/src/external_float.rs` | 13-105 | helpers: kind/place/value/expression scan, `refuse_external_float`, `external_float_mentioned`, `has_picture_refusal` (old numeric-operand refusal, XEF-062..069), `comma_point`/`comma_point_refusal` (XEF-070) |
| `crates/cobaltite-ir/src/bits.rs` | 231 | comparison with b"" literal: explicit ExternalFloat arm refused 'not yet' by the comparison guard (MFL-053) |
| `crates/cobaltite-ir/src/calls.rs` | 99, 332, 394, 618, 627, 1050, 1053, 1244, 1465, 1494, 1516 | CALL: formal conformance compares ExternalFloat metadata (99, 332); BY REFERENCE/CONTENT passes bytes (exclude ExternalFloat from internal-float system-area/by-value arms 394, 618, 627, 1050, 1053, 1494, 1516); 1244, 1465 build internal Floating for the system area, unchanged; BY VALUE refused at 1050/1053 branch (MFL-054) |
| `crates/cobaltite-ir/src/conditions.rs` | 701, 708, 853, 1392, 1446, 1527 | comparison/condition operands: the condition guard refuses ExternalFloat 'not yet' where a relation or 88 test is lowered; 88 definition accepted (40R, 60I); class condition refused at environment.rs:426 (MFL-053) |
| `crates/cobaltite-ir/src/conventions.rs` | 367 | RETURNING item is_other: ExternalFloat excluded (not numeric), so the class rule treats it as other; not numeric for RETURNING (P10) |
| `crates/cobaltite-ir/src/environment.rs` | 426 | class condition check: explicit ExternalFloat arm refuses per HRLHLHPDF60H ('class conditions cannot be used for external floating-point items'), page refusal for MF (MFL-053) |
| `crates/cobaltite-ir/src/files.rs` | 1829, 2002, 2016 | READ INTO/WRITE FROM: is_number excludes ExternalFloat; elementary external follows MOVE rules (text side refused 'not yet'), group runs bytes (MFL-054) |
| `crates/cobaltite-ir/src/floating_stores.rs` | 23 | only internal Kind::Floating stores computed results; ExternalFloat arithmetic is refused before (MFL-052) |
| `crates/cobaltite-ir/src/functions.rs` | 813, 1069 | 813 is `is_text` (text-vs-number classification; not a refusal place): refusal is added in `function_with_arguments` before dispatch for any argument kind ExternalFloat; 1069 is ACCEPT of `functions.rs::accept` (internal floating arm): explicit ExternalFloat arm refuses 'not yet ... HRLHLHPDF801; slice 2' (MFL-053) |
| `crates/cobaltite-ir/src/lib.rs` | 1278, 1430 | Place::is_float is internal floating only (unchanged); doc line unchanged (MFL-046) |
| `crates/cobaltite-ir/src/lower.rs` | 1399, 1410, 2547, 3298, 3447 | 1399, 1410 internal float rules unchanged; 2547 VALUE: ExternalFloat branch accepts only the exact text form and refuses other literals 'not yet' (MFL-039, MFL-040); 3298 DECIMAL-POINT IS COMMA actual point refusal, Micro Focus only (`comma_point`); 3447 kind built in kind_by_picture (K); `zero_or_space` wildcard would give an external float Space: INITIALIZE guard descends groups/tables and refuses 'not yet' before it (MFL-053) |
| `crates/cobaltite-ir/src/markup.rs` | 1196, 1274, 1364, 1375 | JSON/XML GENERATE: explicit ExternalFloat arm at 1274 refuses 'not yet' (HRLHLHPDFC0G, GUID-D30D5ACA; MFL-053); 1196 is_numeric includes ExternalFloat for suppressed items; 1364 has_decimals counts it; 1375 MF refusal keeps for internal float |
| `crates/cobaltite-ir/src/objects.rs` | 780, 781, 1413 | objects map Usage::Float/Double (COMP-1/2) to Java float/double; ExternalFloat has Usage DISPLAY and is not matched (unchanged) |
| `crates/cobaltite-ir/src/operands.rs` | 452, 1136, 1155, 1167, 1179, 1399 | 452 is `cut_operands`, GC start/length reference-modification expressions (not MF refmod, which is an item part): ExternalFloat falls `_ => {}` and is not applicable (MF-only kind; GC rules refuse the picture); `number_of` 1136, `integer_of` 1155, `integer_receiver` 1167 and `changed_number` 1179 refuse an external float at compile with `has_picture_refusal` (old `not supported: A has the picture ...`, XEF-062..069); `as_number` 1399 accepts it only inside arithmetic expressions, guarded in `compute_for` (MFL-052) |
| `crates/cobaltite-ir/src/os_vs.rs` | 355 | ARITHMETIC OSVS with floating point: arithmetic guard refuses ExternalFloat first (MFL-052); explicit arm same not-yet for safety |
| `crates/cobaltite-ir/src/outside.rs` | 96 | ACCEPT: explicit ExternalFloat arm refuses 'not yet: ACCEPT with the external floating-point item A: the page allows it (HRLHLHPDF801); slice 2' (MFL-053) |
| `crates/cobaltite-ir/src/screens.rs` | 276 | screen item: explicit ExternalFloat arm refuses 'not yet: A on the screen ... (COBCH1958)' (MFL-053) |
| `crates/cobaltite-ir/src/sections.rs` | 531, 570 | section parameter assignment numeric fast path excludes ExternalFloat; general MOVE rules apply (MFL-054) |
| `crates/cobaltite-ir/src/show.rs` | 575 | diagnostic show of a place: ExternalFloat shown with '@' (characters), not '#' (number) |
| `crates/cobaltite-ir/src/sorting.rs` | 240 | SORT/MERGE KEY: explicit ExternalFloat arm refuses 'not yet ... (HRLHLHPDFC04, HRLHLHPDFA01); slice 1b' (MFL-053) |
| `crates/cobaltite-ir/src/sql.rs` | 2117 | 2117 is `sqladr_indicator` for CALL SQLADR (a binary indicator's sign), NOT the host-variable check: internal Floating arm unchanged, ExternalFloat falls `_ => Ok(true)` (not a binary number); the ONE EXEC SQL refusal is the new backend-independent guard `external_float_host` in this file (not `no_host_variable`, which runs only under Oracle: `if self.oracle.is_some()` at 2170 and 3422, and returns no name); it returns `not yet: EXEC SQL with the external floating-point host variable A (slice 2)` for every precompiler and group/table element (MFL-053, MFL-055) |
| `crates/cobaltite-ir/src/statements.rs` | 792, 814, 869, 929, 1277, 1397, 1495, 1879, 2012, 2829, 3114, 3488, 3520, 3627, 3631 | statements: numeric fast paths and de-edit predicates exclude ExternalFloat (792, 814, 869, 929, 1277, 1397, 1495, 1879, 2012, 2829, 3114, 3488, 3520); MOVE check_move/check at 3627, 3631: ExternalFloat allowed with numeric literal/item/edited/internal/external, elementary text/alphanumeric-edited refused 'not yet' both ways, group bytes before this (MFL-037..MFL-050); the arithmetic statement guard refuses ADD/SUB/MUL/DIV/REMAINDER/COMPUTE (MFL-052) |
| `crates/cobaltite-ir/src/strings.rs` | 76, 782, 826, 836, 1043 | 76 is `characters_of` (text operand of intrinsic functions such as TRIM/UPPER-CASE and statements), whose wildcard `_ => Ok(operand)` would take external-float bytes: add explicit ExternalFloat arm refusing 'not yet' (defense; function guard is in functions.rs::function_with_arguments); 782/826/836/1043 STRING/UNSTRING/INSPECT refused 'not yet' at statement (INSPECT slice 1b) (MFL-053) |
| `crates/cobaltite-java/src/assigned.rs` | 570, 575 | is_number excludes ExternalFloat; MOVE routes through texts.rs external helpers (MFL-037..MFL-050) |
| `crates/cobaltite-java/src/calls.rs` | 2573, 3578 | CALL numeric decoding/format: explicit ExternalFloat arm returns None/'not yet'; BY REFERENCE/CONTENT passes String bytes (MFL-054) |
| `crates/cobaltite-java/src/places.rs` | 368 | floating_of returns internal Floating only; ExternalFloat not an internal float (None) (K) |
| `crates/cobaltite-java/src/procedures.rs` | 1249 | is_number excludes ExternalFloat (arithmetic refused before) (MFL-052) |
| `crates/cobaltite-java/src/rules.rs` | 87 | float rules check only internal Floating; ExternalFloat bytes are characters and unaffected |
| `crates/cobaltite-java/src/sent.rs` | 355 | sent numeric sender: is_number excludes ExternalFloat; an external float sender is taken as a place/string and converted per receiver (K, M) |
| `crates/cobaltite-java/src/sorting.rs` | 55 | SORT key float decoding: explicit ExternalFloat arm throws 'not yet'; SORT refused at translation (MFL-053) |
| `crates/cobaltite-java/src/stored.rs` | 119 | Format::kind / new Format::ExternalFloat(ExternalFloat) from Place.kind and item picture; Java field type String; of_item builds it (K) |
| `crates/cobaltite-java/src/unknown.rs` | 82, 95 | unknown-bytes tracking: ExternalFloat bytes are characters, not internal float; 82 apart rule excludes it, 95 include it as viewed characters so group/redefine bytes are tracked (K) |
| `crates/cobaltite-llvm/src/emit/sql.rs` | 31 | SQL emit checks internal hexadecimal float; EXEC SQL host variable refused at ir/sql.rs::external_float_host before emit (unchanged) |
| `crates/cobaltite-native/src/lib.rs` | 746, 863 | cbl_n_item and floating_decimal: explicit ExternalFloat arm fails 'not yet: reading the external floating-point item A as a number (slice 2)'; arithmetic/comparison refused before (MFL-052, MFL-053) |
| `crates/cobaltite-rules/src/kinds.rs` | 34, 52 | rules ItemKind::FloatingPoint unchanged in 1a; distinct kind is slice 1b (PM D5) |
| `crates/cobaltite-rules/src/probe.rs` | 170 | probe picture only for ItemKind::FloatingPoint; unchanged in 1a (slice 1b) |
| `crates/cobaltite-runtime/src/calls.rs` | 416 | CALL argument display of internal Floating (COMP-2) unchanged; external float bytes displayed as bytes |
| `crates/cobaltite-runtime/src/moves.rs` | 138, 156, 325, 664, 778, 796 | 138 comp_overflows_by_move parses the external sender; 156 move_to branches to `move_external_float`; 325 unreachable arm after that branch; 664 mixed_equal excludes ExternalFloat (comparison refused at compile); 778 viewed returns true (bytes are characters); 796 display_as returns stored bytes (MFL-036, MFL-051) |
| `crates/cobaltite-runtime/src/screen.rs` | 457 | screen character kinds: ExternalFloat added to the false list so a screen item is never treated as text; screen refused at compile (MFL-053) |
| `crates/cobaltite-runtime/src/sorting.rs` | 80 | SORT key comparison: explicit ExternalFloat arm returns 'not yet' error text; SORT refused at compile 1a (MFL-053) |
| `crates/cobaltite-runtime/src/statements.rs` | 39 | arithmetic store into Floating: explicit ExternalFloat arm returns Fault::ExternalFloat('not yet: arithmetic with an external floating-point item ...'); arithmetic refused at compile (MFL-052) |
| `crates/cobaltite-runtime/src/strings.rs` | 258 | `put_text` (STRING/UNSTRING target) explicit ExternalFloat arm returns the 'not yet ... UNSTRING' fault; refused at compile (MFL-053) |
| `crates/cobaltite-semantics/src/types.rs` | 1122, 1972 | `integer()` 1122 unchanged: plain check keeps `A is floating point, but has to be an integer` for external float in integer contexts (check test in arithmetic_cases.rs); check/lint mapping ExternalFloat -> ItemKind::FloatingPoint kept at 1972 in 1a (PM D5); distinct kind is slice 1b (MFL-055) |

## Rows, tests and guide

- Cases are rows MFL-035 to MFL-055 of [cases/mf-move-floating.tsv](cases/mf-move-floating.tsv),
  and DAT-151, DAT-152, DAT-153 (`design/cases/data-descriptions.tsv`), NUM-096, NUM-097
  (`design/cases/move-arithmetic.tsv`), MFL-022 (`mf-move-floating.tsv`).
- Programs of MFL-035 to MFL-055 go to `apps/cobaltite-cli/tests/floating_moves.txt` (MFL rows) and
  to `data_cases.txt` / `arithmetic_cases.txt` for DAT/NUM; the existing tests
  `apps/cobaltite-cli/tests/arithmetic_cases.rs::floating_moves` (run, compiled, Java),
  `arithmetic_cases.rs::arithmetic_cases` and `data_cases.rs::data_cases` (run, compiled, Java,
  check --for, graph) run them. Compile-time refusals have a program per refusal with `--- told`
  (MFL-040, MFL-041, MFL-050, MFL-052, MFL-053, MFL-055); run-time faults have programs with
  `--- told` and exit status 3 in run/compiled/Java (MFL-042 to MFL-049, MFL-047). Every row's
  program is in the repository and the row names its test (design_cases).
- check/lint/graph rows (MFL-055): `data_cases` checks `check --for` for DAT rows; a check test in
  `arithmetic_cases.rs` (same pattern as `check_tells_what_run_does_hrlhlhpdfa02_hrlhlhpdf40r`)
  asserts plain check stays empty, `--json --for run,compile,java` reports the compile not-yet
  refusals with their words, IBM/GC messages unchanged, and lint/graph unchanged.
- Guide: `docs/using/floating-moves.md` (en, zh, ja) gets a section "External floating-point
  items" with a tested example per refusal class and the JUSTIFIED change: who is affected
  (`JUSTIFIED` on an external float ran before; now refused per HRLHLHPDF40G; remedy: leave it
  out — a JUSTIFIED clause has no effect on an external float, 40G), what the message says, old
  and new behaviour. Tests: `the_guide_on_floating_moves_hrlhlhpdfa02` extended, and one new
  `the_guide_on_external_floating` running the guide programs in run/compiled/Java and checking
  the quoted messages. Compatibility tables `docs/dialects/compatibility/README.md` (en, zh, ja):
  external floating-point row changes from invalid/refused to the supported forms of 1a, with the
  not-yet list and page IDs; `design/cases` rows of DAT-151..153, NUM-096/097, MFL-022 updated;
  stale sentences at `design/move-arithmetic.md` (line 171), `design/mf-move-floating.md` Known limits,
  `design/data-descriptions.md` (lines 625, 632) and `docs/dialects/compatibility/README.md` (line 999, en), `docs/zh/dialects/compatibility/README.md` and `docs/ja/dialects/compatibility/README.md` (line 793) are changed in the same commit.
- Additional causes of the same row (other VALUE forms, 0 by ZERO/SPACES, 4E+38 overflow, 8.7 and COMP-2 1.234 cut/round, 1E-101, tie 125 to a 2-digit picture, a 16-digit external copy of 0.1, each invalid byte kind, each arithmetic statement incl. DIVIDE REMAINDER formats 4-5, each statement of MFL-053, MOVE CORRESPONDING with a text pair, SET OK TO TRUE with numeric VALUE and with text VALUE, SET OK TO FALSE, MOVE SPACES to A, INITIALIZE of a group/table containing A, EXEC SQL with a group host containing A and with non-Oracle/no precompiler (OpenESQL/ODBC, DB2, HiRDB), JSON/XML of a group containing A, intrinsic TRIM/UPPER-CASE/SUM/LENGTH on A, CALL SQLADR with A, BY VALUE/literal) each get a program in a table-driven unit test `arithmetic_cases.rs::external_float_refusals` added in the code commit; the MFL row names that test beside `floating_moves` once it exists. `floating_moves.txt` holds one program per MFL row.
- Look-alikes that run (rounding-down tail below half a unit at the cut digit): MFL-043 pins 1.2341 to `+9.9(3)E+99` giving `+1.234E+00` and 124 to `+9.9E+99` giving `+1.2E+02`, beside 1.234/1200 and the refusals 1.2345/12345/125.
- Forms of this slice answered in rows and in the combinations matrix of the ledger: MOVE CORRESPONDING (group containing A vs group with text field refused not yet by the pair; external↔external pair runs by the rules); SET condition-name TO TRUE/FALSE on an 88 of A (numeric VALUE moves/runs, text VALUE refused with the MOVE message, FALSE not yet, testing the 88 slice 2); MOVE SPACES to A refused not yet; INITIALIZE of a group, table or element containing A refused not yet (guard descends groups/tables before `zero_or_space`); EXEC SQL group/table host containing A refused not yet at the backend-independent `external_float_host` guard per element (Oracle and non-Oracle precompilers alike); JSON/XML of a group including A refused not yet (recursion reaches the ExternalFloat arm).
- Stale sentences to change in the code commit (not kept): `design/move-arithmetic.md` (line 171) ("External floating-point pictures ... are not there yet: programs with them are refused") becomes the slice 1a supported forms with the not-yet list; `design/mf-move-floating.md` Known limits line "External floating-point items and moves to alphanumeric items are not there yet" becomes moves to alphanumeric items not yet and external float per slice 1a; `design/data-descriptions.md` (lines 625, 632) ("Unsettled ... whether an external floating-point item can have a VALUE ... It is refused") becomes 40R later wins: exact text form runs, other forms not yet; `design/data-descriptions.md` (line 632) ("Not yet: UTF-8 items, DYNAMIC LENGTH, ANY LENGTH, external floating-point items, ...") drops external floating-point items with the slice 1a support and limits; `docs/dialects/compatibility/README.md` (line 999) (en) and `docs/zh/dialects/compatibility/README.md` and `docs/ja/dialects/compatibility/README.md` (line 793) ("Not yet: ANY LENGTH, external floating-point items") get the external floating-point rows of 1a with page IDs and the not-yet list, in the same code commit.
- Nothing of slice 1b (INSPECT, SORT/MERGE keys, distinct ItemKind/rule tables) or slice 2
  (arithmetic, comparison, 88 test, SEARCH, ACCEPT, INITIALIZE, JSON/XML, EXEC SQL, STRING/UNSTRING,
  elementary text MOVE) is implemented here; each such use has its compile refusal above.

## Known limits (not yet)

- Zero (positive or negative), a last digit cut or rounded (the tail is half a unit at the cut digit or more), whether the equivalent internal value is
  COMP-1 or COMP-2, exponent outside ±99, overflow/underflow and invalid bytes read are refused
  "not yet" at the point of use; no page found tells them (docs/evidence/README.md#mf-external-floating-point).
- Elementary MOVE between external float and alphanumeric/alphanumeric-edited is refused "not yet"
  both ways (A02 merged column); group moves run bytes.
- VALUE accepts only a text literal of the exact external form; other literal forms wait.
- INSPECT, SORT/MERGE keys and a distinct check/lint ItemKind are slice 1b; arithmetic, comparison,
  88 test, SEARCH, ACCEPT, INITIALIZE, JSON/XML, EXEC SQL, STRING/UNSTRING, screen and report
  items are slice 2.
- IBM and GnuCOBOL programs keep the existing `has the picture` refusal.
