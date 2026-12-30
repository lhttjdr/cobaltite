# How Hitachi COBOL2002 programs execute

## 1. Purpose and limits

`run`, `compile` and `java` execute programs of `HITACHI` and `HITACHI64` by the rules of `crates/cobaltite-rules/rules/HITACHI-run.toml`. Each rule has the value which a page tells and a program has shown. What no page settles, and what a page tells but no value has, is refused by name.

Pages, by their printed numbers:

| Short | Book |
| --- | --- |
| H | COBOL2002 使用の手引 手引編, 3021-3-602-50 |
| X | COBOL2002 言語 拡張仕様編, 3021-3-605-60 |
| S | ISO/IEC FCD 1989:2001 (E). X 455 says that the 標準仕様編 describes the third and the fourth standard, so S is evidence where H and X are silent |

A program that is executed computes with `+`, `-` and `*`, compares, performs, searches, takes strings apart, reads and writes sequential files with records of one length, sorts, and shows texts and edited numbers.

Not executed, each refused by name (section 6): division, `**` and numeric functions; binary items; `DISPLAY` of numbers without the policy; `CALL` and `CANCEL`; `ACCEPT` from the console; `STOP` with a literal; sharing of files; variable, line sequential, relative, indexed and CSV files; lines for a printer; the names of devices; floating point; national items; the options for VOS3. `FUJITSU` has no such file and is refused as a whole.

**Built are lines 1 to 6 of section 8**: the rules and refusals which need no value of `HITACHI-run.toml`. HITACHI and HITACHI64 are still refused as a whole, so the rows of these lines run with the rule file of their test. Lines 7 to 13, which give the values, open files and let the programs run, are not built yet; what sections 3 and 4 say of them is their design, and their rows are `no-test` or `defect`.

The platforms are Linux and Windows on Intel. AIX has another byte order (H 824).

Cases: [cases/hitachi.tsv](cases/hitachi.tsv).

## 2. Parts

One place answers each question, and all three ways and the analyses ask it.

| Question | The place | Who asks |
| --- | --- | --- |
| Value, page and kind of evidence of a rule | `HITACHI-run.toml`; `Run` in `cobaltite-rules/src/run.rs` | all |
| Why a rule has no value, for the message | `NOT_YET` in `run.rs`, new | `Unknown::told` (`cobaltite-ir/src/lower.rs`), for `needs`, `needs_all` and `unknown_rule` |
| Which number is refused by `DISPLAY` | `Lowerer::can_show` (`ir/src/statements.rs`) | `displayed`, `displayed_number`, `shown_literal`, `shown_varying_length`; so run, compiled, Java |
| Whether the bytes of an item are looked at | `ir/src/looked_at.rs`, new | the lowering, once for each program |
| Whether zero keeps a minus sign | `number::zero_keeps_its_sign` (`cobaltite-runtime`), for the running program | run, compiled; Java by `Translator::keeps_sign` |
| Which path a name is | `Mapping::AsWritten`, `files::name_as_written` (`cobaltite-runtime/src/files.rs`) | run, compiled; Java `CobolFile.place()` |
| The status of a short record, a folder; what follows the end of a file | `FileStatuses` in `run.rs` | `FileRules` of the runtime, `connection::done`; Java `CobolFile` |
| Operands of `STRING` and `UNSTRING` | `Types::string_part` (`cobaltite-semantics/src/types.rs`) | run, compiled, Java, check and lint, as it is a finding of the semantics |

## 3. Data: the rule file

Kinds of evidence: `manual` is H or X; `standard` is S; `open` is a value of which no page tells and which no program with a defined result can show; `assumed` is one of which no page tells and which a program can show.

`standard` is a new kind (`Evidence::Standard` in `cobaltite-rules/src/file.rs`): from the standard which the vendor's manual says that the compiler has. It is as `manual` everywhere but in what `cobaltite rules` shows; neither `run` nor `check` names it as uncertain.

### Rules with a value

| Key | Value | Page | Evidence |
| --- | --- | --- | --- |
| `storage.embedded-sign` | `ascii` | 7n for negative digits: SORT manual NTSO0086, NTSO0442; EY430072 | manual |
| `storage.after-variable-table` | `moves` | X 496 | manual |
| `run.division-by-zero` | `error` | H 460 | manual |
| `run.remainder` | `stored-quotient` | X 473, H 86 | manual |
| `run.data-without-value` | `low-values` | H 357, 358: 不定 | assumed |
| `run.separate-signs-without-value` | `as-others` | H 357, 358: 不定 | open |
| `run.max-digits` | `18` | H 86 | manual |
| `run.return-code` | `s9(9)-comp-5` | X 484, H 341 | manual |
| `run.binary` | `bytes` | X 463 | manual |
| `run.comp-5-moves` | `as-others` | X 322: as COMP | manual |
| `run.size-error-decimal`, `-binary`, `-bytes` | `cut` | H 459, 460 | manual |
| `run.not-on-size-error-alone` | `keep` | H 460 | manual |
| `run.independent-segments` | `as-left` | X 565, item 8 | manual |
| `run.invalid-zoned` | `error` | S 484: undefined | standard |
| `run.zoned-moves` | `by-value` | both values do the same with digits | open |
| `run.length-digits` | `as-needed` | only a result above 30 digits could show it | open |
| `run.whole-groups` | `if-changed` | S 317 | standard |
| `run.inspect` | `by-position` | H 94 to 96 | manual |
| `run.search-varying` | `by-one` | S 519 | standard |
| `run.set-condition` | `as-value` | S 528; X 459 | standard |
| `run.performs-left` | `end-when-repeated` | H 110 forbids the program which could tell | open |
| `run.occurs-count` | `in-range` | H 457, EC-BOUND-ODO: not guaranteed outside | manual |
| `run.external-records` | `same-length` | H 71 | manual |
| `run.byte-order` | `little-endian` | H 824 | manual |
| `run.collating-sequence` | `inherited` | S 195 | standard |
| `run.fractional-position` | `not-supported` | S 95; H 457: not guaranteed | standard |
| `run.unstring` | `display-and-functions` | S 551 to 553 | standard |
| `run.numval-comma` | `exchanged` | S 628, 630 | standard |
| `run.string-operands` | `no-parts-of-target`, new | S 542, 551 | standard |
| `run.string-subscripts` | `once` | S 394, 395: the first step of the statement | standard |
| `run.ord-and-char` | `by-sequence` | S 587, 633 | standard |
| `run.initialize-depending` | `as-receiver` | S 464, rule 2; S 317, rule 8 | standard |
| `run.quote` | `apostrophe` | X 463, H 823 | manual |
| `run.integer-dates` | `ansi` | S 610 | standard |
| `run.screens` | `not-supported` | H 248: AIX only | manual |
| `run.sign-of-zero`, new | `kept-by-move` | H 837, 838 | manual |
| `run.configuration` | `none` | no such file in H, chapter 35 | open |
| `run.files.missing-for-update` | `error` | H 125 | manual |
| `run.files.too-large-length` | `error` | H 1084 | manual |
| `run.files.external-after-cancel` | `open` | S 434 | standard |
| `run.files.declaratives-after-close` | `no` | S 558, rule 6: files open in the mode or being opened in it | standard |
| `run.files.first-declarative` | `innermost` | S 557, rule 4 | standard |
| `run.files.same-area` | `storage` | S 234, rule 1 | standard |
| `run.files.variable-contents` | `not-used`, new | H 124, 129 | manual |
| `run.files.assigned-name` | `item-or-name` | H 126, 128 | manual |
| `run.files.rest-of-area` | `undefined` | S 504, rule 13 | standard |
| `run.files.record-contains` | `by-records-exact`, new | X 495, rule 5 | manual |
| `run.files.status` | `hitachi`, new | H 131, 132, 183, 1082 to 1084 | manual |
| `run.sort.missing-files` | `error` | H 247 | manual |
| `run.sort.records` | `as-released` | S 533 | standard |
| `run.sort.file-status` | `set` | H 247 | manual |
| `run.sort.return-after-end` | `error` | H 460 | manual |
| `run.sort.tables` | `by-sequence` | S 533, rule 5 (b) | standard |

