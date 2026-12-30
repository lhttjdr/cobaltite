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

Not executed, each refused by name (section 6): division, `**` and numeric functions; binary items; `DISPLAY` of numbers without the policy; `CALL` and `CANCEL`; `ACCEPT` from the console; variable, line sequential, relative, indexed and CSV files; lines for a printer; the names of devices; floating point; national items; the options for VOS3. `FUJITSU` has no such file and is refused as a whole.

The platforms are Linux and Windows on Intel. AIX has another byte order (H 824).

Cases: [cases/hitachi.tsv](cases/hitachi.tsv).

## 2. Parts

One place answers each question, and all three ways and the analyses ask it.

| Question | The place | Who asks |
| --- | --- | --- |
| Value, page and kind of evidence of a rule | `HITACHI-run.toml`; `Run` in `cobaltite-rules/src/run.rs` | all |
| Why a rule has no value, for the message | `NOT_YET` in `run.rs`, new | `Lowerer::needs`, `needs_all`, `unknown_rule` (`cobaltite-ir/src/lower.rs`) |
| Which number is refused by `DISPLAY` | `Lowerer::can_show` (`ir/src/statements.rs`) | `displayed`, `displayed_number`, `shown_literal`, `shown_varying_length`; so run, compiled, Java |
| Whether the bytes of an item are looked at | `ir/src/looked_at.rs`, new | the lowering, once for all programs of the source |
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
| `run.quote` | `apostrophe` | X 463, H 823 | manual |
| `run.integer-dates` | `ansi` | S 610 | standard |
| `run.screens` | `not-supported` | H 248: AIX only | manual |
| `run.sign-of-zero`, new | `kept-by-move` | H 837, 838 | manual |
| `run.configuration` | `none` | no such file in H, chapter 35 | open |
| `run.files.missing-for-update` | `error` | H 125 | manual |
| `run.files.too-large-length` | `error` | H 1084 | manual |
| `run.files.external-after-cancel` | `open` | S 434 | standard |
| `run.files.variable-contents` | `not-used`, new | H 124, 129 | manual |
| `run.files.assigned-name` | `item-or-name` | H 126, 128 | manual |
| `run.files.rest-of-area` | `undefined` | S 504, rule 13 | standard |
| `run.files.record-contains` | `by-records-exact`, new | X 495, rule 5 | manual |
| `run.files.status` | `hitachi`, new | H 131, 132, 183, 1082 to 1084 | manual |
| `run.sort.missing-files` | `error` | H 247 | manual |
| `run.sort.records` | `as-released` | S 533 | standard |
| `run.sort.file-status` | `set` | H 247 | manual |
| `run.sort.return-after-end` | `error` | H 460 | manual |

`run.communication` stays as it is. The binary size errors and `binary` are read only by a user's rule file which gives the order of `COMP` (section 5).

Pages of S for `integer-dates`: the function gives the days since 31 December 1600, so 1 January 1601 is day 1.

### Rules without a value, and what the message adds

`NOT_YET: &[(&str, &str, &str)]` stands beside `POINTS` in `run.rs`: scope, key, reason. `needs`, `needs_all` and `unknown_rule` add ` (<reason>)` behind their text where the key has an entry for the scope of the program, before what a point adds. No other scope has an entry, so no message of another dialect changes. For `HI`:

| Key | Reason, word for word |
| --- | --- |
| `run.arithmetic` | `3021-3-602-50, pp. 87 to 89, tells the digits of intermediate results, which are not done yet: only +, - and * with at most 30 digits are` |
| `run.binary-byte-order` | `on Linux and Windows BINARY, COMP and COMP-4 have the lowest byte first, 3021-3-602-50, p. 824, which is not done yet; for a program compiled with -BigEndian,Bin give run.binary-byte-order = "big-endian" in a rule file` |
| `run.comp-5` | `COMP-5 has the form of COMP, 3021-3-605-60, p. 322, which is not done yet` |
| `run.abbreviated-not` | `whether NOT is part of >= and <= is not settled: ISO/IEC FCD 1989:2001, p. 139, against 3021-3-605-60, pp. 455 and 456; write the subject and the operator again` |
| `run.program-names`, `run.finding-programs`, `run.by-value` | `calls of Hitachi programs are not done yet` |
| `run.accept` | `3021-3-602-50, pp. 219 and 220, which is not done yet` |
| `run.floating-point` | `3021-3-605-60, chapter 6, which is not done yet` |
| `run.recursion` | `3021-3-602-50, p. 364, which is not done yet` |
| `run.files.line-sequential` | `text files, 3021-3-602-50, pp. 145 and 146, which are not done yet` |
| `run.files.length-of-record` | `the records of this file have different lengths: such a file has a header of 128 bytes and 4 bytes before each record, 3021-3-602-50, p. 204, whose contents no page tells; describe records of one length` |
| `run.files.write-without-advancing`, `run.files.lines-of-page` | `lines for a printer end with X'0D', 3021-3-602-50, p. 137, which is not done yet; without ADVANCING, POSITIONING, LINAGE and REPORT the records are written one after another` |

