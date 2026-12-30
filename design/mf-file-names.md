# File names of Micro Focus

How the name in `ASSIGN` becomes the path of a file: `dd_` variables, lists of paths, `$`, `ASSIGN TO EXTERNAL`, `COBDATA` and the external file mapper, by the version of the product. Cases: [cases/mf-file-names.tsv](cases/mf-file-names.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-file-name-points).

## Purpose and limits

- Only Micro Focus. `OPEN`, `DELETE FILE` and the library routines that open or make a file use one mapping; `run` and compiled programs call the same `assigned_os_path`, and Java has a second implementation in `CobolFile.java`. `check`, `lint`, `graph` and the formatter do not read the mapping: the IR carries `Mapping::MicroFocus` and the name is mapped when a statement runs.
- What stands in the program, literal, item or implicit item, is in [files.md](files.md). Devices and pipes are decided after the mapping.
- Done here: the settled rules of Object COBOL 4.1 for `$` (2.3.5 of its fhname) and path lists (2.3.1), the `$filename` variable of `ASSIGN TO EXTERNAL` (2.3.2) in Object COBOL 4.1 and COBOL 3.2, `$file1` with its own variable in COBOL 3.2 (p. 51), level 10 where both then agree, and `OPEN OUTPUT` of a list in Object COBOL 4.1. Java mirrors Object COBOL 4.1; it does not translate COBOL 3.2 (see below).
- Not done here: the points that rest on manual silence remain plain refusals (no point code is added), and the other limits below stay refused.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-runtime/src/files.rs`, `assigned_os_path` / `assigned_path_in` | The mapping of run and compiled programs. `micro_focus_path_on` takes the version: `cobol32_path` for COBOL 3.2, `later_path` for Object COBOL 4.1 and later, `level10_path` for level 10 alone |
| there, `later_path` -> `micro_focus_mapped_path` -> `mapped_by` | Object COBOL 4.1 is the procedure `Procedure::OBJECT_COBOL`, which calls `object_cobol_mapped`; the result is `Mapped { paths, unlisted, pipe }` |
| there, `object_cobol_mapped`, `forced_value`, `mapping_value`, `listed_values` | The rules of Object COBOL 4.1, the `$` value check (`forced_value`), the normal value check (a pipe refusal, then a `;` list through `listed_values` with `object_cobol = true`; `mapped_by` passes `false`) |
| there, `listed_path`, `output_searched` | The choice of a path of a list, before COBDATA and devices |
| there, `cobol32_path`, `cobol32_paths`, `cobol32_located` | COBOL 3.2, `:` lists and COBDATA |
| there, `with_cobdata`, `reserved_cobdata`, `micro_focus_device` | COBDATA for a single path, COBDATA on Windows before 2.3, device names after the mapping |
| `crates/cobaltite-interp/src/files.rs`, `located` / `located_name`, `open`, `delete_file` | Run: an `Unlocated::Status` becomes the status of OPEN or DELETE FILE and no file is opened |
| `crates/cobaltite-interp/src/library.rs` (`place_of_status`) and `crates/cobaltite-runtime/src/byte_files.rs`, `whole_files.rs` | A routine that names a file: `Located::Not("a name which the mapping of file names gives no place")` is a refusal, as a device is |
| `crates/cobaltite-native/src/lib.rs`, `located_name` | Compiled programs: the same `assigned_os_path`, with the same `Unlocated` |
| `crates/cobaltite-java/src/CobolFile.java` | `objectCobolMapped`, `mappedBy`, `forcedValue`/`mappingValue`, `listedValues`, `listedPath`, `outputSearched`, `withCobdata`, `place`, `path`, `open`, `opening`, `openedOnDevice`, `isOnDevice`, `deleteFile`, `placeOfRoutine`, `placeOrName`, `MappingStatus` |
| `crates/cobaltite-java/src/KeyedFile.java`, `CobolByteFiles.java`, `CobolWholeFiles.java` | Where a status 35 of the mapping or a routine's refusal meets an indexed file or a routine |
| `crates/cobaltite-runtime/src/configuration.rs` | Not changed: `quote`, `escape`, `mapper`, `environment` and `overridden` are read as they are |

## Data and states

- `Mapped { paths: Vec<String>, unlisted: Option<String>, pipe: bool }` is what a mapping gives before the path is chosen: one path, a list of paths with the trailing empty entry left out (`unlisted` is the name without the mapped element when that entry is not last), or a pipe command. `is_list()` is `paths.len() > 1 || unlisted.is_some()`.
- A mapping either gives a `Mapped` or ends the statement before a file is touched: `Unlocated::Refused(text)` (the text starts with `not supported: the file <name>, `), `Unlocated::Status(b"35")`, or `Unlocated::Device`. In Java the same status is `MappingStatus("35")`, a `RuntimeException` with field `status`.
- The same bytes of a name are mapped at every statement: an OPEN in any mode, DELETE FILE, a routine that opens or names a file, and SORT GIVING (`Search::searched_for`). Whether the file is made (OPEN OUTPUT, EXTEND, I-O) changes only the choice among the paths of a list (`Search`), never the mapping.

## Steps

### Object COBOL 4.1: `object_cobol_mapped`

It returns `Result<Mapped, Unlocated>`. `separator` is `/` on UNIX and `\` on Windows; a platform which is not known runs both and compares (see `micro_focus_mapped_path`).

1. A name which starts with `separator` or `-` is the name, unchanged (`Mapped::one`). A name whose first element starts with a digit is not mapped by `dd_` (step 4 gives the name unchanged).
2. **A name which starts with `$`** (2.3.5: "if the physical filename in your program starts with a dollar sign"). Only this leading `$` is special; a `$` later in the name is no part of this rule (MFN-009).
   - `bare` is the name without the first `$`. If `bare` is empty or contains `/` or `\`, refuse (MFN-027, words below).
   - `variable = bare.replace('.', "_")` (2.3: a period in the logical name is written `_` in the environment variable). Look for `dd_<variable>`, then `DD_<variable>` if it is not set. Both set to different values is refused (MFN-025, the existing words). If neither is set, look for the variable `$<variable>` (2.3.5: "search for the environment variable dd_file1 then $file1"); its variable is named `$<variable>` in messages. If `dd_`, `DD_` and `$<variable>` are all unset, and `<variable>` itself is set, refuse (MFN-026, words below). If none is set, return `Err(Unlocated::Status(*b"35"))`: "file not found" and file1 is not searched (2.3.5).
   - Check the value as the forced value (`forced_value`): it is used for one file name only. If it contains `;`, or starts with `<`, `>` or `|`, or starts with `&`, refuse (MFN-008, the sentence of 2.3.5). The value is not looked at for a list of paths, a pipe or a split index and data-name. Return `Mapped::one(value)`.
3. **The name to map**: for `ASSIGN TO EXTERNAL` with a hyphen, `key` is what follows the final hyphen (2.3.2: "only the last element of the filename following the final hyphen is significant"), `hyphen = true`; otherwise `key = name`, `hyphen = false`. (A name that starts with `$` was taken by step 2.)
4. **The first element of `key`**: `first` is what is before the first `separator`, `rest` what follows it (none if there is none). `variable = first.replace('.', "_")`. If `variable` is not empty and `first` does not start with a digit, look for `dd_<variable>` then `DD_<variable>`; both set to different paths is refused (MFN-025). If neither is set and `hyphen`, look for `$<variable>` (2.3.2: "$filename environment variables", before the filename literal), then for `<variable>` (2.3.2: "Filename literals"). If no value is found: a `hyphen` name is refused (MFN-028, the existing words); any other name gives `Mapped::one(name)` unchanged.
5. **A value found in step 4** (a normal mapping, not forced):
   - A value which starts with `<`, `>`, `|` is refused with the existing words for Object COBOL 4.1 (its page does not tell the pipe without knowing the record description; not done here).
   - A value with `;` is a list: `listed_values(name, variable, value, true)` apart by `;` on both platforms (2.3.1 example `dd_dir=/a/b;/c/d;`). The trailing empty entry is left out and remembered (`trailing`). The last parameter is `object_cobol` (Java `boolean objectCobol` in `listedValues`): when true, the refusal of an empty entry before the last says that 2.3.1 gives the current folder there and that it is not done here; when false the words are unchanged. An entry with `.lbr` is refused as a library (not done here). A value without `;` is one path.
   - Each path is the entry, with `separator` and `rest` after it when `rest` is there. With one entry and no trailing empty entry the result is `Mapped::one(path)`. Otherwise `paths` are the entries with `rest`, and `unlisted` is `rest` when the empty entry is last and `rest` is there (the name without the mapped element), else `None`.
6. After the mapping, `later_path` continues as for other versions: a list goes to `listed_path`; a single path goes to device names and then `with_cobdata`; `reserved_cobdata` asks for COBDATA on Windows before 2.3.

### The choice of a path of a list: `listed_path`

- `output_searched(MappingVersion::ObjectCobol)` is `Some(true)`: 2.3.1 says "For files opened I/O, OUTPUT, or EXTEND, if the file is not found on any part of the path, it will be created in the first directory in the search sequence". OPEN INPUT, I-O, OUTPUT and EXTEND of a list therefore look for the file in the paths in order, and a file in none is taken at the first path (made there by OPEN OUTPUT/EXTEND; OPEN INPUT then gives 35 from the file system). With SEARCHONCREATE=ON on, an OPEN OUTPUT searches too (`Search::searched`).
- The first path `present` is chosen. If none is present and `unlisted` is a file which is present, refuse: the list ends with an empty entry, as `dd_dir=/a/b;/c/d;` does, and no page tells whether it stands for the current folder (MFN-035, words below). `present` is `is_present`, which treats an unreadable file as there.
- While `COBDATA` is set: a list with DIALECT"ACU" (`subpaths`) is refused, and a list in which some path has no separator is refused (MFN-030); both words cite the pages of the version (2.3.1 and 2.3.7 of fhname for Object COBOL 4.1, with BKFHFHNAMES009 and HRENRHENVV01). A list whose paths all have a separator is chosen as above and COBDATA is not applied to it: `later_path` returns the chosen path before `with_cobdata`. COBDATA's separators stay `;` on Windows and `:` on UNIX as `with_cobdata` has them; 2.3.7 prints `set COBDATA=; directory ; directory ...` and is not followed on UNIX here (open, below).

### COBOL 3.2: `cobol32_path`

- **A name which starts with `$`**: `bare` is the name without the `$`. `bare` empty or containing `/` is refused with the existing words (MFN-027). `variable = bare.replace('.', "_")`. Look `dd_<variable>` / `DD_<variable>` (both different is refused); if neither, look `$<variable>`; if that is set, it is the mapping, `which = "$<variable>"`; if neither and `<variable>` itself is set, refuse (MFN-026, words below); if none, `Unlocated::Status(*b"35")`. The paths of the value are made by `cobol32_paths` (apart by `:`): more than one path, a pipe (`<`, `>`, `|`) or `&` at the start of the value is refused with the sentence of p. 51 ("supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to split index and data-names"); `%NLS%`, a backslash before `&`, `<`, `>` or `|`, and an empty entry are handled by `cobol32_paths` as before. The single path goes to `cobol32_located` (device names, then COBDATA as before).
- **A name with final hyphen in `ASSIGN TO EXTERNAL`**: dd_/DD_ first, then the variable `$<variable>` (2.3.2 search order, p. 51: "$filename environment variables" before "file-name literals"), then `<variable>`. A value of `$<variable>` is a normal 3.2 value: its `:` list is searched as other dotted paths (p. 51 lists multiple paths for environment variables), COBDATA beside a list is refused as before. A hyphenated name which nothing maps is refused as before (MFN-028).
- Other names, `%NLS%`, `&` and pipes in ordinary values, COBDATA, the `setenv` check and the UNIX-only refusal are unchanged.

### Level 10 alone: `level10_path`

Both procedures are run. A status 35 on both sides is the same result and is returned as status 35, with no file touched. A `$file1` which both map to the same path runs. Where the two differ (for example a `:` list in 3.2 and one path `a:b` in 4.1, or a difference in the value of `$Z`) the existing refusal asks for the product (`MF:COBOL-3.2` or `MF:OC-4.1`).

### Java: the same rules and a status 35

- `objectCobolMapped(name, separator)` returns `Mapped` and follows the steps above: the leading-`$` branch with `forcedValue`, the hyphen branch with `dd_`, `DD_`, `$<variable>`, `<variable>`, and the normal branch with `mappingValue` (a pipe refusal as before) or `listedValues` (apart by `;`, with the Object COBOL 4.1 words for an empty entry before the last). It appends `separator` and `asGiven(rest)` to each path and sets `unlisted` as above.
- `outputSearched(ObjectCobol)` is `Boolean.TRUE`; `listedPath` chooses as Rust does and words its COBDATA and empty-last-entry refusals with the 2.3.1/2.3.7 pages when `mappingVersion == ObjectCobol`.
- **Status 35 is `CobolFile.MappingStatus`, a `RuntimeException` with `final String status`.** It is thrown where `objectCobolMapped` returns status 35, and nowhere else. A `Mapped` carries no status and `path()` still returns a `Path`; an exception is caught at the places that give a status or a refusal:
  - `CobolFile.opening(OpenMode, Runnable)`: around `openedOnDevice` and `refuseOpen`/`open.run`, catch `MappingStatus` -> `done("opening", e.status)`. This is where a file whose mapping gives status 35 is stopped before any device or file is opened (and before `open.run` makes a file).
  - `CobolFile.open(boolean, boolean, Opener)`: catch `MappingStatus` -> `result = e.status` (beside `NotAllocated` -> 98).
  - `KeyedFile.load(Mode)`: catch `MappingStatus` -> `return e.status`; `KeyedFile.open(Mode)` then calls `done("opening", result)` with no file made.
  - `CobolFile.deleteFile`: catch `MappingStatus` from `isOnDevice` or `deleted` -> `done("deleting", e.status)`; nothing is deleted. (It is a `RuntimeException` because `deleted` and `refuseOpen` catch `IOException` and would otherwise turn it into 30 or ignore it.)
  - `CobolFile.placeOrName` (messages): catch `MappingStatus` as `NotAllocated` -> the assigned name.
  - `CobolFile.placeOfRoutine` lets it out; its two callers, `CobolByteFiles.open` and `CobolWholeFiles.file`, catch it and throw the refusal `of a name which the mapping of file names gives no place, which is no file` with the routine's name and page, as `Located::Not` gives it in Rust. A device or command stays `null` and its refusal `of a device or a command, which is no file`.
- COBOL 3.2 in Java is refused at translation as before; no code of `cobol32_path` is mirrored.

## Decisions

- **`$` in Object COBOL 4.1 is 2.3.5 of its fhname, and COBOL 3.2 p. 51 has the same words.** Both search `dd_file1` then `$file1`; without either the result is status 35 and `file1` is not searched. The tests of 2.3.5 are the same for a list, a pipe or a split index.
- **Only a leading `$` of the name is special.** `x/$y` has its first element `x` mapped as always and `$y` stays; `x$y` is one first element whose variable is `x$y`.
- **`$file1` with only `file1` set stays refused** (MFN-026): the pages say the system does not search for `file1`, while HHFLCHNAME06 and mgfile look for it. **`$` alone and `$dir/file1` stay refused** (MFN-027): 2.3.5 tells of `$` before a file name only. Both are points of the policy for a later change; now they are plain refusals with words that give both readings, and no point code.
- **A `;` list in a normal `dd_` value is taken** through `listed_values` (2.3.1), also for `ASSIGN TO EXTERNAL`. A value of a forced `$` name with `;`, a pipe or `&` is refused with the sentence of 2.3.5.
- **`OPEN OUTPUT` of a list in Object COBOL 4.1 searches the paths first** (`output_searched` is `Some(true)`), as 2.3.1 says, and makes the file in the first path when it is in none.
- **COBDATA beside a list**: the paths of a list with a separator stand, COBDATA is not applied to them; a bare path in the list is refused with the pages of Object COBOL 4.1 named too. `with_cobdata` is unchanged; its `:` on UNIX against 2.3.7's `set COBDATA=;` is recorded open in the evidence and not changed here.
- **Split index (`&`) stays not done**: 2.3.4 gives `&` at the start of a value and 2.3.5 says forcing `$` is not supported to split index and data-names; no syntax for it is on the page beyond that. It is recorded open in the evidence; a forced `$` name with `&` is refused, and `&` in an ordinary value is unchanged.
- **A period in the element is `_` in `dd_`, `$` and plain variable names** (2.3: "you must replace the "." with the underscore character"). `$` and plain variables use the same replaced name as `dd_`.
- **A value which is empty maps nothing**: `found` drops empty values, so `dd_file1=""` is as unset; a `$` name then gives status 35.
- **Java 3.2 is refused at translation** (its mapping is not in `CobolFile.java`); the 3.2 rules of this change are run and compiled only.

## Refusals

All are at the OPEN, DELETE FILE or routine call, before a file or device is opened and before a file is made. `not supported: the file <name>, ` precedes each `why` below.

| Case | Where | Words (placeholders in `<>`) | Rows |
| --- | --- | --- | --- |
| 4.1 forced `$` value with `;`, `<`, `>`, `|` or `&` | `forced_value` (Rust, Java) | `whose environment variable <which> is <value>: forcing the mapping with $ "is supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to split index and data-names" (2.3.5 of fhname, Object COBOL 4.1)` | MFN-008 |
| 3.2 forced `$` value with a pipe or `&` | `cobol32_path` | `with $, as <which> is <value>: forcing the mapping "is supported only when mapping is to a file-name. It is not supported to a directory path list, pipes or to split index and data-names" (ch 11, p. 51 of the System Reference Vol 1 of COBOL 3.2, B2433-90044)` | MFN-008 (3.2 side) |
| 3.2 forced `$` value with `:` list | `cobol32_path` (existing words) | `with $, as <which> has several paths, <value>: forcing the mapping "is supported only when mapping is to a file-name. It is not supported to a directory path list" (...)` | MFN-008 (3.2 side) |
| `$file1` with only `file1` set, 4.1 | `object_cobol_mapped` | `with $, as <variable> is set: 2.3.5 of fhname (Object COBOL 4.1) searches for the environment variable dd_<variable> then "$<variable>" and does not search for <variable>, while later pages look for <variable> (HHFLCHNAME06, mgfile)` | MFN-026 |
| the same, 3.2 | `cobol32_path` | `with $, as <variable> is set: the page searches for the environment variable dd_<variable> then "$<variable>" and does not search for <variable> (ch 11, p. 51 of the System Reference Vol 1 of COBOL 3.2, B2433-90044), while later pages look for <variable> (HHFLCHNAME06, mgfile)` | MFN-026 |
| `$` alone or `$dir/file1`, 4.1 | `object_cobol_mapped` | `with $ before what is no one file name: 2.3.5 of fhname (Object COBOL 4.1) tells of $ before a file name, as "$file1", which 2.3 takes as one element, and no page tells what $ before a separator or alone does` | MFN-027 |
| the same, 3.2 | `cobol32_path` (existing words) | `with $ before what is no file-name: the page tells of $ only before one, as "$file1" (ch 11, p. 51 ...)` | MFN-027 |
| list while COBDATA is set, bare path | `listed_path` / `listedPath` | `whose environment variable has several paths, <paths>, of which <bare> has no separator, while COBDATA is set: the pages do not tell whether COBDATA applies to the paths of a list (<pages>)`; `<pages>` is `2.3.1, 2.3.7 of fhname (Object COBOL 4.1); BKFHFHNAMES009, HRENRHENVV01` for 4.1, else `BKFHFHNAMES009, HRENRHENVV01` | MFN-030 |
| list while COBDATA is set, DIALECT"ACU" | there | the same with `... and the program is compiled with DIALECT"ACU", which looks for a sub-path in the locations of COBDATA too: ...` | MFN-030, 031 |
| list ends with an empty entry and the file is at the name without the element | `listed_path` / `listedPath` | 4.1: `which is in none of the paths <paths>, but is <unlisted>: the list ends with an empty entry, as "dd_dir=/a/b;/c/d;" does, and the page does not tell whether it stands for the current directory (2.3.1 of fhname, Object COBOL 4.1; BKFHFHNAMES009)`; others unchanged with `(BKFHFHNAMES009)` | MFN-035 |
| list with an empty entry before the last, 4.1 | `listed_values` / `listedValues` | `whose environment variable for <element> has several paths, <v>, with an empty one before the last: Object COBOL 4.1 gives the current folder there (2.3.1 of fhname), which is not done here` | MFN-014 (still not done) |
| list with a `.lbr` entry | `listed_values` / `listedValues` | the existing words with BKFHFHNAMES010 and `which is not done here` | none: limit |
| normal value starting `<`, `>`, `|` | `mapping_value` (Rust, Java) | the existing words (not done here for Object COBOL 4.1) | none: limit |
| `dd_` and `DD_` both set differently; EXTERNAL hyphen nothing maps; 3.2 `%NLS%`, ordinary `&` and pipes; COBDATA as before | unchanged | the existing words | MFN-025, MFN-028 |
| routine with a name whose mapping gives status 35 | `placeOfRoutine` callers | `not supported: CALL <routine> of a name which the mapping of file names gives no place, which is no file (<page>)` | MFN-007 (routine) |

## Rows, tests and documents

| Row | Result | Tests |
| --- | --- | --- |
| MFN-006 | `$file1` with `dd_file1` | `mapping_by_version`, `mapping_of_cobol_3_2_bb243390044_15145_51` (runtime); `mapped_by_cobol_3_2_bb243390044_15145_51` (interp); `path_lists_bkfhfhnames009`, `external_names_of_object_cobol_4_1` (Java); `files_as_the_guide_tells` (run, compiled, Java) |
| MFN-007 | `$file1` without a variable: status 35, no file made, INPUT/I-O/OUTPUT, DELETE FILE, routine, indexed file | the same run tests with mode INPUT, I-O, OUTPUT, `DELETE FILE`, `CALL "CBL_OPEN_FILE"`; `external_names_of_object_cobol_4_1`; `files_as_the_guide_tells` (run, compiled, Java) |
| MFN-008 | `$file1` value with `;`, pipe or `&`: refused with the 2.3.5 sentence | `mapping_by_version`, `mapping_of_cobol_3_2_bb243390044_15145_51`; `refused_by_cobol_3_2_bb243390044_15145_51`; `external_names_of_object_cobol_4_1`; `files_as_the_guide_tells` |
| MFN-009 | `x/$y` with and without `dd_x`; `x$y` | `mapping_by_version`; `mapped_by_cobol_3_2_bb243390044_15145_51`; `external_names_of_object_cobol_4_1`; compiled read |
| MFN-010 | `$file1` with `$file1` set, `dd_file1` first; 3.2 and 4.1; level 10 | `mapping_by_version`, `mapping_of_cobol_3_2_bb243390044_15145_51`; `mapped_by_cobol_3_2_bb243390044_15145_51`; `external_names_of_object_cobol_4_1`; `files_as_the_guide_tells` (4.1 run, compiled, Java; 3.2 run, compiled read, Java refused at translation by `filename_mapping_of_cobol_3_2_is_not_translated_bb243390044_15145_51`) |
| MFN-011 | EXTERNAL `UT-Z` with `$Z`, `$Z` before `Z`, `dd_Z` before `$Z`; 3.2 and 4.1; level 10 | the same tests |
| MFN-012 | `dir/f` with `dd_dir=/a;/b;`: first path where the file is, else the first; COBDATA ignored for absolute paths | `mapping_of_cobol_3_2_bb243390044_15145_51`; `mapped_by_cobol_3_2_bb243390044_15145_51` (4.1 run with lists); `path_lists_bkfhfhnames009`; `files_as_the_guide_tells` |
| MFN-013 | OPEN INPUT/I-O/OUTPUT/EXTEND of a list in 4.1: file in `/b` found, else made in `/a` | `mapping_of_cobol_3_2_bb243390044_15145_51` (Search not searched, present); `mapped_by_cobol_3_2_bb243390044_15145_51` (runs INPUT, I-O, OUTPUT, EXTEND, checks files); `path_lists_bkfhfhnames009`; `files_as_the_guide_tells` |

- The runtime unit tests are in `crates/cobaltite-runtime/src/files.rs` (`mapping_by_version` and `mapping_of_cobol_3_2_bb243390044_15145_51`, with Object COBOL 4.1 assertions in both, the `on` helper of the second for lists and `Search`). The interpreter tests are in `crates/cobaltite-interp/tests/micro_focus_3_2_files.rs`. Java tests are in `crates/cobaltite-java/tests/micro_focus.rs` (`path_lists_bkfhfhnames009` gets `MF:OC-4.1` in its loop; `external_names_of_object_cobol_4_1` gets the `$`, list, status 35, DELETE, routine and refusal comparisons; both use `check_groups_by` or compare the interpreter's failure text).
- The guide gains a section "Names of files in Micro Focus" at the end of `docs/using/files.md`, and the same in `docs/zh/using/files.md` and `docs/ja/using/files.md`: `$file1` with `dd_file1` then `$file1`, status 35 when neither is set, no file made; only a leading `$`; `$file1` with only `file1`, `$` alone and `$dir/file1`, a `$` value with `;`, a pipe or `&`, a bare path in a list beside COBDATA, and a list ending with `;` at the name without the element are refused with their words; lists with `;` and OPEN INPUT/I-O/OUTPUT/EXTEND and creation in the first path; EXTERNAL `$Z`; Java 3.2 refused at translation; what ran before still runs. It also tells that with both `$Z` and `Z` set to different files for `ASSIGN TO EXTERNAL UT-Z`, `$Z` is now used (2.3.2: "$filename environment variables" before filename literals), where `Z` was used before; a program with only `Z` set is unchanged. It has a COBOL example (one `$` file, one list file in the second path, one list file made in the first, one `$` file with status 35, one EXTERNAL `$Z`) and the shell commands with their environment variables. `apps/cobaltite-cli/tests/file_cases.rs::files_as_the_guide_tells` runs the example in run, compiled and Java (a helper beside `in_the_ways` which sets the variables of the environment), checks the output and the files (with `$Z` and `Z` set to different files it reads the file of `$Z`), and runs each quoted refusal message in a program and compares it.
- `docs/dialects/compatibility/execution.md` and its zh and ja copies: the Object COBOL 4.1 bullets lose "refused: `$`, of which the page tells nothing" and gain `$` (2.3.5), lists (2.3.1), `$filename` of EXTERNAL (2.3.2) and the remaining refusals; the COBOL 3.2 bullets gain `$file1` mapping, EXTERNAL `$Z` and lose those of their refusals; tests named as above. The version tables of `docs/dialects/compatibility/README.md` need no cell: the manuals named there are the same and execution.md holds the behaviour.
- Evidence: the `#mf-file-name-points` section is at the end of `docs/evidence/micro-focus.md`, with the quotes of p. 51 for COBOL 3.2, 2.3.2, 2.3.5 and 2.3.1 for Object COBOL 4.1, the open question of `&`, the `;` of COBDATA on UNIX, and the reading difference of `file1` with `$file1`.