`run.communication` stays as it is. The binary size errors and `binary` are read only by a user's rule file which gives the order of `COMP` (section 5).

A program compiled with `-MinusZero` has +0 in each case (H 838): its user gives `run.sign-of-zero = "dropped"` in a rule file, and nothing is asked then.

No case can show these values yet, as what reads them is refused: `division-by-zero`, `remainder`, `numval-comma` and `integer-dates` (HIT-003, 004, 008), `comp-5-moves`, `byte-order` and the binary size errors (HIT-013), `files.too-large-length` (HIT-116, 117). A test of the rule file holds them with their pages. `configuration`, `length-digits` and `zoned-moves` make no difference in a program with a defined result. Each other value has its row.

Pages of S for `integer-dates`: the function gives the days since 31 December 1600, so 1 January 1601 is day 1.

### Rules without a value, and what the message adds

`NOT_YET: &[(&str, &str, &str)]` stands beside `POINTS` in `run.rs`: scope, key, reason. `needs`, `needs_all` and `unknown_rule` add ` (<reason>)` behind their text where the key has an entry for the scope of the program, before what a point adds. No other scope has an entry, so no message of another dialect changes. For `HI`:

| Key | Reason, word for word |
| --- | --- |
| `run.arithmetic` | `3021-3-602-50, pp. 87 to 89, tells the digits of intermediate results, which are not done yet: only +, - and * with at most 30 digits are` |
| `run.binary-byte-order` | `on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte first, 3021-3-602-50, p. 824, which is not done yet; for a program compiled with -BigEndian,Bin give run.binary-byte-order = "big-endian" in a rule file` |
| `run.comp-5` | `COMP-5 has the form of COMP, 3021-3-605-60, p. 322, which is not done yet` |
| `run.abbreviated-not` | `whether NOT belongs to >=, <= and <> is not settled: it does not by ISO/IEC FCD 1989:2001, p. 139; it does for >= and <= by 3021-3-605-60, pp. 455, 456 and 564 (item 4), and for <> no page of Hitachi tells it; write the subject and the operator again` |
| `run.program-names`, `run.finding-programs`, `run.by-value` | `calls of Hitachi programs are not done yet` |
| `run.accept` | `3021-3-602-50, pp. 219 and 220, which is not done yet` |
| `run.floating-point` | `3021-3-605-60, chapter 6, which is not done yet` |
| `run.recursion` | `3021-3-602-50, p. 364, which is not done yet` |
| `run.stop-with-text` | `3021-3-602-50, p. 225: the message KCCC2003R-I and the literal go to the standard error output, and the run waits for an input, which is not done yet; write DISPLAY, or STOP RUN` |
| `run.pointers`, `run.objects`, `run.debug-item`, `run.debug-subjects`, `run.sort.sort-return`, `run.reports` | `not done yet` |
| `run.files.external-names`, `run.external-record-names` | `whether small letters count in the outside name is not looked up yet` |
| `run.files.line-sequential` | `text files, 3021-3-602-50, pp. 145 and 146, which are not done yet` |
| `run.files.length-of-record` | `the records of this file have different lengths: such a file has a header of 128 bytes, and 4 bytes with the length before each record, 3021-3-602-50, p. 204, and no page tells where the values stand in the header, nor whether the length counts its own 4 bytes; describe records of one length` |
| `run.files.write-without-advancing`, `run.files.lines-of-page` | `lines for a printer end with X'0D', 3021-3-602-50, p. 137, which is not done yet; without ADVANCING, POSITIONING, LINAGE and REPORT the records are written one after another` |

All other keys without a value, and why none of them passes in silence:

| Key | Why |
| --- | --- |
| `run.display-numbers` | the point `URR070` |
| `run.size-error-binary`, `run.size-error-bytes` | have a value (`cut`) in the table above |
| `run.moved-floats`, `run.display-comp-5` | their items are refused before, by `floating-point` and `comp-5` |
| `run.numval-f-sign` | the dialect has no `NUMVAL-F`: refused by `intrinsics.rs` |
| `run.json-and-xml`, `run.json-all-suppressed` | the dialect has no such statements; asked by `needs` all the same |
| `run.on-exception-after-display` | asked by `needs`; it matters only inside a `CALL`, which is refused |
| `run.environment` | never asked, as the value used, `none`, refuses each name of a device for it |
| `run.dbcs-environment` | asked when a class library is used, which `run.objects` refuses |
| `run.files.into-with-varying` | only for records of different lengths, which are refused before |
| `run.files.advancing-names` | asked by `needs`, and the statement is refused for its lines too |
| `run.files.longer-in-indd-outdd` | only for directives of Micro Focus |

