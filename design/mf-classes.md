# Classes of Micro Focus

Data which a class gets from another one, the files of objects, the initialization of a class, and the names of properties. What a user sees: [the guide on WITH DATA](../docs/using/with-data.md), [that on the `PROCEDURE DIVISION` of a class](../docs/using/class-initialization.md) and [the compatibility page](../docs/dialects/compatibility/oo-micro-focus.md). Cases: [cases/mf-classes.tsv](cases/mf-classes.tsv). The flow of data in classes is in [dataflow.md](dataflow.md).

## Purpose and limits

- `INHERITS ... WITH DATA` and `EXTEND ... WITH DATA` (HRLHLHOOXT02, HRLHLHOOXT03): run, compiled programs, Java, check, lint, layout and graph.
- The class initialization code, the `PROCEDURE DIVISION` of a class (11.4.2 of opclap in Server Express 2.0): run, compiled programs, Java, check, lint and graph.
- `PROPERTY-VALUE` in `GETTER` and `SETTER` (GUID-DC9A6B61, GUID-3148BD21): check and lint. Managed COBOL is not executed.
- A `PROCEDURE DIVISION` of an accessor's own, which no page draws, is read; it ends at the next `GETTER` or `SETTER` (MFC-030).

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-semantics/src/inherited.rs` | `inherit_data` copies the entries of the other class into the tree, before it is analysed; `inherit_data_to_check` is for what looks at one source |
| `crates/cobaltite-semantics/src/class_body.rs` | `move_initialization` puts the `PROCEDURE DIVISION` of a class into the class object, as the unit `classInitialization`, if it uses `SELF`, `SUPER` or data of that; in a class body without `CLASS-OBJECT` (format 2 of 17.4) also if the class has `LOCAL-STORAGE`, which goes with it; `why_not_used` has the message for a class with a section which only its own unit can use |
| `crates/cobaltite-ir/src/objects.rs` | `method_unit` makes that unit a method with the hidden name `CLASS_INITIALIZATION`, which no message finds; `class_initialization` gives the program to run for a class |
| `initialize` in the `objects.rs` of `cobaltite-interp`, `cobaltite-native` and `cobaltite-java` | Runs it once, with the class object of that class as `SELF` |
| `crates/cobaltite-semantics/src/with_data.rs` | Looks for the other class in the sources given and in the project |
| `apps/cobaltite-cli/src/run.rs` | `has_data_of_classes`: `inherit_data` with the sources before, and its message; for `run`, `compile` and `java` |
| `apps/cobaltite-cli/src/refusals.rs` | `check --for`: reads the files on threads, and one after the other if a class needs a source before it |
| `crates/cobaltite-java/src/objects.rs` | `inherit_fields`: the copied items are the fields of the class which is extended |
| `crates/cobaltite-semantics/src/resolve.rs` | `PROPERTY-VALUE` as a built-in name |

## Steps

1. Every source is read.
2. In the order given, each gets the data of the classes before it and is then analysed. A class analysed without the data has names which are not defined.
3. The first source starts the run. The order of the others matters only for `WITH DATA`.

## Decisions

- **One function for the commands which execute or translate**, so that they take the same class and refuse with the same text.
- **The class initialization code is a unit of the class object**, where it uses the class object, so `SELF` and the graph take it as a class method. Otherwise it stays the code of the class, with all that this can do. `EXIT PROGRAM` ends it, not `EXIT METHOD`.
- **Its names are first those of the class**, then those of the class object (`scopes` of `resolve.rs`), as the statements are of the class and the class object is nested in it (2.2.3 of lrclan and 11.4 of opclap, Server Express 2.0). It uses an SD and `LINAGE-COUNTER` of the class like its own (`sorting.rs` and `files.rs` of `cobaltite-ir`).
- **It sets the data of its own class object only.** Each class object has its own copy (11.4.1), and a subclass which wants another value than its `VALUE` sets it itself, as picx32.cbl of Personal COBOL 1.1 does.
- **`PROPERTY-VALUE` only in an accessor.** Only managed COBOL reserves the word (column MGD of HRLHLHARES01U005), so native programs can have an item of that name, which goes first.

- **An item which a header describes with `AS` is a record of the linkage section** (`described.rs` of cobaltite-semantics), as the `AS` phrase stands in place of that record (HRLHLHDPF602). So `check`, `uses` and the graph take it as any parameter (MFC-012, 013).

## Files of objects

Whose a file is which the `OBJECT` or `CLASS-OBJECT` paragraph describes. Cases: FILES-1530 to FILES-1565 of [files.tsv](cases/files.tsv), MFC-048 to MFC-056 of [mf-classes.tsv](cases/mf-classes.tsv). A file of the class body, of a method or of a program belongs to that unit, as [files.md](files.md) tells.

### What the pages say

| Question | Answer |
| --- | --- |
| Whose is the file connector? | "Each factory or instance object of each of these subclasses has its own file connector unless the EXTERNAL clause is specified for the file in the original class" (`opclap` of Server Express 4.0 SP2, "Files in OO Programs") |
| Its state at first | Initialized and not open, right after the object is made (HRLHLHCPRO01U962, HRLHLHCPRO01U955 (ED 2.1 en)) |
| Two objects with the same file on disk | Two connectors of one run: the rules of [files-between-runs.md](files-between-runs.md) for two descriptions of one path count ("dynamic filename assignment or file sharing", `opclap` of Server Express 4.0 SP2) |
| An open file when `"finalize"` destroys the object | It is closed. No page of Micro Focus tells it; ISO/IEC FCD 1989:2001, 9.1.4, has an implicit `CLOSE` "for file connectors in an object when the object is deleted" ([evidence](../docs/evidence/README.md#mf-finalize-open-file)) |
| An open file when the object is copied | No page tells: the point `UOO134` |

### The connectors

A connector belongs to a program, except that of an internal file of an `OBJECT` or `CLASS-OBJECT` paragraph: each object has one for each paragraph of its hierarchy, where it has its data. They are made with the data and not at the first `OPEN`, so the three functions which make an object make them: that for `"new"`, that for a class object and the shallow copy. An `EXTERNAL` file has one connector in the run, whoever describes it.

| Way | Where the connectors are | How a statement finds its own |
| --- | --- | --- |
| run | `Instance::files` of `interp/src/objects.rs`: for each paragraph (its program) the places in `Machine::files`, in the order of `Program::files`; `connector` makes them, and finds an `EXTERNAL` one | `home_at` of `interp/src/files.rs`, which all statements ask: where `is_object_data(program)` holds it takes them from `current.object`, as `area_of` takes the data; else from `loaded`, as for a program |
| compiled | `Instance::files` of `native/src/objects.rs`: pairs of the number in the metadata and the number of the object's own connector. For each internal file a fresh connector is added to `Ctx::files`, and at the same place a copy of its `FileMeta` to `meta.files`, so that every loop over both (the end of the run, a failure, `COMMIT`) has it | `cbl_object_file(ctx, unit, file) -> u32` gives the number for the current object (`objects.current.last()`), as `cbl_object_data` gives the data. The number in the metadata is only the pattern of the others; no statement uses it |
| Java | a field of the class of the paragraph, so each `Cobol.Objects.Part` has its own already | the method is of the object of its data |

- **One function in `emit.rs` gives the number of a file**, `file_number(file) -> Option<String>`: the constant, or the value of a call of `cbl_object_file` if the program which describes the file (`File::outer`) is a `Unit::Object` or `Unit::Factory` and the file is not `EXTERNAL`. `file_index`, `file_areas`, the arm of `Operation::Write` and `check_hostfd` of `emit/undefined.rs` ask it; these four are all which read `self.files` for a statement. The call stands in each operation, before the calls which use its value, and its value is not kept for the next operation: an `INVOKE` between two statements changes the current object and puts it back.
- **An `EXTERNAL` file of a paragraph in a compiled program**: the runtime calls `load` for a program and for a method, not for the paragraph, so `external_files` and `external_shares` of the paragraph are never looked at, and its `SHARING` and `LOCK MODE` are lost (FILES-1541). The part of `load` over these two lists becomes a function of its own, `load_external_files(id)`, which `load` calls, and `data_of` once for each paragraph (`loaded[id]` tells whether it was). Not all of `load`: its `held` would give the paragraph to a CICS level, whose end replaces the files of `own_files`.
- **`WITH DATA`**: a class which inherits so shares the place of the data, not the names of the files, which its methods cannot name (MFC-052). Its object has the connectors of each paragraph, by the paragraph and not by the place of the data.
- **`SELF`, `SUPER`, a delegate, a callback, a `PERFORM` and the class initialization code** need nothing: the frame of the method has the object.
- **`SORT` and `MERGE`**: a method cannot name an `SD` of the paragraph ("SW, which belongs to another program", FILES-1557), so `sorting.rs:61` and `cbl_sort_begin`, which look for another sort of the same program, never meet one. A file of the object after `USING` or `GIVING` is found as in every statement (FILES-1556).
- `CANCEL` closes no file of an object, as it names a program (FILES-1563). `CHAIN`, which cancels all programs and forgets all objects, closes them (`close_files_of_objects` in run; compiled `chain_cancel_all`, for which `loaded` of the paragraph is set where an object is made); else the program which follows would find them open (FILES-1553).

### The end of an object

`"finalize"` of Base closes the internal files of the object which are open, then marks the object as gone, then forgets its dependents. It does so in run, compiled programs and Java.

- **One function ends an object of a class written in COBOL**, `destroy(object)`, in `interp/src/objects.rs` and in `native/src/objects.rs`. Two places call it: the arm `"finalize"` of `of_library`, and `go_on_finalizing` (`interp/src/objects.rs`, `native/src/objects/finalizing.rs`), which sends `"finalize"` to the elements of a collection for `"removeFirstandFinalize"`, `"removeLastandFinalize"` and `"deepFinalizeWithDepth"` and does that of Base itself where the class has none of its own (FILES-1565). Java has one place: `finalizeEach` goes through the arm `"finalize"` of `library`.

- It closes as `CANCEL` does (HRLHLHPDF805 (ED 2.1 en)): no `USE` procedure, no `FILE STATUS`, the locks are given back, and a file which cannot be written ends the run with the words of `CANCEL`. The bodies of `close_files` in `interp/src/files.rs` and `native/src/programs.rs` become functions which get the connectors; the rule `cancel_closes_externals` stays with `CANCEL`.
- A method `"finalize"` of the class which calls that of `SUPER` and then closes the file gets 42 (FILES-1546).
- An `EXTERNAL` file stays open: it belongs to the run unit and not to the object (`opclap` of Server Express 4.0 SP2; FILES-1547).
- `Make::finalize` and the arm "finalize" of Callback and entryCallback (`to_callback` in `interp/src/objects.rs`, `native/src/objects/callbacks.rs`), which sets `is_gone` itself, and `destroy` in Java are for objects of the class library, which have no files.
- In Java `Cobol.Objects.Part` gets `closeOwnFiles()`, empty, and `decideCopy()`, false: whether a file is open, for which `UOO134` was decided with `CobolFile.decided` then. The class of an `OBJECT` paragraph with internal files overrides both, as only instances get "finalize" and "copy"; the class of a subclass `WITH DATA`, which extends the other one, calls `super` first. `Cobol.java` does not name `CobolFile`, as it is used without it.

### A copy of an object

`"copy"` and `"basicCopy"` of Base and `"deepCopy"` of a collection make a shallow copy (clbase03, clbase0d of Server Express 4.0 SP2) in one function for each way: `shallow_copy` of `interp/src/objects.rs` and of `native/src/objects.rs`, `shallowCopy` of `Cobol.java`. That function asks first whether an internal file of the object is open.

- **None is open**: the copy has connectors of its own, as at first (FILES-1550). An `EXTERNAL` file does not count (FILES-1551).
- **One is open**: the point `UOO134`, `unspecified.objects.copy-with-open-file`, class `unknown`, scope `MF`, refused by default. `unguaranteed` gives the copy the file closed (FILES-1549). The words:

  `not supported: a copy of an object whose file G is open, as no page tells whether the copy has it open too: close G before the object is copied`

  Searched: clbase03, clbase0d, `opclap`, HRLHLHCPRO01U962, HRLHLHCPRO01U955, and `base.cbl` of Personal COBOL 1.1, and the web ([evidence](../docs/evidence/README.md#mf-copy-of-object-with-open-file)).

### What is refused before anything runs

| What | Where | Words |
| --- | --- | --- |
| IBM: a `FILE SECTION` in the `OBJECT` or `FACTORY` paragraph (FILES-1559) | `file_section_of_paragraph` in `ir/src/objects.rs`, called behind the unit in `lower.rs` beside `object_working_storage`, at the node `fileSection` | `the OBJECT paragraph has no FILE SECTION, only a program and a method have one (Enterprise COBOL 6.4 Language Reference, p. 162): describe the file in the method`; `FACTORY` for the other. The format is the same from 3.1 to 6.5 |
| Micro Focus: the same in an `OBJECT` or `CLASS-OBJECT` paragraph of a class extension (FILES-1561) | the same function, if the class of the paragraph has `EXTEND` | `the OBJECT paragraph of the class extension X2 has no FILE SECTION: "the only other sections that may be specified in the Data Division of a Class Extension are the Working-Storage Section and the Linkage Section" (17.3 of lrooxt in Object COBOL 4.1): describe the file in the class which it extends, with the methods which use it` |
| Micro Focus, run and compiled: `INHERITS … WITH DATA` or `EXTEND … WITH DATA`, where the paragraph of the other class has data and the one or the other paragraph of the same kind has a file with its record area there (MFC-048, 049, 053, 054) | `check_classes` of `ir/src/objects.rs`, at the class which inherits, in a list of its own, `ClassFaults::not_in_java`: `lowered_together` of `run.rs` tells it, `cobaltite-java` does not | `not supported: WITH DATA of K with C, whose OBJECT paragraph describes the file G: the record area of G is before the data which K gets, so the two classes would not find them at the same place; describe G as EXTERNAL, or in the body of the class C`. Where the class which inherits has the file: `… WITH DATA of K with C, as the OBJECT paragraph of K describes the file H: the record area of H is before the data which K gets, …; describe H as EXTERNAL, or in the body of the class K`. With a file in both the one of C is named. |

- The third is "not yet". The record areas of a paragraph stand before its data, and `inherit_data` copies the data alone, so the data of the two classes are shifted by the record area of either. Two record areas of one length would take the same bytes. A `run` and a compiled program show wrong values today, with exit code 0; where the data of the subclass are shorter, the run stops with "is larger than the copy". An `EXTERNAL` record is not among the data (MFC-050). The condition for a file is `File::outer` none and `record.area` is `Area::Own`; a `LINAGE-COUNTER` is there only with it, as `LINAGE` of an `EXTERNAL` file is refused; that for the data is that the memory of the paragraph of the other class is not empty: a class whose paragraph has methods alone gives no data, and a subclass of it with a file runs (MFC-055).
- In Java each class has fields of its own, so nothing is shifted. It refuses inherited data by a rule of its own, "a group, table or redefinition which a class inherits WITH DATA".
- `check --for run`, `compile` and `java` tell these as the commands do, as they lower the sources too. `check` and `lint` alone tell nothing, and nothing of the points of a run.
- The graph has one `FileDescription` for the paragraph, not one for each object, as it has one `DataItem` for the data. Statements of all methods lead to it.

### What changes for existing programs

| Program | Before | Now |
| --- | --- | --- |
| `run`: any statement for a file of such a paragraph | the interpreter ended with a panic, 101 | it runs |
| Compiled: two objects, or two class objects, use the file at the same time | the second `OPEN` got 41 and its records went into the file of the first | each has its file; with the same name on disk the second `OPEN OUTPUT` gets 9A |
| Compiled: a file opened in one object and used in another by accident | the file was shared | 48, 47 or 42 in the other object: describe it as `EXTERNAL` or in `CLASS-OBJECT` |
| Compiled and Java: `"finalize"` of an object with an open file | it stayed open to the end of the run | it is closed |
| Compiled and Java: a copy of an object with an open file | compiled: the copy used the file of the first; Java: it had it closed | refused, `UOO134` |
| IBM, a file in the `FACTORY` paragraph, or one in `OBJECT` which nothing uses | it ran | refused, at the `FILE SECTION`: describe the file in the method |
| IBM, a file in `OBJECT` which a method uses | panic | refused |
| Micro Focus, a file in a paragraph of a class extension | `run` panicked and a compiled program stopped at its first use; Java ran | refused, at the `FILE SECTION`: describe the file in the class which it extends |
| `WITH DATA` where one of the two classes has a file in the paragraph | wrong values, or the run stopped; right where only one of the two classes used its data, and where both have a file and the record areas have one length | refused in run and compiled programs |

## Refusals

- `AS` in the header of a program or method: `run`, `compile` and `java` refuse it for each item, as only managed COBOL has it (MFC-016). `check` does not tell it. An item which is in the linkage section too is one item, with the description there where the two differ (MFC-022).
- `OPERATOR-ID`: the three refuse it at the operator, naming its symbol, also in a class for native code (MFC-019, 020, 023). In the analysis it is a unit in its class, as a method is, with an id of its own in the graph (MFC-017, 018, 021).

- At the source of the class: the other class is not before it, its data is private, or it is not in `CLASS-CONTROL` (`run.program.inherited-data`; `check.objects.inherited-data` in check).
- Java: a group, table or redefinition which a class gets by `WITH DATA`, as a Java field of the other class has no storage which both see.

## Known limits

- A method of a subclass cannot name a file which its superclass describes, though subclasses "inherit the file specification" (`opclap` of Server Express 4.0 SP2); not yet (MFC-052). `WITH DATA` of a class with a file is refused for the same lack (MFC-048).
- A class without a class object, or with a `REPORT`, `SCREEN` or `COMMUNICATION SECTION`, keeps its `PROCEDURE DIVISION` as a unit of its own: `SELF` and the data of the class object are refused there, not yet (MFC-042).
- `PROPERTY-ID` and `INDEXER-ID` do not run yet, as managed COBOL does not.
- An array which a header describes (`OCCURS`, `PARAMS`) is known by its name alone, so `uses` and the graph do not tell where it is used (MFC-014).