## Known limits

- Rows MFN-006 to MFN-013 are done. The other rows with `defect` (`MFN-005`, `MFN-014` to `MFN-023`, `MFN-033`, `MFN-034`, `MFN-045` to `MFN-047`) are not done yet; `MFN-014` and the points stay refused as before (its words for Object COBOL 4.1 now name 2.3.1 instead of saying no page tells). The points of the table under "Refusals" are plain refusals until the policy decides them; no `UFI` code is added by these rules.
- **Programs which ran before still run**: none of the refused programs of MFN-006 to MFN-013 ran before; the change accepts more names. One result changes for a program which runs today: with both `$Z` and `Z` set to different files, `ASSIGN TO EXTERNAL UT-Z` opens `$Z` (2.3.2) where it opened `Z`; the guide says so. Programs which run today and change, `/dir/f` (MFN-018) and the COBDATA point (MFN-031), are not done here.
- Not yet, though the pages tell it: `%NLS%`, separate folders for index and data (`&`), libraries in a list, Fileshare servers (`$$`), pipes of Object COBOL 4.1 in a value, and COBOL 3.2 in Java.
- Open, not guessed: how `&` combines with a path list in Object COBOL 4.1 (2.3.4 against 2.3.5); whether COBDATA's locations on UNIX are apart by `;` as 2.3.7 prints or by `:` as HRENRHENVV01 says (the runtime keeps `:`); and whether a `$file1` with only `file1` set should open `file1` (the pages say not searched, later versions search it).
- A variable whose name has a hyphen inside is called illegal by the pages of `COBDATA`; what a system does which allows it is not in the table.