`exact_without_rule` and `raw` (`operands.rs`) say `it raises to a power, of which 18 digits are guaranteed` only where the scope has a point for `run.arithmetic` (RM/COBOL). Elsewhere they say `it raises to a power`. `DIVIDE` with `REMAINDER`, whose quotient is not shaped as an expression, goes through `unknown_rule` with `it divides, and the decimals of a quotient are not known`.

### Keys which change for all dialects

| Key | Change | Other dialects |
| --- | --- | --- |
| `run.binary-byte-order` | New, `has_big_endian_binaries: bool`, one value `"big-endian"` | IBM, MF, RM and GC get it in their `-run` files; ISO1985 and the GC layers have it from GC. Nothing changes, as `Repr::Binary` and `WholeBinary` are big-endian already |
| `run.sign-of-zero` | New, enum `SignOfZero`: `"dropped"`, `"kept"`, `"kept-by-move"` | MF `kept` (HRLHLHDPF60RS005); IBM, RM, GC `dropped`, what they do today. In a run with programs of two dialects the rule is that of the program with the statement, no longer that of the first program: one of Micro Focus that an IBM program calls keeps the sign, and the IBM program drops it again when the other has come back. The guide tells it (`docs/using/other-results.md`, three languages). A program of Micro Focus which IBM calls also stops at `UAR022`, as when it runs alone (HIT-184). A program of Micro Focus cannot call one of another dialect (`system_area` in `calls.rs`), and `compile` refuses programs with different rules for `CALL`. GnuCOBOL keeps the sign of a zoned item in a `MOVE` by `run.zoned-moves = "by-characters"`, which is asked first and stays so |
| `run.abbreviated-not`, `run.files.write-without-advancing`, `run.files.lines-of-page` | Enter `SELDOM_NEEDED` with `false` | All have a value: nothing changes |
| `run.stop-with-text` | New, `shows_stop_text: bool`, one value `"shown"`: the literal on the standard output, and the run goes on. Asked by `needs` in the branch for a literal at `statements.rs:672` | IBM, MF, RM and GC get it: nothing changes |
| `run.binary-byte-order`, `run.stop-with-text` | In `SELDOM_NEEDED` with `true` | Where one is not known, only what needs it is refused |
| `run.sign-of-zero` | Not in `SELDOM_NEEDED`: any number can come to it, also from a record or a group | Where it is not known, every program is refused with the name of the key |
| the three keys, where no file says anything of them: a user's file which extends no other, or `common` or FUJITSU, which have none | `Rules::without_words`: `"big-endian"`, `"shown"`, and `"kept"` with `environment = "micro-focus"`, otherwise `"dropped"` | Such a file does what it did without the keys. Not with the scope `HI`, whose manual tells something else for each, and not for a key which the file calls `"unknown"` |
| `run.files.length-of-record` | Leaves `FILE_RULES`, and is asked with `needs` in `describe_file`, where `record_header` is read | RM/COBOL lacks four rules for files instead of five, so its message for a file is shorter by one name |
| `run.string-operands`, `run.files.variable-contents`, `run.files.record-contains`, `run.files.status` | One more value each | None has it |

The evidence line of `run.binary-byte-order` is `manual` for IBM (Language Reference 6.4, USAGE, BINARY), Micro Focus (HRLHLHCLANU943: COMP-X is stored as BINARY, the high-order bytes at the lowest addresses) and RM/COBOL (Language Reference Manual, second edition, p. 144), and `measured` for GC. `stop-with-text` is `measured` for GC and has none for the others. `sign-of-zero = "dropped"` has none for IBM and RM. For GC it is `open` and not `measured`: cobc 3.2 keeps the minus sign wherever digits in front are cut and the others are zero, by `MOVE`, `COMPUTE` and `SUBTRACT`, and drops it where only decimals are cut (measured with `-std=default`, `ibm` and `mf`), and no value has that.

A new key also enters the list of `src/options/dump.rs`, and [semantic-rules.md](../docs/execution/semantic-rules.md) in three languages. It does not enter `RUN_RULES` of `src/probe.rs`: that is the list of the rules which a program of the probe finds, and none asks for these. The file which `probe` makes names them under "Not measured", as each rule without a program.

## 4. Steps

### 4.1 Before anything runs

1. `Run::for_programs` finds the keys without a value. All of them are in `SELDOM_NEEDED` or `POINTS`, so the program is not refused as a whole.
2. The semantics tells its findings: `STRING ... INTO` a part of an item stops here.
3. The lowering asks for each rule where the program depends on it (section 6). A key that has no value is never read without that question.
4. After all programs are lowered, `looked_at` marks stores and finds the items whose form no page tells (4.4).
5. Any error of 2 to 4 ends the command. Nothing was displayed, opened or written.

### 4.2 Binary items

`Lowerer::kind` asks `needs("run.binary-byte-order")` for `Usage::Binary`, also with a given number of bytes (`given_bytes`), and for the usages without a picture (`as_native`: `BINARY-CHAR`, `-SHORT`, `-LONG`, `-DOUBLE`). `COMP-5` and `COMP-X` are asked by `run.comp-5` as today. `prototypes.rs:295` asks the same.

An item which the program describes and never uses, without a `VALUE`, is no reason to stop: its bytes are as those of its group. This is so for RM/COBOL and `COMP-5` too.

What the run makes itself is not asked: subscripts, counters, `RETURN-CODE` and index-names have no description of the program. `RETURN-CODE` can be in no group and has no reference modification, so its bytes are not seen. An item of `USAGE INDEX` can be in a group: 4.4.

### 4.3 Zero with a sign

A negative number whose digits are cut to zero keeps its minus sign in a signed item of USAGE DISPLAY or COMP-3 (H 837). As a number it is zero: in arithmetic, comparison, sign condition and editing (H 837; S 330 and 331, tables 9 and 10: "positive or zero").

