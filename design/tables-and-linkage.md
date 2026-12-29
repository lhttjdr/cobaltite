# Tables whose number is a group, and items of the LINKAGE SECTION in Java

## 1. Purpose and limits

Forms which a translator can meet though their description is wrong or their storage is not in the program: OCCURS DEPENDING ON a group, GLOBAL items of the LINKAGE SECTION in contained programs, elementary items of level 01 whose bytes Java needs, a first program with RETURNING, and a CALL of a program which is not there. Each runs, or is refused before anything runs. The cases: [tables-and-linkage.tsv](cases/tables-and-linkage.tsv). What a compiler does with tables of variable length is in `docs/execution/semantic-rules.md`.

## 2. Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-ir/src/lower.rs` | `circular_tables`, the check of the descriptions; `count_of`, the number of a table; `fixed_enough`, whether that number has a place which does not depend on such a number |
| `crates/cobaltite-java/src/sharing.rs`, `nest.rs` | Which program has the item of a place |
| `crates/cobaltite-java/src/areas.rs` | `find_areas`, the items whose bytes are in a `Cobol.Area` |
| `crates/cobaltite-native/src/described.rs` | `cbl_described`, a CALL of a program which is not there |

## 3. Data

A place of a program around the one which uses it is `Area::Outer`, `Area::OuterParameter` or `Area::OuterBased`, each with the number of programs up. Its item is one of that program.

## 4. Steps

1. Before the statements are lowered, each table outside of the LINKAGE SECTION with DEPENDING ON whose object is a group whose length depends on itself is refused at the name of the object.
2. Java gives an area to each item whose bytes something looks at: also to the receiving items of ACCEPT FROM ENVIRONMENT, and to the item of RETURNING of the first program, which `check --for java` translates too.

## 5. Decisions

- The object "must describe an integer" (HRLHLHPDF40F, enterprise-developer 2.1). A group whose length depends on itself has no length, so it is refused where it is described. In the LINKAGE SECTION it has no storage in the program, which runs as long as no statement uses it. Any other object which is no integer is refused by the statement which uses the table.
- cobc 3.2 refuses such a group too: "'A' is not numeric".
- A number in the same element as its table: cobc 3.2 refuses the outer table by default ("'T' cannot have an OCCURS clause due to 'C'") and takes a subscript after DEPENDING ON in no `-std` tried (default, ibm, mf, rm). With `-std=ibm`, `mf` and `rm` it takes the form without a subscript, which Cobaltite does not have yet: what the number is then was not measured.

### The place of a count item (Micro Focus)

- `crates/cobaltite-semantics/src/count_items.rs` compares the count item of each variable table with two rules of HRLHLHPDF40F ([evidence](../docs/evidence/micro-focus.md#mf-count-item-place)): not from the start of its own table to the end of the record, and not behind another variable table.
- With `NOODOSLIDE` nothing moves, so `run` goes on and `check` warns (`check.layout.count-item`). With `ODOSLIDE` it is an error, which run, compile and Java refuse too.
- Records which redefine one another are one storage. The records of one file are not compared with each other.

## 6. Refusals

- `<name> is not an integer`: run, compile and java, before anything runs.
- `<name> cannot have a number of occurrences, as it is in a table whose occurrences differ in length by an OCCURS DEPENDING ON`: the same. The place of such a number depends on a number of occurrences, where the table is in the same element on itself; the object "cannot be variably located" (Enterprise COBOL 6.4 Language Reference, PDF p. 233) and "must have a fixed location" (HRLHLHPDF40F). A name with a subscript is refused the same way for MF with ODOSLIDE, and for ISO, Fujitsu and Hitachi only where the circle closes.
- `<name> cannot have a number of occurrences, as it is an element of a table`: IBM and RM for each element of a table, GC for one with a subscript (Enterprise COBOL 6.4 Language Reference, PDF pp. 101, 233; RM/COBOL 12 Language Reference, message 0438, PDF p. 527; cobc 3.2 has a syntax error).
- `<program> gives back <item> with RETURNING, so it has to be called by another program`: run, compile and java, for the first program of the run. `check` does not know which program is the first, and does not refuse it.
- Java: SET ADDRESS OF an item of a program around this one, and ACCEPT FROM ENVIRONMENT.

## 7. Known limits

- `cobaltite check` does not tell of such a table, as it does not lower the program.
- A table whose number is another group, an item which is no integer, or an item in the same element of the outer table, is not refused when no statement uses it.