`exact_without_rule` and `raw` (`operands.rs`) say `it raises to a power, of which 18 digits are guaranteed` only where the scope has a point for `run.arithmetic` (RM/COBOL). Elsewhere they say `it raises to a power`. `DIVIDE` with `REMAINDER`, whose text has no reason today (`needs` at `statements.rs:2171`), goes through `unknown_rule` with `it divides, and the decimals of a quotient are not known`.

### Keys which change for all dialects

| Key | Change | Other dialects |
| --- | --- | --- |
| `run.binary-byte-order` | New, `has_big_endian_binaries: bool`, one value `"big-endian"` | IBM, MF, RM and GC get it in their `-run` files; ISO1985 and the GC layers have it from GC. Nothing changes, as `Repr::Binary` and `WholeBinary` are big-endian already |
| `run.sign-of-zero` | New, enum `SignOfZero`: `"dropped"`, `"kept"`, `"kept-by-move"` | MF `kept` (HRLHLHDPF60RS005); IBM, RM, GC `dropped`, what they do today. In a run whose first program is not of Micro Focus and calls one that is, the latter keeps the sign too: the rule is that of the program with the statement, no longer that of the first one. GnuCOBOL keeps the sign of a zoned item in a `MOVE` by `run.zoned-moves = "by-characters"`, which is asked first and stays so |
| `run.abbreviated-not`, `run.files.write-without-advancing`, `run.files.lines-of-page` | Enter `SELDOM_NEEDED` with `false` | All have a value: nothing changes |
| `run.binary-byte-order`, `run.sign-of-zero` | In `SELDOM_NEEDED` with `true`, `Dropped` | A user's file without `extends` which lacks them runs what does not need them |
| `run.files.length-of-record` | Leaves `FILE_RULES`, and is asked with `needs` in `describe_file`, where `record_header` is read | RM/COBOL lacks four rules for files instead of five, so its message for a file is shorter by one name |
| `run.string-operands`, `run.files.variable-contents`, `run.files.record-contains`, `run.files.status` | One more value each | None has it |

The evidence line of `run.binary-byte-order` is `manual` for IBM (Language Reference 6.4, USAGE, BINARY) and `measured` for GC. MF and RM get one only with a page that tells the order, else none: a rule without evidence is shown as `-`. The same holds for `sign-of-zero = "dropped"`: `measured` for GC, none for IBM and RM.

A new key also enters the list of `src/probe.rs` (with `None`), that of `src/options/dump.rs`, and [semantic-rules.md](../docs/execution/semantic-rules.md) in three languages.

## 4. Steps

### 4.1 Before anything runs

1. `Run::for_programs` finds the keys without a value. All of them are in `SELDOM_NEEDED` or `POINTS`, so the program is not refused as a whole.
2. The semantics tells its findings: `STRING ... INTO` a part of an item stops here.
3. The lowering asks for each rule where the program depends on it (section 6). A key that has no value is never read without that question.
4. After all programs are lowered, `looked_at` marks stores and finds index items (4.4).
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
| `MOVE` to an item without a sign, an alphanumeric one or an edited one | no sign |
| `COMPUTE`, `ADD`, `SUBTRACT`, `MULTIPLY`, the step of `PERFORM VARYING`; with `ROUNDED` too | the page says that the result is "not always" -0 (H 838, example 1, note): the point `URR071` |

Runtime:

- `running.rs` gets `set_signs_of_zero(Vec<SignOfZero>)`, one for each program of the run, as `set_commas` has it; `interp/src/lib.rs` and `native/src/lib.rs` set it where they set the commas. `zero_keeps_its_sign()` is true for the running program if its value is not `Dropped`. The other rules of `set_micro_focus_numbers` stay with that flag.
- `negative_zero_edited` asks `UAR022` only for `Kept`. For `KeptByMove` it gives `Ok` without a word, and the three places of `edit.rs` (261, 311, 409) and `moves.rs:197` take the zero as not negative.
- `Unchecked` gets the bit `SIGN_OF_ZERO` (2048). In `statements::put_result`, after `check_result`: if the bit is set, the kind `has_sign_of_zero`, the number is below zero and what would be stored is zero, `running::decide("URR071")` is asked. Refused: `Fault::SignOfZero`, nothing is stored. Accepted: noted once, the sign is kept.
- The bit belongs to one receiver, not to the statement: `Store` gets `asks_sign_of_zero: bool`, and `Store::unchecked(of: Unchecked)` adds the bit. The interpreter, the emission of `cbl_store` and Java ask that function.
- With `ON SIZE ERROR` a number which is too large is not stored, so the question does not arise; one whose decimals are cut is stored, and it does.

Compiled: `inline.rs:506` takes `keeps_sign` from the rule instead of `Surroundings::MicroFocus`. A statement with a store that has the bit is not put into the code, but calls the runtime.

Java: `keeps_sign` (`numbers.rs:553`), `find_filled` (`filled.rs:72`), `micro_focus_numbers` (`files.rs:306`) and `texts.rs:398, 1000` ask `Surroundings::MicroFocus` today. The first two ask the rule. `texts.rs:731` puts `movedToEdited` only for `Kept`; for `KeptByMove` it puts `withoutSignOfZero`. A store with the bit is wrapped: `Cobol.signOfZero(<value>, <decision>, "<item>")`, which throws the text of the refusal for a `Cobol.NegativeZero`, or notes the point and gives it on. The decision is taken by the translator, as `decided_point` does.

### 4.4 Whether bytes are looked at

`looked_at::is_looked_at(programs: &[Program], program: usize, place: &Place) -> bool` tells whether the bytes of an item can be seen by anything but its number. It rests on the list of [checks-of-operations.md](checks-of-operations.md), so a new operation has its line there; `Store` is taken apart in `checks.rs:110`, where its new field stands as `asks_sign_of_zero: _`.

1. Start with the range of the whole item, all occurrences of a table.
2. True at once if the range is in a record of the `FILE SECTION`, `EXTERNAL`, in the `LINKAGE SECTION`, or `GLOBAL`.
3. Go through all operations, ends and conditions of all programs of the source. For each place they read that overlaps the range:
   - the item by its own description (same start, size and numeric kind) in arithmetic, as a subscript, a number of times, or in a comparison, sign or class condition: no look, as its characters there are its digits without the sign;
   - the item by its own description as the sender of a `MOVE`: no look, but a receiver which is signed USAGE DISPLAY or COMP-3 joins the ranges;
   - a group or an alphanumeric description that overlaps, as the sender of a `MOVE`: no look, but the receivers join the ranges;
   - all else, as `DISPLAY`, a comparison of characters, `STRING`, `UNSTRING`, `INSPECT`, a function of characters, `WRITE`, `RELEASE`, an argument of `CALL`: a look.
4. Repeat until no range joins. What only receives, as `MOVE ZEROS TO G`, is never a look.

Used for two things:

- **`asks_sign_of_zero`**: `false` where a `Store` is built, and set afterwards for each store of 4.3, last row, whose item is looked at. These are the stores built at `statements.rs:2360` (the arithmetic statements) and `2432` (the step of `PERFORM VARYING`). The stores at 795 and 868 are those of `MOVE` of a function, which keeps the sign; that at 2231 is a division, which is refused. Where it is not, every reading of H 838 gives the same result, and the program runs without a word.
- **Index items**: an item of `USAGE INDEX` whose bytes are looked at is refused at its description: `not supported: <name> has USAGE INDEX, and the program looks at its bytes, whose form no page tells (3021-3-602-50, p. 824, names only BINARY, COMP and COMP-4)`. Only for rule files with `sign-of-zero = "kept-by-move"` or without `run.binary-byte-order`; the other dialects do not ask.