| Statement | HITACHI |
| --- | --- |
| `MOVE`, and what moves as it does: `INITIALIZE`, `READ INTO`, `WRITE FROM`, `RELEASE FROM`, `RETURN INTO`, a function | the sign is kept (H 838, example 2) |
| `MOVE` of such a zero to a signed item | the sign goes with it (S 484, rule 1) |
| `MOVE` to an item without a sign, an elementary alphanumeric one or an edited one | no sign |
| `MOVE` to a group | the bytes go as they are, the sign in them |
| `COMPUTE`, `ADD`, `SUBTRACT`, `MULTIPLY`, the step of `PERFORM VARYING`; with `ROUNDED` too | the page says that the result is "not always" -0 (H 838, example 1, note): the point `URR071` |

Runtime:

- `running.rs` gets `set_signs_of_zero(Vec<SignOfZero>)`, one for each program of the run, as `set_commas` has it; `interp/src/lib.rs` and `native/src/lib.rs` set it where they set the commas. `zero_keeps_its_sign()` is true for the running program if its value is not `Dropped`. The other rules of `set_micro_focus_numbers` stay with that flag.
- `negative_zero_edited` asks `UAR022` only for `Kept`. For `KeptByMove` it gives `Ok` without a word, and `edit.rs` (`put`, `edit_number`, `number_by_symbols`) and `moves.rs` take the zero as not negative (`zero_is_edited_with_sign`).
- `Unchecked` gets the bit `SIGN_OF_ZERO` (2048). `statements::check_sign_of_zero` stands behind `check_result` in `put_result` and in the interpreter: if the bit is set, the kind `has_sign_of_zero`, the number is below zero and what would be stored is zero, `running::decide("URR071")` is asked; not for a number which `ON SIZE ERROR` leaves out. Refused: `Fault::SignOfZero`, nothing is stored. Accepted: noted once, the sign is kept.
- The bit belongs to one receiver, not to the statement: `Store` gets `asks_sign_of_zero: bool`, and `Store::unchecked(of: Unchecked)` adds the bit. The interpreter, the emission of `cbl_store` and Java ask that function.
- With `ON SIZE ERROR` a number which is too large is not stored, so the question does not arise; one whose decimals are cut is stored, and it does.

Compiled: `inline.rs:506` takes `keeps_sign` from the rule instead of `Surroundings::MicroFocus`. A statement with a store that has the bit is not put into the code, but calls the runtime.

Java: `keeps_sign` (`numbers.rs`) and `find_filled` (`filled.rs`) ask the rule; `texts.rs` asks `Surroundings::MicroFocus` for the digits of characters alone. `texts.rs` puts `movedToEdited` only for `Kept`; for `KeptByMove` it puts `computed`, which takes the sign away. A store with the bit is wrapped: `Cobol.signOfZero(<value>, <decision>)`, which throws the text of the refusal for a `Cobol.NegativeZero`, or notes the point and gives it on. The decision is taken by the translator, as `decided_point` does. Whether the running program keeps the sign stands in `Cobol.zeroKeepsSign`: `microFocusNumbers` and, for another dialect, `keepsSignOfZero` at the start of the program set it, and where programs of a run differ each sets it for itself and gives it back (`pointsOfNumbers`).

### 4.4 Whether bytes are looked at

`looked_at::Looks::of(&Program)` and its `is_looked_at(&Place) -> bool` tell whether the bytes of an item can be seen by anything but its number. It is one pass over the operations, ends and conditions of the program, as what another program can see is always taken for looked at, and follows no value into another item. It rests on the list of [checks-of-operations.md](checks-of-operations.md); The walk in `checks.rs` tells for each place whether only the number in it is read (`Places`, `Use`).

An item is looked at if one of these holds. Its range is that of the whole item, all occurrences of a table.

1. It is in a record of the `FILE SECTION`, in the `LINKAGE SECTION`, `EXTERNAL` or `GLOBAL`.
2. A place under another name that overlaps the range, or a part of the item, is used other than as a receiver. Another name is a group around it, a `REDEFINES` or a `RENAMES`; a part is a reference modification.
3. The item itself is used other than

   - in arithmetic, or as a subscript or a number of times;
   - in a comparison with a number, a sign condition or the condition `NUMERIC`;
   - as the sender of a `MOVE` to an item which has no such sign: one without a sign, a binary one as `RETURN-CODE`, an edited one, or an elementary alphanumeric one (S 484);
   - as a receiver.

So a `MOVE` of the item to a group is a look, as it copies the bytes; a `MOVE` to another signed item is one, as the sign goes with it; `STRING`, `INSPECT`, `DISPLAY`, a comparison with characters and an argument of `CALL` are looks. With `SIGN LEADING` and `SIGN SEPARATE` it is the same: the sign stands in the first byte, or in a byte of its own.

Used for two things:

- **`asks_sign_of_zero`**: true where a `Store` of 4.3, last row, is built for an item that can have such a sign, and taken back by `looked_at::settle`, once the program is lowered, where the item is not looked at. These are the stores of the arithmetic statements and of the step of `PERFORM VARYING`; its `FROM`, `SET` and what the lowering assigns by itself do not ask. A `MOVE` of a function keeps the sign, and a division is refused. Where the store does not ask, every reading of H 838 gives the same result, and the program runs without a word.
- **`USAGE INDEX`, `BINARY-LONG`, `-SHORT`, `-DOUBLE` and the like**: H 824 names only `BINARY`, `COMP` and `COMP-4`, with `-BigEndian,Bin` and without, so an item of these usages whose bytes are looked at is refused at its description, whatever the rule file gives: `not supported: <name> has USAGE <usage>, and the program looks at its bytes, whose form no page tells (3021-3-602-50, p. 824, names only BINARY, COMP and COMP-4)`. As a number it is the same in each order, and runs. Only for the scope `HI` (`Unknown::tells_no_native_form`). A `MOVE` of a group with such an item to another group is a look too, so a program that only saves and restores it is refused, though its result is the same by every reading (section 7).

What a receiver makes of the sign is told by one function for every kind, `Kind::zero_sign` (`cobaltite-runtime`): `Stored` in a number of USAGE DISPLAY, COMP-3 and the like with a sign, `Shown` in a numeric-edited or national-edited item with one, `None` in all others: without a sign, binary, floating point, characters. So a `MOVE` of a number is a look only where sender and receiver are both `Stored`: of any other sender the receiver gets the number, and any other receiver has no such sign to take. A group gets the sender as characters, which is a look. An item which has such a zero is asked in `Number::is_negative_zero`, for a `MOVE` to a number with a sign, for one to a `Shown` item (UAR022) and for `DISPLAY`.

