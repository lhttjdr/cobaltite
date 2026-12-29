# A part behind the end of a LINKAGE item (Micro Focus)

What `L(1:N)` gives when `L` is an item of the LINKAGE SECTION which is shorter than the part. Not yet built: the run stops with "is not within its … characters". Cases: [cases/mf-linkage-parts.tsv](cases/mf-linkage-parts.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-refmod-beyond).

## Purpose and limits

- Micro Focus only, and only items of LINKAGE: parameters and items which got an address.
- WORKING-STORAGE, LOCAL-STORAGE, FILE SECTION and results of functions stay as they are.

## Parts

| Part | What is there today |
| --- | --- |
| `crates/cobaltite-runtime/src/statements.rs` | `reference_part` compares with the size of the item only |
| `crates/cobaltite-interp/src/lib.rs` | `part`, `within`; `range_at` then compares with the end of the area, with a message of its own |
| `crates/cobaltite-llvm/src/emit.rs`, `crates/cobaltite-native/src/lib.rs` | `cbl_part`; then `cbl_beyond_parameter` and `cbl_beyond_address` where the size of the area is known |
| `crates/cobaltite-java/src/Cobol.java`, `crates/cobaltite-java/src/texts.rs` | `checkPart`, `bounds`; a parameter is a `String` which is copied, unless both sides share a `Cobol.Area` |
| `crates/cobaltite-semantics/src/types.rs` | `part`: the error `check.reference.range` for literals |

## Data and states

- The memory of an item: for a parameter that of the argument, to the end of the level 01 it is in; for `BY CONTENT`, `BY VALUE` and literals the copy; for an address the piece of storage behind it, a block of `CBL_ALLOC_MEM` or a level 01.
- A parameter carries the end of that memory, not only the end of the argument.

## Steps

1. Start and length have to be positive, as today.
2. With `SSRANGE"2"` or `"3"` the part has to be inside the item, as today.
3. Else the end of the part is compared with the end of the memory, before anything is read or written.

## Decisions

- **Inside the memory it runs.** The page calls a part over the item undefined, but does not check it, and the examples of the vendor use it (HRLHLHEXAM04).
- **The end is that of the level 01.** No page tells what stands behind it.
- **A literal length is a warning, not an error**, for a LINKAGE item: COBCH1111 says "Processed as written". With `SSRANGE"2"` and `"3"` it stays an error.
- **In Java** the parameter of such a program has to be a `Cobol.Area`, as a copied `String` has nothing behind it. Where that cannot be done, the translation refuses the part.

## Refusals

- Over the end of the memory: where the part is used.

## Known limits

- All of this: not yet.
