# USAGE with a number of bytes

`BINARY (4)`, `COMP (4)`, `COMP-4 (4)` and `COMP-5 (4)` of Micro Focus and RM/COBOL: what the number changes, who gets it from a group, and which places ask for it. Cases: [cases/usage-bytes.tsv](cases/usage-bytes.tsv). The order of digits and signs in `DISPLAY`: [mf-display-numbers.md](mf-display-numbers.md). Entries as a whole: [data-descriptions.md](data-descriptions.md).

## Purpose and limits

- **The number gives the bytes and nothing else** (HRLHLHPDF40Q: "Integer-1 specifies the number of bytes allocated for a binary (radix-2) data item"). An item with the bytes which it has anyway is the same as without the number, in every statement and every finding.
- Micro Focus has `BINARY`, `COMP-4` and `COMP-5` with the number from 2.3 on and `COMP` from 4.0 on; RM/COBOL has it for `COMP` only where its configuration makes `COMP` binary (Language Reference 12, p. 140), which is not done here. The grammar says so (`usageOperand` in `Cobol.kg`), and `--strict` refuses the form at an earlier release with the warning that it came later; without `--strict` it parses at every release, as other syntax of a later release does. `COMP-X` has no such form.
- Not here: what an item with fewer bytes than its picture needs does with a number which does not fit (`UDT046`).

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-semantics/src/storage.rs`: `Usage::from_text`, `bytes_from_text` | The word, and the number behind it | the model |
| `crates/cobaltite-semantics/src/lib.rs`: `DataItem::usage`, `DataItem::usage_bytes` | The two, apart | all |
| `crates/cobaltite-semantics/src/build.rs`: `item` | The number of a group for its items; the constant in `COMP (S)`; the directives which make `COMP` something else | the model |
| `crates/cobaltite-semantics/src/storage.rs`: `size_of_item`, `sync_alignment`, `has_untold_boundary` | The bytes and the boundary | layout |
| `crates/cobaltite-ir/src/lower.rs`: `binary_repr` | How a binary item is stored, for an item, for a parameter (`kind_of_parameter` in `prototypes.rs`) and for Java (`number_of_item` in `data.rs`) | run, compiled, Java |
| `storage.binary.group-bytes` in `crates/cobaltite-rules/rules` | To which items the number of a group goes | the model |

The interpreter, the runtime, the native back ends and lint do not read `Usage`: they see `Kind`, `Repr` and the findings of the semantics.

## Data and states

- `DataItem::usage_bytes: Option<u64>` is the number which counts for the item, its own or that of a group, 1 to 16. `Usage` has only the word: `COMP (4)` is `Usage::Binary` with `usage_bytes` 4, `COMP-5 (4)` is `Usage::NativeBinary` with 4.
- A field of the item and not a part of the variant, because the graph writes the name of the variant as `usage`, and nearly every reader asks only for the word. Who asks for the bytes asks the layout.
- The number has no reader but these: `size_of_item`, `has_untold_boundary`, the sync boundary in `layout.rs`, the inheritance in `item`, `UDT046` in `kind_of`, `pro_cobol.rs` (`COMP5=YES`), `lacks_bytes_of_group` in `layout.rs`, `cobsql.rs` (`USQ144`), `sql.rs` (`GEN-SQLCA`, and `SQLADR` `USQ145`), the id of a method in the graph, `number_of_item` in `java/data.rs`, the Java type choice in `java_of` (`objects.rs`), and the text of a message.
- `Usage::given_bytes` and `Usage::is_comp_5` are gone, so that the compiler names each place which asked them.
- `size_of_item(item, rules)` takes the place of `size_of(picture, usage, sign, rules)` wherever there is an item. `size_of` keeps its form with one more argument, for `COMP-6"1"` and the tests.
- Items which the build makes itself: the implicit integers of RM/COBOL are `Binary` with 4, `COMP-1` of RM/COBOL is `Binary` with 2.

`storage.binary.group-bytes`:

| Value | To which items the number of a group goes | Who has it |
| --- | --- | --- |
| `"binary-items"` | each binary item in it without a number of its own, also one with a USAGE clause | `MF` (HRLHLHPDF40Q) |
| `"items-without-usage"` | each item without a USAGE clause which is in no nearer group with one | `RM` (Language Reference 12, p. 141, in the same words in 7.5, 8.0 and 9), and `DIALECT"RM"` of Micro Focus (HRLHLHDRMF01U909) |

- The list of `DIALECT"RM"` in `directive-sets/MF.toml` sets it among its `rules`, and `without-dialect` sets it back, as with `storage.empty-groups`; `IBMCOMP` and `NOIBMCOMP` do not touch it. `dialect-rm-storage-mf.toml` of the tests gets the line too.
- The page of the dialect goes before the general one, as it tells what `DIALECT"RM"` emulates.
- The bytes of an item without a number are those of the table in force: `9(2) BINARY` has 2 with RM/COBOL and with the storage of `DIALECT"RM"`, and 1 with Micro Focus otherwise.
- Without the key, as in a rule file which has `given-bytes` and extends neither `MF` nor `RM`, or with `"unknown"`, an item with a USAGE clause and no number in such a group has no known length, and neither has an item without one in a group which is such an item (`lacks_bytes_of_group` in `layout.rs`). The message names the key.
- `COMP-1` of RM/COBOL at a group goes by the key too: ours, as p. 141 has its two rules for `COMP-4`, `COMP-5` and `BINARY`, and says that an item cannot contradict the USAGE of its group.

## Steps

In `item` of `build.rs`, in this order:

1. `operand` is split into the word and what stands between the parentheses. `own_usage` comes from the word.
2. What stands between them is asked of `Builder::number`, which knows the constants of level 78 and of directives (HRLHLHPDF40R: a constant is replaced by its value). 1 to 16 is `own_bytes`. Anything else leaves `Usage::Other` with the whole text, and `size_of_item` says why it has no size.
3. The rules which look at the word (`COMP1`, `COMP`, `COMP2`, `MS`) compare the word and not the whole operand. Where `COMP` is not binary by one of them and there is a number, the entry is refused, see Refusals.
4. `inherited` is the usage and the bytes of the parent. A text, alphabetic or edited picture in a group with a number of bytes takes neither, as today without the number, and is `DISPLAY` (HRLHLHPDF40Q); so is an edited or alphabetic one with `COMP-5`. A picture of `X` with `COMP-5` takes both.
5. An item without a USAGE clause has the usage and the bytes of the parent. One with `Binary` or `NativeBinary` of its own and without `own_bytes` has the bytes of the parent with `"binary-items"`, and none with `"items-without-usage"`. A group is treated as an item, so its items take from it what it has: in RM/COBOL a group with `BINARY` and no number ends the number of the group around it.
6. `TYPEDEF`, `TYPE` and `SAME AS` copy the bytes with the usage (`to.usage = from.usage` gets a second line).

### Who asks, and what changes

| Place | Today with a number | With the field |
| --- | --- | --- |
| `build.rs`, texts in a group | the number of bytes makes the text "not known" | DISPLAY |
| `prototypes.rs`: `has_same_usage` | compares the text, so a blank is a difference | compares the word; `is_same` compares the bytes of the layout, so `COMP` and `COMP (4)` of four bytes are one description, and `COMP (8)` another |
| `prototypes.rs`: `binary_of` | not binary | binary, and converted `BY VALUE` and after `RETURNING` with `PROTOTYPE"RELAXED"` (HRCDRHCDIR7K) |
| `ir/prototypes.rs`: `kind_of_formal` | `USAGE Other("COMP (4)")` | binary. Its two messages say the usage with `usage_text`, never with `{:?}` |
| `ir/sql.rs`: own `SQLCODE` with `GEN-SQLCA` | refused | taken with 4 bytes; the condition gets `layout.size == 4`, so `COMP-5 (8)` stays refused |
| `types.rs`: `kind`; `calls.rs`: `number`, `is_length`, `is_byte`; `uses.rs`: `is_own`; `initialize.rs`: `is_of` | nothing is told | as without the number |
| `cobsql.rs`: the item and `holds_binary` | runs | an item with a number asks `USQ144` beside the question for `COMP`. Not in a SQLCA, ORACA or SQLDA (`area`): there it is as `COMP`, read by value at every level, and the bytes of the area are refused in the words of today (`holds_binary`, by the word) |
| `ir/sql.rs`: `sqladr_buffer` | runs with the length turned round | an item with a number asks `USQ145`, one without `USQ053` |
| `forbidden.rs`: `is_alike` (VALUE of a redefinition) | compares the text | compares the word. It only chooses what the refusal advises, `and give it to A` or a statement, as every VALUE of a redefinition is refused; its caller has compared the bytes (`range`) before, so `COMP (4)` and `COMP (8)` never come here as a pair |
| `types.rs`: `can_hold` (POINTER of STRING) | not asked, as `kind` is unknown | right by the word: `COMP` is cut to its digits, `COMP-5` holds what the bytes of the layout hold |
| `layout.rs`: `goes_by_mfsync` | asks `given_bytes` beside the word | the word alone |
| `ir/objects.rs`: `java_of` | no number reaches it as `Usage::Binary` | an item with a number is `not of a type which Java has`: the type goes by the digits, and only IBM has these classes, whose grammar has no number |
| `pro_cobol.rs`: `COMP5=YES` | refused, `other` | asks `usage_bytes` first and stays refused in the same words |
| `layout.rs`: certainty of a wrong length | uncertain | `X(4) COMP (4)` is a problem, as `X(4) COMP` |
| `lower.rs`, `ir/prototypes.rs`, `java/data.rs` | three tables of the same | `binary_repr` |
| `graph/data.rs`: `usage` | `other` | `binary`, `native-binary` |
| `graph/ids.rs`: `type_of` | `COMP (4)` as written | `BINARY(4)`, `COMP-5(4)`: the number stays, else two methods with 4 and with 8 bytes are one id |

- **Each match on `Usage` in the places of this table lists its arms**; a `_` arm there goes. It is what hid the form.
- `binary_repr(usage, rules)`: `Binary` gives `Repr::Binary` or, without cuts, `Repr::WholeBinary`; `NativeBinary` gives `Repr::Wrapped` or `Repr::Native`; `CompX` as now. In Java an item with `WholeBinary` is refused by `run.binary`, as today. A COMP item of a rule set with `run.binary = "bytes"` which nothing uses keeps `Repr::Binary` there: the change is not made for items without a number.
- `UDT046` stays where it is, behind the same question (`usage_bytes` of the item) and before anything else of the kind.
- The format of the graph does not rise: no shape and no value is new, and the key of a unit has the hash of the program.

## Decisions

- **One representation, not a question for each place.** `is_comp_5` cured the places which used it and left all others of the table above.
- **The text of a message is the USAGE as it is written**, at the item or at the nearest group which has one (`Program::usage_text`): `BINARY(1)`. An item without one has the word of its variant and the number.
- **`COMP` against `COMP (4)` of four bytes is one description**: the page gives the number no other effect. With `IBMCOMP` the bytes after rounding are compared.
- **A constant** in the parentheses is taken. A name which is no constant described before is refused with its name.
- **`X(4) COMP-5 (4)`, and `X(2)` in a group with `COMP-5 (4)`**, stay as they are: uncertain in check, and refused before anything runs, as an item whose length is not known is refused there. No page tells whether the length is that of the picture or the number. `COMP-X` in a group with a number keeps its own bytes, as it can have none.
- **COBSQL: the point `USQ144`**, refused by default, `unguaranteed` goes on as today.
  - fcx1742952535182: "all variables in Working-Storage defined as COMP or COMP-4 are converted to COMP-5"; with MAKESYN those "inside a DECLARE SECTION". wsr1742952511382: "Oracle converts all COMP, BINARY or COMP-4 data items to COMP-5" with DECLARE_SECTION=NO. Neither says whether an item with a number of bytes is one of them, nor do they agree on the items without.
  - It matters: today the host variables are right, but `DISPLAY` shows `+000000007` for the `+0000000007` of `COMP-5`, the bytes are in the other order, and 12345 in `S9(4)` becomes 2345.
  - `COMP` without a number is refused as before, at every level.
- **`CALL "SQLADR"`: the point `USQ145`**, the same two levels. "Oracle libraries expect binary numbers to be stored in Little Endian format" (19c, F.1.2), and COMP5=YES converts "all COMP data items"; nothing is said of an item with a number. Without the conversion SQLLIB reads a length of 1 as 256, which is what `unguaranteed` does. It is not a value of `USQ053`, which asks for the item without a number and has no value.
- **Text of the points** (`unspecified/sql.toml`): class `unknown`, scope `SQL`; `USQ144` `values = ["big-endian"]`, `USQ145` `values = ["machine-order"]`; `searched` has the pages above, `docs/evidence/sql.md` (`mf-cobsql`, `procobol-var-length-field-byte-order`), and `why` what the program then gives, as told here.

## Refusals

| What | Where | Words |
| --- | --- | --- |
| `COMP (n)` where `COMP"DISPLAY"`, `COMP"PACKED"`, `COMP"UNPACKED"` (also from `DIALECT"RM"`) or `MS` makes `COMP` something which is not binary, at an item or a group | `item` in `build.rs` leaves `Other` with the word and n; `size_of_item` refuses it, in check and before anything runs: the error COBCH1804 (afs1742953264826) | `USAGE COMP (2) with COMP"DISPLAY": only a binary item can have a number of bytes, and COMP is none then (COBCH1804, afs1742953264826); remove the number, or give COMP"BINARY"; BINARY (2) is binary with every directive`. With `MS` the page is HRLHLHDMSO01U906; no page tells what `COMP"BINARY"` does beside `MS`, so the remedy is not offered there. With `storage.comp = "decimal"` in a rule file the words name the rule (`USAGE COMP (2) with storage.comp = "decimal": ...`), and `COMP"BINARY"` gives the binary item back |
| 0, 17, -1, from a literal, a level 78 constant or a `$SET CONSTANT` | `size_of_item`, `NoSize::Wrong`, a problem in check | `USAGE COMP (17): the number of bytes has to be from 1 to 16 (HRLHLHPDF40Q, COBCH1803)`; with RM/COBOL `(RM/COBOL Language Reference 12, p. 140)` |
| `COMP (S)`, `S` no constant described before | the same place, uncertain, as a copybook can be missing | `USAGE COMP (S): S is no constant of level 78 with an integer which is described before this entry` |
| `X(4) COMP (4)` | `size_of_item` | `USAGE COMP (4) needs a numeric picture, not X(4)` |
| `X(4) COMP-5 (4)`, `X(2)` in a group with it | `size_of_item`, `NoSize::Unknown` | `USAGE COMP-5 (4) needs a numeric picture`, as today |
| PREPROCESS(cobsql) with a binary item with a number | `cobsql.rs`, where `COMP` is refused, before anything runs; `USQ144` | `not supported with PREPROCESS(cobsql): N, an item of USAGE COMP (4), as no page tells whether COBSQL converts an item with a number of bytes to COMP-5 (fcx1742952535182, wsr1742952511382); write COMP-5 (4)` |
| the buffer of `CALL "SQLADR"` | `sqladr_buffer`, when lowered; `USQ145` | `not supported: the buffer BF of CALL "SQLADR" begins with VL, which is COMP (2) (big-endian) here, and no page tells whether the precompiler makes it COMP-5, the order in which SQLLIB reads a length (19c, F.1.2, GUID-5EBBE48C); write COMP-5 (2)` |

Other dialects, and a rule set with `given-bytes = false` or none, have no number of bytes: the USAGE as written stays unknown (`the rules of IBM do not tell the size of USAGE BINARY (4)`), and 17 or a name gives `not supported: USAGE ..., with its number of bytes`, as does another usage with parentheses, as `SQL TYPE IS LONG-VARBINARY(5)` (ours; rows UBY-098, UBY-099 and UBY-101). `BINARY (n)` and `COMP-4 (n)` run with all of these directives: they change `COMP` alone. COBCH1804 ("A non-BINARY usage should not have a length specifier", afs1742953264826) says that a number behind `COMP` is allowed only where `COMP` is treated as binary, by `COMP"BINARY"` or a dialect which sets it (`DIALECT"MF"`, `DIALECT"ACU"`); RM/COBOL has the same rule (Language Reference 12, p. 140).

## Programs which change

For [other results](../docs/using/other-results.md), each with an example which a test runs:

| Who | An earlier Cobaltite | Now | What to do |
| --- | --- | --- | --- |
| RM/COBOL: an item with a USAGE of its own in a group with a number of bytes, as `01 G BINARY (4). 05 N PIC 9(2) BINARY` | `N` had the 4 bytes of the group | `N` has 2, those of its picture. `LENGTH OF G`, a `MOVE` of `G` and what redefines it change | Nothing, where the group is used in the program alone; `BINARY (4)` at the item keeps the old bytes |
| RM/COBOL: the same with fewer bytes than the picture of the item needs, as `01 G BINARY (1). 05 N PIC 9(4) BINARY`, or more than four digits in a group with `COMP-1` | Refused with `UDT046` | Runs, as the bytes of the group do not count for `N` | Nothing |
| A rule file which has the storage of RM/COBOL and rules for files: the first | The records had the longer items | They are shorter; an old file read with the description gives other numbers, and with the rules of `RM.toml` a record more | Convert the file, see below |
| A rule file with `given-bytes` and without the key, or with `"unknown"`: the first | `N` had the bytes of the group | Refused where the length is needed, with the name of the key | Add `group-bytes` |
| Micro Focus with `DIALECT"RM"`: the same | check, layout and the graph had 4 bytes | 2 | Nothing: programs with the dialect do not run yet |
| `PREPROCESS(cobsql)`: the bytes of a SQLCA, SQLERRM or ORACA whose own description has `COMP (n)`, `COMP-4 (n)` or `BINARY (n)` | The bytes were in the other order | Refused, as with `COMP`; its fields are read as before | Read the fields, or describe them with `COMP-5 (n)` |
| `PREPROCESS(cobsql)`: items of `COMP (n)`, `COMP-4 (n)`, `BINARY (n)` | The program ran, with a digit less in `DISPLAY` and the bytes in the other order | Refused, as with `COMP` | `COMP-5 (n)`; or `USQ144=unguaranteed`, which goes on as before with a warning |
| Pro\*COBOL: `CALL "SQLADR"` with a buffer which begins with such an item | SQLLIB got a wrong length | Refused | `COMP-5 (n)` for the length; or `USQ145=unguaranteed` |
| `COMP (n)` with `COMP"DISPLAY"`, `COMP"PACKED"`, `COMP"UNPACKED"` or `MS` | A binary item of n bytes | Refused | `BINARY (n)`, which has the same bytes |
| `check` and `lint` of programs with a number of bytes | Findings were left out | They are told, and check can end with 1 | Correct what is told |
| The graph | `usage` was `other`; ids of methods had the USAGE as written | `binary`, `native-binary`; `BINARY(4)` | Write the base layer again |
| GnuCOBOL: an item of `COMP-X` whose use is refused, as `01 A PIC 9(4) COMP-X` | The message named the usage `CompX` | It names `COMP-X`, as the program writes it | Nothing |

**No file was written with `--dialect RM`**: its files are refused, as their rules are not known. A file which RM/COBOL itself wrote has the new bytes.

To convert a file, in this order (UBY-014; tried with both layouts):

1. Copy the record description, give the binary items (and groups) which have a USAGE and no number the number of the group, `05 B PIC 9(2) BINARY (4)`, and other names. This is the old record.
2. Write a program with two files, the old record for the old file and the unchanged description for the new one. It moves item by item, not the group.
3. Put the new file in the place of the old one.

Where the record has to stay, step 1 alone is enough: write the number at the items of the description itself.

Programs which were refused and run now: a text in a group with a number, and prototypes with another spelling. Nobody has to do anything.

## Tests

- `usage_bytes.rs` of cobaltite-cli, `with_and_without_the_bytes`: each program of `tests/usage-bytes/` has `@USAGE@` in it and is taken with the word and with the word and its bytes, for each word, at the item, from the group, from the group around the group, and through `TYPEDEF`. Output, status, messages, findings of check and lint, and the graph have to be the same; the USAGE in a message and the number in an id are put aside. It has no list of exceptions. The bytes it adds are those which the word has in the table (4 for `S9(9)`), so it shows that the number changes nothing else. `a_number_which_differs_from_the_table_is_used_everywhere_hrlhlhpdf40q` takes `S9(9) COMP (8)` and `S9(4) COMP-5 (4)`, whose bytes differ from the table (4 and 2), and checks the lengths of items and groups, a redefinition, the graph and Java (`COMP-5 (8)` holds 4294967296); a place which asks for the word alone or for the whole text turns it red.
- Its programs, one for each: MOVE, DISPLAY and arithmetic with a text beside it; STRING and UNSTRING; a part; subscript, `DEPENDING ON`, `TIMES`, `GO TO`; `PERFORM VARYING`; `CORRESPONDING`; SORT by it; a bitwise operator; level 78 with its length; `STOP RUN` with it; CALL with the parameter alike, short, in `COMP-3` and in `DISPLAY`; a program prototype; two descriptions of one file; a library routine with a length; a host variable and its indicator; a record of a file, RECORD KEY, RELATIVE KEY, the key of an SD, SEARCH ALL; a field on the screen (with `keys` in a description of the input), JSON GENERATE, XML GENERATE; a MOVE of the group.
- The rows of `storage.binary.group-bytes` are the programs of `usage_bytes_cases.txt` (UBY-001 to 019, 037 and 038), run by `data_cases.rs`, and four tests there; UBY-021 to 026, 033, 036, 055 and 090 to 096 are programs of `usage_bytes_cases.txt` too.
- The other rows name the test which holds them: `with_and_without_the_bytes_hrlhlhpdf40q`, `a_number_which_differs_from_the_table_is_used_everywhere_hrlhlhpdf40q`, `a_refused_comp_x_item_of_gnucobol_names_the_usage_as_written_hrlhlhpdf40q`, `comp_decimal_by_the_rule_refuses_a_number_naming_the_rule_afs1742953264826`, `prototypes_go_by_the_bytes_hrlhlhpdf620s004`, `call_prototypes_convert_items_with_a_number_of_bytes_hrcdrhcdir7k`, `own_sqlcode_with_a_number_of_bytes_sc27_8845_02`, `parameters_with_a_number_of_bytes_show_the_usage_as_written_hrlhlhpdf40q`, `numbers_of_bytes_which_cannot_be_hrlhlhpdf40q_yam1742953264737`, `a_move_to_a_number_with_fewer_bytes_has_no_truncation_finding_hrlhlhpdf40q`, `a_number_behind_comp_which_is_not_binary_afs1742953264826`, `value_of_a_redefinition_with_a_number_of_bytes_hrlhlhpdf40k_hrlhlhpdf40r`, `a_pointer_with_a_number_of_bytes_hrlhlhpdf40q`, `mfsync_with_a_number_of_bytes_hrcdrhcdir83`, `cobsql_and_items_with_a_number_of_bytes_wsr1742952511382`, `cobsql_and_a_number_of_bytes_in_a_copybook_wsr1742952511382`, `a_length_for_sqladr_with_a_number_of_bytes_guid_5ebbe48c`, `comp5_and_items_with_a_number_of_bytes_a96113_04`, `the_graph_of_items_with_a_number_of_bytes_hrlhlhpdf40q`, `areas_of_cobsql_with_a_number_of_bytes_wsr1742952511382`, `releases_without_a_number_of_bytes_hrlhlhpdf40q`, `micro_focus_ibmcomp_raises_given_bytes_hrlhlhpdf40q`, `ibmcomp_sync_of_16_bytes_is_the_point_udt051_hrlhlhclanu935`, `rm_language_implicit_data_names_lrm_p120` and `guide_on_a_number_of_bytes_wsr1742952511382_guid_5ebbe48c_afs1742953264826`.
- What the change could break is a row each: `COMP5=YES`, `UDT046` in all ways, `UDT051`, implicit items and `COMP-1` of RM/COBOL, `NOTRUNC` in Java.
- Options dump, P15 of the rule key: the script compares the dump texts of the base and this branch block by block and classifies each differing line as a rule value or as provenance (`rules.known...file`). Criterion: a changed value line is covered when the block that holds it has `DIALECT"RM"` in its label, in either case (a nested course `after DIALECT"RM"` inside an `after` block, or the label of the option row itself, `DIALECT"RM"` or `DIALECT"rm"`). Result: 7 new rows, 2 rows changed alone and under (`DIALECT"RM"`, `DIALECT"rm"`), 26 rows whose `after` hash changed; in the 26 the changed value lines lie in nested blocks labelled `DIALECT"RM"`/`DIALECT"rm"`, and the only row with a changed value line outside such a label is `(mf, DIALECT"rm")` itself, whose changed option is the label; outside those labels only the provenance lines `rules.known.storage.binary.group-bytes.file` change, in the course after `DIALECT"ACU"` / `ACU`, as `rules.known.names.assign-devices.file` does in the base dump (log of the self-check, `p15.txt`).

## Docs which change with the code

- `docs/using/other-results.md`: the table above, with the examples of UBY-001, 070, 072 and 074.
- `docs/execution/semantic-rules.md`: the key `storage.binary.group-bytes`.
- `docs/dialects/compatibility/option-effects.md`: the rules which `DIALECT"RM"` sets are five; the group in its paragraph on `IBMCOMP`.
- `docs/dialects/compatibility/options.md`: `COMP"DISPLAY"` and the others with a number of bytes are refused with COBCH1804.
- `docs/dialects/compatibility/execution.md`: the row of `BINARY (n)` names texts in such a group.
- `docs/evidence/micro-focus.md`: COBCH1804 and COBCH1803 are errors of the program, not a registered point: a number behind `COMP` which is not binary is refused with COBCH1804 (afs1742953264826), and `COMP"BINARY"` or a dialect which sets it is the remedy. The text of `UDT046` says "3.0 and the older manuals do not have the number of bytes": HRLHLHPDF40Q of 4.0 has it, and says no more than 5.0 to 11.0.
- `docs/ai/graph-export/README.md`, en, zh and ja, where the signature of a method is told: a parameter with a number of bytes has it behind the usage, `show(V:S9(9):BINARY(4))`, and `BINARY`, `COMP` and `COMP-4` are one word there, `COMP-5` another.
- `docs/unspecified-behaviour.md` and the inventory: `USQ144`, `USQ145`.
- `docs/using/input/procobol-options.md` stays right (`COMP-4 (2)` refused with `COMP5=YES`).
- The cases `DAT-044` to `DAT-047`, `DAT-354`, `MDN-070`, `MDN-074` and `MDN-076` stay right.

## Known limits

- A level 66 has the usage `DISPLAY` in the model, whatever it renames, so findings of its item are not told for it, and a bitwise operator refuses it: not yet, the question is the same with and without the number. `BINARY-LONG` and `COMP-6` are `other` in the graph for the same reason.
- `UDT046` counts for RM/COBOL too, though its Language Reference (12, p. 143) tells the size error by the bytes: not yet.
- `DIALECT"RM"` does not run. With `DIALECT"MF"` behind it `run` and the compiled program do, and Java refuses the call convention 1024 which it leaves.
- With RM/COBOL a `COMP-5` item in a statement is refused, as there is no rule for `run.comp-5`: only the layout of such a group is seen.