### 4.5 DISPLAY of numbers

No page tells what `DISPLAY` shows of a number: S 442 leaves the conversion to the implementor, X 107 and H 674 show a sign before unsigned items too. So it is the point `URR070` in `POINTS`, `("HI", "run.display-numbers", "URR070")`.

`can_show` lets an unsigned item of USAGE DISPLAY through where the rule is not known, for RM/COBOL. That exemption holds only where the key has no point: `self.unknown.refused` has no entry for it. The same question is asked:

| Operand | At the default | With `unguaranteed` |
| --- | --- | --- |
| Item, also in a table or qualified; `RETURN-CODE` | refused | value `sign-in-front`: digits, a sign in front if the item has one, behind for `TRAILING SEPARATE` |
| Function which gives a number, `MAX` of numbers | refused, in `displayed_number`, before the text "for IBM and Micro Focus" | refused by `run.arithmetic` |
| `FUNCTION LENGTH`, `LENGTH OF` | refused, in `shown_literal` and `shown_varying_length` | the digits needed |
| Numeric literal, unsigned integer | refused, in `shown_literal` | as it is written |
| Numeric literal with a sign or decimals | refused: `not supported: DISPLAY of a numeric literal with a sign or decimals, as no page tells what is shown: write it in quotation marks` | the same |
| Edited item, group, text, a function of characters | runs | runs |

It is the same `UPON` any device, and for an item inside a group named by itself. `DISPLAY` of the group shows its bytes. `STOP` with an item is refused as today. `DISPLAY` of a zero with a sign shows the sign with `unguaranteed`: H 837 says only that the result can differ.

### 4.6 NOT before `>=`, `<=` and `<>`

`A NOT >= C` and `NOT A >= C OR D` are the same by both readings. They differ only where a later operand takes over the operator, or a parenthesis follows it. In `Reader::simple` (`conditions.rs:1102`), with `negated && !o.is_simple` and no value for the rule:

- a parenthesis follows: `unknown_rule` at the operator;
- else `Reader::unsettled_not` is set. It is cleared where a subject or an operator is read. `object`, for an object with neither (`!stated`), gives `unknown_rule` at that object.

The words behind the key: `NOT before >= or <= counts for an operand which leaves the operator out`; for `<>` and `UNEQUAL TO`: `NOT before <> or UNEQUAL TO counts for an operand which leaves the operator out`. The list of operators at 3021-3-605-60, p. 455, does not have `<>`. All conditions go through `Reader`: `IF`, `PERFORM UNTIL`, `SEARCH WHEN`, `EVALUATE`.

### 4.7 STRING and UNSTRING

`StringOperands::NoPartsOfTarget`: as `NoParts`, but `string_part` returns without a finding for what `UNSTRING` takes apart. The arrays of pages get a fifth entry:

| Finding | Page |
| --- | --- |
| Target of `STRING` | `ISO/IEC FCD 1989:2001, p. 542, syntax rule 3` |
| `POINTER` of `STRING` | `ISO/IEC FCD 1989:2001, p. 542, syntax rule 5` |
| `POINTER` of `UNSTRING`, `DELIMITER IN` and `COUNT IN` without `DELIMITED BY` | `ISO/IEC FCD 1989:2001, p. 551` |
| `REVERSE`, `UPPER-CASE`, `LOWER-CASE` of a number | `ISO/IEC FCD 1989:2001, pp. 641, 654, 619` |
| `TRIM` | empty, as for the standard: no finding |

`check` and `lint` tell the same finding in the same words.

### 4.8 An item without a VALUE

It has X'00' in each byte, also FILLER, `SIGN SEPARATE` and what a group leaves without one; the note of `run.rules.assumed` names `run.data-without-value` once for each command, before the output. An item of characters shows and compares these bytes. An item that is read as a number stops the run, as X'00' is no digit; its text gets, for bytes that are all X'00' and where that rule is `assumed`: ` (X'00' is what an item without a VALUE has here: 3021-3-602-50, p. 358, does not tell its content)`. The runtime knows it by `Program::first_value_untold`, given beside the signs of zero; Java by a constant of the class.

### 4.9 Names of files

`VariableContents::NotUsed` gives `Mapping::AsWritten`: the value of the literal or the item is the path.

1. `files::name_as_written(&[u8])` cuts at the first space or X'00'. It takes the place of `trimmed_name` for this mapping: `interp/src/files.rs:238, 298`, `native/src/lib.rs:1903` and its caller, and in Java where `CobolFile` takes `assigned` (304, 364, 7421).
2. An empty name stops at `OPEN`: `not supported: opening <F>, as its name is empty: it ends at the first space or X'00' (3021-3-602-50, p. 124)`. That is so for a name that begins with a space, not only for one of spaces, so `without_name` has these words for `has_hitachi_statuses` and for `Mapping::AsWritten`.
3. `stdin`, `stdout` and `stderr`, in small letters and as the whole name, are refused at `OPEN`: `not supported: the file <name> is assigned to <word>, which is a standard file of the process (3021-3-602-50, p. 125) and not done yet`. `STDOUT` is a file.
4. The description of the input is asked with the cut name, then the path is taken. No environment variable is read.
5. Messages show the cut name.

In Java the cut is at the one place where a name enters `CobolFile`: a method `asWritten()` of the chain that makes the file sets the rule and cuts `assigned`, which the constructor has from a literal; `named` cuts the name of an item, and `fail` that of `nameNow`. `isNameless`, which `open` asks before it touches anything, then finds the empty name of a literal too, and has the words of step 2 for this rule. Without that a literal of a space makes a file of that name, as it does in Java for the other dialects, which this work leaves as they are.

`assigned_name` (`ir/src/files.rs`), for this value and a word that is no item, of a file which is not for `SORT`: `not supported: the file <F> is assigned to the device <WORD>, whose path is in the environment variable CBL_<WORD> (3021-3-602-50, p. 126), which is not done yet: write the path as a literal, or move it to a data item and assign the file to that`. In the variable a hyphen is written `_`. For a file with an `SD` the word is taken as it is, as `SORT` opens no file of that name.

The same name goes through `SORT` with `USING` and `GIVING`, as `located` is the one place.

### 4.10 Which files are refused

In `describe_file`, in this order, before the program runs:

1. `needs_all(FILE_RULES)`: until `files.status` has its value, each file.
2. With `FileStatuses::Hitachi`, `ORGANIZATION RELATIVE` or `INDEXED`: `not supported: the file <F> is <organization>, and only sequential files of Hitachi COBOL2002 are done yet (3021-3-602-50, pp. 1082 to 1084)`.
3. `LINE SEQUENTIAL`: `run.files.line-sequential`.
4. `RecordLengths::ByRecordsExact`: `RECORD CONTAINS n` with n greater than the longest record: `the file <F> has RECORD CONTAINS <n>, but its records have <m> bytes, and no page tells what the other bytes hold (3021-3-605-60, p. 495): write RECORD CONTAINS <m>, or leave the clause out`. Otherwise as `ByRecords`. `RECORDING MODE U` and `S` count as `V` (X 495, rules 3 and 4).
5. Records of different lengths, by the descriptions, `RECORD VARYING`, `OCCURS DEPENDING ON` or `RECORDING MODE V`, `U`, `S`: `run.files.length-of-record`.
6. `LINAGE`, and in `write` `ADVANCING` or `POSITIONING`: `needs_all` of the two rules for lines, at the clause or statement. `REPORT` is refused by `run.reports` as today.

`OPEN`, `READ` and `CLOSE` of a file that a `WRITE` of the same program gives `ADVANCING` need no question of their own: the `WRITE` has stopped the program.

### 4.11 Statuses

`run.files.status` becomes an enum: `FileStatuses { Ibm, GnuCobol, Hitachi }`. `RunRules::has_gnucobol_statuses()` replaces the field of that name at its readers. `FileRules` keeps its `bool` and gets `has_hitachi_statuses`.

| Event | Status | Page | Place |
| --- | --- | --- | --- |
| Last record shorter than the record | 30 | H 183 | `files.rs:1521`; `CobolFile.java:6616` |
| Each further statement for the file after a 30: `READ`, `REWRITE`, `CLOSE`, `OPEN` | none is told: the run stops by name | S 153, item 5: the error "remains in effect for all subsequent input-output operations"; S 155 and H 1084 have 46 for a `READ` | `Open::has_permanent_error`, new; Java the same |
| A folder, in each mode | 90 | H 1084 | `FileRules::is_folder`; `CobolFile.java:3126` |
| `OPEN` of a file which is not there, `INPUT`, `I-O`, `EXTEND` | 35, also if its folder is not there | H 125 | unchanged |
| `OPEN` which would make a file in a folder that is not there | none is told: nothing is made and the run stops by name | H 125; 30 of H 1083 and 90 of H 1085, item 6 (a wrong name), both fit | `FileRules::not_opened` |
| No room at `WRITE` | 34 | H 1083 | unchanged |
| No room at `CLOSE`, for what was in the buffer | 90 | H 1085, item 5 | `SequentialFile::close`, `FileRules::status`; Java `close` |
| `READ` at the end | 10, then 46 | H 1082, 1084 | unchanged |
| 05, 38, 41, 42, 43, 44, 47, 48, 49 | as today | H 1082 to 1084 | unchanged |

The two stops are pseudo-statuses beside `NO_NAME` in `files.rs`, which `not_known` turns into words, so `connection::done` ends the run in both `run` and compiled programs, with `FILE STATUS` or without:

- `!E`: `not supported: <what> <F>, as a READ gave the status 30 before, and no page tells the status of a further statement for the file (3021-3-602-50, p. 183; ISO/IEC FCD 1989:2001, p. 153, item 5); STOP RUN closes the file`
- `!D`: `not supported: opening <F>, as its folder is not there: the file is not made (3021-3-602-50, p. 125), and no page tells the status`

The files left open at `STOP RUN` are closed without a status, so a program that ends after a 30 ends well.

Status 90 is two characters: it is none of the extended statuses of Micro Focus, so `status_text` shows `90`.

After a `READ` that fails or comes to the end the record area is undefined (S 504, rule 15). For Micro Focus such a program goes on with the area as it was and gets a warning, by a registered point; Hitachi gets the same with that point. Until then the area has the last record and nothing is told: the use of the area is found in each kind of statement and not at one place. The guide tells it as a limit, and HIT-170 has it as a defect. No other case reads the area.

Sharing of files (H 190 to 195) is not done:

- `LOCK MODE` is not read by the grammar of this dialect: the source is refused as not understood.
- `OPEN ... WITH LOCK`: `not supported: OPEN with LOCK, as the sharing of files (3021-3-602-50, pp. 190 to 195) is not done yet`, in `open` of `ir/src/files.rs`, for `FileStatuses::Hitachi`.
- Two files of the run that are open on one path, unless both are `INPUT`: H 193 has the file for one alone, and H 1085 the status 93 for another run unit. The second `OPEN` stops: `not supported: opening <F> (<path>), which the run has open already: files are not shared yet (3021-3-602-50, pp. 190 to 195)`. `SequentialFile` keeps the real path and the mode of what is open in the process, for `has_hitachi_statuses` alone, from `OPEN` to `CLOSE`; Java has them in `OPEN`, `openedAt` and `openedAs`. The refusal comes before the file is opened, so `OUTPUT` empties nothing.
- A file that another run has open is opened without the status 93. The guide tells it as a limit.

### 4.12 Going on at the end of the file

`READ` at the end without `AT END`, without a `USE` procedure and without `FILE STATUS` goes on with the next statement (H 131 table 6-2 and note 3; H 132; H 458, EC-I-O-AT-END). `NOT AT END` is skipped, `INTO` moves nothing. The next `READ` has 46, which is a logic error: without `FILE STATUS` it ends the run (H 458).

- Run: `Machine::done` (`interp/src/files.rs`), the condition of `stops`. Compiled: `done` in `native/src/lib.rs`. Both ask `connection::goes_on(status, rules)`, new: `has_hitachi_statuses` and the status begins with 1.
- Java, two places. `CobolFile.done` asks the same where it asks `hasStatus`. The generator (`java/src/files.rs:968`) writes the `READ` without a test for `!handled && !looks`: with this rule and `Reading::Next` or `Previous` that branch is not taken, and the general one is, with `read()`.
- A `USE` procedure, if there is one, is performed as today, and then the next statement follows (H 131, note 2).

`RETURN` always has `AT END`.

### 4.13 SORT and MERGE

