# Classes of Micro Focus

Data which a class gets from another one, and the names of properties. What a user sees: [the guide on WITH DATA](../docs/using/with-data.md) and [the compatibility page](../docs/dialects/compatibility/oo-micro-focus.md). Cases: [cases/mf-classes.tsv](cases/mf-classes.tsv). The flow of data in classes is in [dataflow.md](dataflow.md).

## Purpose and limits

- `INHERITS ... WITH DATA` and `EXTEND ... WITH DATA` (HRLHLHOOXT02, HRLHLHOOXT03): run, compiled programs, Java, check, lint, layout and graph.
- `PROPERTY-VALUE` in `GETTER` and `SETTER` (GUID-DC9A6B61, GUID-3148BD21): check and lint. Managed COBOL is not executed.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-semantics/src/inherited.rs` | `inherit_data` copies the entries of the other class into the tree, before it is analysed; `inherit_data_to_check` is for what looks at one source |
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
- **`PROPERTY-VALUE` only in an accessor.** Only managed COBOL reserves the word (column MGD of HRLHLHARES01U005), so native programs can have an item of that name, which goes first.

- **An item which a header describes with `AS` is a record of the linkage section** (`described.rs` of cobaltite-semantics), as the `AS` phrase stands in place of that record (HRLHLHDPF602). So `check`, `uses` and the graph take it as any parameter (MFC-012, 013).

## Refusals

- `AS` in the header of a program or method: `run`, `compile` and `java` refuse it for each item, as only managed COBOL has it (MFC-016). `check` does not tell it. An item which is in the linkage section too is one item, with the description there where the two differ (MFC-022).
- `OPERATOR-ID`: the three refuse it at the operator, naming its symbol, also in a class for native code (MFC-019, 020, 023). In the analysis it is a unit in its class, as a method is, with an id of its own in the graph (MFC-017, 018, 021).

- At the source of the class: the other class is not before it, its data is private, or it is not in `CLASS-CONTROL` (`run.program.inherited-data`; `check.objects.inherited-data` in check).
- Java: a group, table or redefinition which a class gets by `WITH DATA`, as a Java field of the other class has no storage which both see.

## Known limits

- `PROPERTY-ID` and `INDEXER-ID` do not run yet, as managed COBOL does not.
- An array which a header describes (`OCCURS`, `PARAMS`) is known by its name alone, so `uses` and the graph do not tell where it is used (MFC-014).