For a rule file without `run.sign-of-zero` the lowering asks `needs("run.sign-of-zero")` at a `MOVE` or a store that can leave a negative number as zero in an item that is looked at: the sender or an operand is signed (`can_be_negative`), and it has more decimals or more digits before the point than the receiver.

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

### 4.6 NOT before `>=` and `<=`

`A NOT >= C` and `NOT A >= C OR D` are the same by both readings. They differ only where a later operand takes over the operator, or a parenthesis follows it. In `Reader::simple` (`conditions.rs:1102`), with `negated && !o.is_simple` and no value for the rule:

- a parenthesis follows: `unknown_rule` at the operator;
- else `Reader::unsettled_not = Some(node)`. It is cleared where a subject or an operator is read. `object`, for an object with neither (`!stated`), gives `unknown_rule` at that object.

The words behind the key: `NOT before >= or <= counts for an operand which leaves the operator out`. All conditions go through `Reader`: `IF`, `PERFORM UNTIL`, `SEARCH WHEN`, `EVALUATE`.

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
2. An empty name is the refusal there is for a name of spaces only (`without_name`).
3. `stdin`, `stdout` and `stderr`, in small letters and as the whole name, are refused at `OPEN`: `not supported: the file <name> is assigned to <word>, which is a standard file of the process (3021-3-602-50, p. 125) and not done yet`. `STDOUT` is a file.
4. The description of the input is asked with the cut name, then the path is taken. No environment variable is read.
5. Messages show the cut name.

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
| `READ` after it | 46 | S 504 rule 15, S 155 | `at_end` set, as for `PART_RECORD` |
| `REWRITE` after it | 43 | H 184, 1084 | `last_read` empty |
| `CLOSE` after it | 00 | | unchanged |
| A folder, in each mode | 90 | H 1084 | `FileRules::is_folder`; `CobolFile.java:3126` |
| `OPEN` of a file which is not there, `INPUT`, `I-O`, `EXTEND` | 35, also if its folder is not there | H 125 | unchanged |
| `OPEN` which would make a file in a folder that is not there | 30, nothing is made | H 125; S 154: "no further information" | unchanged |
| No room | 34 | H 1083 | unchanged |
| `READ` at the end | 10, then 46 | H 1082, 1084 | unchanged |
| 05, 38, 41, 42, 44, 47, 48, 49 | as today | H 1082 to 1084 | unchanged |

Status 90 is two characters: it is none of the extended statuses of Micro Focus, so `status_text` shows `90`.

After a `READ` that fails the record area is undefined (S 504, rule 15), so no case reads it.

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
- **The status of a missing folder is 30**, not a point: the standard has 30 for what has no further information.
- **Ruled out**: an environment variable `DD_<name>` for a literal, which H 124 does not have; a warning in place of the refusal for variable records, as their header is unknown and other programs read the file.

## 6. Refusals

| What | Place | Words | Remedy |
| --- | --- | --- | --- |
| `/`, `DIVIDE`, `**`, more than 30 digits, numeric functions | `shaped_for`, `raw`, `statements.rs:2171` | `run.arithmetic` and its reason | a product with a decimal literal |
| Binary items that are used | `Lowerer::kind` | `run.binary-byte-order`, `run.comp-5` | USAGE DISPLAY or COMP-3; the key, for `-BigEndian,Bin` |
| `DISPLAY` of a number | `can_show` and the places of 4.5 | `URR070` | the point at `unguaranteed`; an edited item |
| A negative result that becomes zero | `put_result`, while the program runs | `URR071` | the point at `unguaranteed` |
| `NOT >=` and `NOT <=` taken over | `conditions.rs` | 4.6 | subject and operator written again |
| Index item looked at | `looked_at` | 4.4 | |
| Part as the target of `STRING` | semantics | 4.7 | an item for the part, with `REDEFINES` |
| `CALL`, `CANCEL`, contained programs | `calls.rs`, `lower.rs:950` | `run.program-names`, `run.finding-programs` | |
| `ACCEPT` from the console, floating point, `RECURSIVE` | where they are asked today | their reason | |
| Files | 4.9, 4.10 | there | there |
| `SORT` whose file fails, with `FILE STATUS` | 4.13, while the program runs | there | without `FILE STATUS` the run ends with the status |

The two points, in `unspecified/run.toml`:

| Code | Name | `values`, `unguaranteed` | `what` |
| --- | --- | --- | --- |
| `URR070` | `unspecified.run.display-numbers-hi` | `sign-in-front`, `readable`, `digits-and-sign`, `as-stored`; `sign-in-front`, "as LEADING SEPARATE, X 541, and unsigned digits alone" | what `DISPLAY` shows of a number, for Hitachi COBOL2002, also of an unsigned one and of zero with a minus sign; an item with SIGN TRAILING SEPARATE shows its sign behind |
| `URR071` | `unspecified.run.sign-of-zero-hi` | `kept`, `dropped`; `kept`, "H 838, example 1, gives -0" | whether an arithmetic statement whose negative result is cut to zero leaves the minus sign |

Both have `class = "unknown"`, `scope = "HI"`, and `searched` with the pages above and the record in `docs/evidence/README.md`. `measured` refuses, as no source is allowed.

## 7. Known limits

- A `RECORD CONTAINS 5 TO 8` over records of 5 bytes makes a fixed file by X 495, and is refused: no page tells the length of its records.
- `CBLD_<file>` with `SAMENDIO` or `SAMAADV` (H 183, 199) is not read, so a run with it behaves as without.
- The rules of `run.external-records`, `run.collating-sequence` for a contained program and `run.files.external-after-cancel` need `CALL`. Their cases run with a rule file which extends `HITACHI64` and gives `program-names`, `finding-programs` and nothing else.
- In Java an item behind a table with `OCCURS DEPENDING ON` is refused, as for IBM.
- `check`, `lint` and the graph read no rule for executing but those below, so they tell none of these refusals. `check` and `lint` tell the operands of `STRING` and `UNSTRING`. The graph follows `QUOTE` as an apostrophe in the names a program builds, and no longer keeps the old value of a receiver after a division, as a division by zero ends the program (`may_keep_target`).

## 8. Order of building

Each line is one commit with its rows, tests and docs. HITACHI is refused as a whole until line 7, and each file until line 13, so no commit runs a program with a rule that is missing.

| Line | Rule | Rows |
| --- | --- | --- |
| 1 | Evidence `standard`; `NOT_YET`; the words for `**` and `DIVIDE` | HIT-001 to 009 |
| 2 | `run.binary-byte-order`; the three keys in `SELDOM_NEEDED` | HIT-010 to 019 |
| 3 | `looked_at`; `run.sign-of-zero`, `URR071`; index items | HIT-020 to 039 |
| 4 | `string-operands` | HIT-040 to 044 |
| 5 | `URR070` | HIT-045 to 059 |
| 6 | `NOT` before `>=` and `<=` | HIT-060 to 067 |
| 7 | The values of section 3 but those for files; the tests and texts which say that HITACHI is refused as a whole | HIT-070 to 099 |
| 8 | Names of files | HIT-100 to 112 |
| 9 | Refused files; `length-of-record` leaves `FILE_RULES` | HIT-113 to 129 |
| 10 | `FileStatuses`, 30 and 90 | HIT-130 to 144 |
| 11 | Going on at the end | HIT-145 to 153 |
| 12 | `SORT` with a file that fails | HIT-154 to 159 |
| 13 | The values for files | HIT-160 to 169 |

Lines 8 and 9 are tested with a rule file `files-hitachi.toml` that extends `HITACHI64` and has `status = "ibm"`; line 13 takes it away. The rows run by `apps/cobaltite-cli/tests/hitachi_cases.rs` and `hitachi_cases.txt`, in the form of `file_cases.txt`; each row runs with `HITACHI` and `HITACHI64`.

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

Docs with line 7, and again with line 13, in three languages: `docs/dialects/compatibility/README.md` (rows of COBOL2002 at 90, text at 733, 737 and 738), `compatibility/execution.md` (17 to 20, 357, 374), `docs/using/input/README.md` (919), `README.md` (165), `docs/execution/semantic-rules.md` (new keys, values and the kind `standard`), `docs/unspecified-behaviour.md` (59, the two points). A new page `docs/using/hitachi.md`: what runs, what does not yet with division first, how to accept the display of numbers, how to write a division by a literal as a product, how files are named; its examples are tested. Fujitsu stays refused as a whole, and each text says so.

The pages NTSO0086, NTSO0442, NTSO0133 and EY430072 are on the branch `hitachi-pages`, which has to be merged before line 2.