A file of `USING` or `GIVING` that fails, without `FILE STATUS` and `USE`, ends the run (H 247). With `FILE STATUS` H 131 and 247 go on with the next statement, which is not done: `sorting::failed_text` gets, for `has_hitachi_statuses`: `not supported: <what> <F> for SORT failed with the status <status>, after which a program with FILE STATUS goes on (3021-3-602-50, pp. 131 and 247), which is not done yet`. Java: `checkForSort`. With `USE` the refusal there is stays. The files of `GIVING` that were not written yet are not touched.

## 5. Decisions

- **The standard is evidence of its own kind.** The part of the manual with the standard language is sold on CD-ROM only. X 455 names the standards, so their text counts, but it is not called the manual.
- **Division is refused, not approximated.** No value of `run.arithmetic` cuts a quotient at the digits of H 87. A division by a literal can be written as a product: `A * 0.01` for `A / 100`.
- **`COMP` by a key of its own.** H 824 gives the order of `COMP` and an option which changes it, so `run.byte-order`, which is that of `COMP-5`, cannot tell it. A user who compiles with `-BigEndian,Bin` gives the key and runs `COMP`; Java still refuses it by `run.binary`.
- **The sign of a zero is a rule, not a trait of Micro Focus.** H 838 settles `MOVE` and leaves arithmetic open.
- **A refusal asks for what is certain.** Arithmetic stops only when a negative result becomes zero in an item whose bytes the program looks at. `NOT >=` stops only where the readings differ.
- **Where two pages fit two statuses, the run stops.** After a 30, and for a folder that is not there, a program with `FILE STATUS` would branch by a number of ours.
- **`looked_at` follows no value.** A list of what is no look, asked once for each item, cannot miss a way out; following each `MOVE` could, as one to a group showed.
- **Ruled out**: an environment variable `DD_<name>` for a literal, which H 124 does not have; a warning in place of the refusal for variable records, as their header is unknown and other programs read the file.

## 6. Refusals

| What | Place | Words | Remedy |
| --- | --- | --- | --- |
| `/`, `DIVIDE`, `**`, more than 30 digits, numeric functions | `shaped_for`, `raw`, `statements.rs:2171` | `run.arithmetic` and its reason | a product with a decimal literal |
| Binary items that are used | `Lowerer::kind` | `run.binary-byte-order`, `run.comp-5` | USAGE DISPLAY or COMP-3; the key, for `-BigEndian,Bin` |
| `DISPLAY` of a number | `can_show` and the places of 4.5 | `URR070` | the point at `unguaranteed`; an edited item |
| A negative result that becomes zero | `check_sign_of_zero`, while the program runs | `URR071` | the point at `unguaranteed`; `sign-of-zero = "dropped"`, for `-MinusZero` |
| `NOT >=`, `NOT <=` and `NOT <>` taken over | `conditions.rs` | 4.6 | subject and operator written again |
| Item of USAGE INDEX, BINARY-LONG and the like looked at | `looked_at` | 4.4 | its number moved to USAGE DISPLAY |
| Part as the target of `STRING` | semantics | 4.7 | an item for the part, with `REDEFINES` |
| `CALL`, `CANCEL`, contained programs | `calls.rs`, `lower.rs:950` | `run.program-names`, `run.finding-programs` | |
| `ACCEPT` from the console, floating point, `RECURSIVE` | where they are asked today | their reason | |
| `STOP` with a literal | `statements.rs:672` | `run.stop-with-text` | `DISPLAY` |
| Files | 4.9, 4.10, 4.11 | there | there |
| `SORT` whose file fails, with `FILE STATUS` | 4.13, while the program runs | there | without `FILE STATUS` the run ends with the status |

The two points, in `unspecified/run.toml`:

| Code | Name | `values`, `unguaranteed` | `what` |
| --- | --- | --- | --- |
| `URR070` | `unspecified.run.display-numbers-hi` | `sign-in-front`, `readable`, `digits-and-sign`, `as-stored`; `sign-in-front`, "as LEADING SEPARATE, X 541, and unsigned digits alone" | what `DISPLAY` shows of a number, for Hitachi COBOL2002, also of an unsigned one and of zero with a minus sign; an item with SIGN TRAILING SEPARATE shows its sign behind |
| `URR071` | `unspecified.run.sign-of-zero-hi` | `kept`, `dropped`; `kept`, "H 838, example 1, gives -0" | whether an arithmetic statement whose negative result is cut to zero leaves the minus sign |

Both have `class = "unknown"`, `scope = "HI"`, and `searched` with the pages above and the record in `docs/evidence/README.md`. `measured` refuses, as no source is allowed.

## 7. Known limits

- A `RECORD CONTAINS 5 TO 8` over records of 5 bytes makes a fixed file by X 495, and is refused: no page tells the length of its records.
- The record area after a `READ` at the end or with an error is undefined, and a program that uses it gets the last record without a word (4.11).
- A file that another run has open is not refused with the status 93.
- A group with an item of `USAGE INDEX`, `BINARY-LONG` or the like cannot be moved, compared or shown.
- `INITIALIZE` of a group in which something stands behind a table with `OCCURS DEPENDING ON` is refused, as for IBM.
- `CBLD_<file>` with `SAMENDIO` or `SAMAADV` (H 183, 199) is not read, so a run with it behaves as without.
- The rules of `run.external-records`, `run.collating-sequence` for a contained program and `run.files.external-after-cancel` need `CALL`. So does that of `run.files.first-declarative`. Their cases run with a rule file which gives `program-names` and `finding-programs` too. From the line that ships the other values on it has nothing else: line 7 of section 8 for HIT-077 and 091, line 13 for HIT-165 and 166.
- In Java an item behind a table with `OCCURS DEPENDING ON` is refused, as for IBM.
- `check`, `lint` and the graph read no rule for executing but those below, so they tell none of these refusals. `check` and `lint` tell the operands of `STRING` and `UNSTRING`. The graph follows `QUOTE` as an apostrophe in the names a program builds, and no longer keeps the old value of a receiver after a division, as a division by zero ends the program (`may_keep_target`).

