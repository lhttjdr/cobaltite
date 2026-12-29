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

## Refusals

- At the source of the class: the other class is not before it, its data is private, or it is not in `CLASS-CONTROL` (`run.program.inherited-data`; `check.objects.inherited-data` in check).
- Java: a group, table or redefinition which a class gets by `WITH DATA`, as a Java field of the other class has no storage which both see.

## Known limits

- `PROPERTY-ID` and `INDEXER-ID` do not run yet, as managed COBOL does not.
- `check` does not know the parameters described in the header of a method, a property or an indexer (`USING BY VALUE i AS BINARY-LONG`), and says that they are not defined (MFC-012).