- Java refuses `DISPLAY` of an item with a sign where `URR070` is accepted, as it has no `sign-in-front` yet (HIT-057, 181), and the characters of a number by reference modification (HIT-174).
- For GnuCOBOL Java drops the sign of a zero in a `MOVE` between items of `USAGE DISPLAY`, where `run` and compiled programs keep it (HIT-176), and all three drop it where cobc 3.2 keeps it (HIT-177).
- For Micro Focus Java loses the minus sign of a zero which an item has from the `VALUE` of its group, so it shows `    0` where `run` and compiled programs stop at `UAR022` (HIT-199 to 202): [the field has no sign](shared-storage.md#java-which-numbers-need-the-bytes-of-their-value).

## 8. Order of building

Each line is one commit with its rows, tests and docs. Lines 1 to 6 are built. Line 8 comes before line 7: every program needs a value of `files.variable-contents`, and line 8 makes the one of Hitachi, `not-used`. HITACHI is refused as a whole until line 7, and each file until line 13, so no commit runs a program with a rule that is missing.

| Line | Rule | Rows |
| --- | --- | --- |
| 1 | Evidence `standard`; `NOT_YET`; the words for `**` and `DIVIDE` | HIT-002 to 009, 193 |
| 2 | `run.binary-byte-order`, `run.stop-with-text`; the two keys for lines enter `SELDOM_NEEDED` and are asked (4.10, item 6) | HIT-010 to 017, 019, 056, 068, 172, 173, 180, 187, 196, 198 |
| 3 | `looked_at`; `run.sign-of-zero`, `URR071`; items whose form no page tells | HIT-020, 021, 023 to 041, 059, 171, 174 to 177, 183 to 190, 194, 195, 197, 199 |
| 4 | `string-operands` | HIT-042 to 046, 182 |
| 5 | `URR070` | HIT-047 to 055, 057, 058, 178, 181 |
| 6 | `run.abbreviated-not` enters `SELDOM_NEEDED` and is asked | HIT-018, 060 to 067, 069, 179, 191, 192 |
| 8 | Names of files | HIT-100 to 112 |
| 7 | The values of section 3 but those for files, with the four of files which every program needs: `variable-contents`, `missing-for-update`, `too-large-length`, `external-after-cancel`; the tests and texts which say that HITACHI is refused as a whole | HIT-001, 070 to 099 |
| 9 | Refused files; `length-of-record` leaves `FILE_RULES` | HIT-113 to 129 |
| 10 | `FileStatuses`: 30, 90, the stops, sharing | HIT-130 to 144 |
| 11 | Going on at the end; `USE` | HIT-145 to 153 |
| 12 | `SORT` with a file that fails | HIT-154 to 159 |
| 13 | The values for files | HIT-022, 160 to 170 |

The rows run by `apps/cobaltite-cli/tests/hitachi_cases.rs` and `hitachi_cases.txt`, in the form of `file_cases.txt`, each with `HITACHI` and `HITACHI64`. Until the shipped file has the values they run with a rule file of the test, `tests/hitachi-rules.toml`, which extends the dialect:

- Line 1 makes it, with the values of section 3 that main can read; of those for files only the ones which every program needs. Lines 2 to 4 add their own keys and values to it. It gives `abbreviated-not` until line 6 and `display-numbers` until line 5, which take them out. A key enters `SELDOM_NEEDED` only in the line that also asks for it, so none is read in silence between two commits.
- Line 8 adds the values for files, with `status = "ibm"`.
- Line 7 moves all but these to `HITACHI-run.toml`. The rows of lines 1 to 6 then run with what the dialect has, with the same results.
- Line 10 changes the status to `"hitachi"`; line 13 moves the content and removes the file.

So each row is `yes` in the commit that has it, and stays so. A row about a key without a value takes the value back in its own file (`"unknown"`), so no later line turns it red: HIT-018, 019, 069, 125, 196. HIT-039 and 185 to 187 leave a key out.

Line 7 and `three_ways`: every program of the tests that is lowered with `Dialect::Hitachi` or `Hitachi64` itself runs in the three ways from then on.

| Test | What becomes of its program |
| --- | --- |
| `interp/tests/programs.rs`, functions by dialect | `UPPER-CASE` runs and shows `AB`; `MOD` with `DISPLAY N` is refused by `run.arithmetic`; `ORD-MAX`, `ORD-MIN`, `ABS` as before |
| the same, database condition | refused at the condition, not as a whole |
| `interp/tests/communication.rs:303` | refused by `run.communication`; the assertion for the whole refusal holds for Fujitsu alone |
| `interp/tests/dynamic_length.rs`, `national.rs` | refused at the item, with its page (`lower.rs:2590`, `national.rs:859`) |
| `interp/tests/pointers.rs` | refused by `run.program-names`; line 276 expects that text |
| programs of `semantics/tests` (`calls.rs`, `types.rs`, `options.rs`, `model.rs`) | refused where they have `CALL`, `COMP` or `DISPLAY` of a number, else run |
| `backend/tests/hirdb.rs` | left out, as `EXEC SQL` |

A refusal comes from the lowering, which all three ways share, so it is none of `not_yet.tsv`. A line that differs is explained in `differences.tsv` or is a defect of this work. `results.tsv` is left as it is, and the commit has `Changed-results: HITACHI, HITACHI64: programs run by HITACHI-run.toml`. The comments at `dynamic_length.rs:26`, `national.rs:428` and `programs.rs:499` say that the rules of GnuCOBOL are filled in to come to the item; they lose the words on Hitachi.

Docs with line 7, and again with line 13, in three languages: `docs/dialects/compatibility/README.md` (rows of COBOL2002 at 90, text at 733, 737 and 738), `compatibility/execution.md` (17 to 20, 357, 374), `docs/using/input/README.md` (919), `README.md` (165), `docs/execution/semantic-rules.md` (new keys, values and the kind `standard`), `docs/unspecified-behaviour.md` (59, the two points). The page `docs/using/hitachi.md`, which says until line 7 that the programs are not executed: what runs, what does not yet with division first, how to accept the display of numbers, how to write a division by a literal as a product, how files are named, and the limits of section 7; its examples are tested. Fujitsu stays refused as a whole, and each text says so.

The pages NTSO0086, NTSO0442, NTSO0133 and EY430072 and their search record are on the branch `hitachi-pages`, which batch 301 brings to main; line 3 needs them. The search for `URR071` found the same example and note in five editions (3021-3-602-20 and -50, 3021-3-600-40, 3021-3-601-50, 3020-3-D61-40), none with the condition, and no published output. Its record goes into `docs/evidence/README.md` with line 3, that of `URR070` with line 5.
