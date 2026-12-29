# A part behind the end of a LINKAGE item (Micro Focus)

What `L(1:N)` gives when `L` is an item of the LINKAGE SECTION which is shorter than the part: the bytes behind it, to the end of the storage which it is in. Cases: [cases/mf-linkage-parts.tsv](cases/mf-linkage-parts.tsv). For users: [SSRANGE](../docs/using/directives.md#ssrange).

## Purpose and limits

- Micro Focus only, and only items of LINKAGE: parameters, the item of RETURNING, and items which got an address.
- WORKING-STORAGE, LOCAL-STORAGE, FILE SECTION, parameters of sections and results of functions stop at the end of the item.

## Parts

| Part | What it does |
| --- | --- |
| `part_checks` in `MF.toml`, `Settings::checks_part_ends`, `lets_parts_leave_linkage` | what SSRANGE says: `positive` (`"1"`, `NOSSRANGE`), `inside` (`"2"`), `inside-or-empty` (`"3"`); without a value `positive` before 3.0 and `inside` from 3.0 on |
| `crates/cobaltite-semantics/src/parts.rs`, `types.rs` | which parts can leave their item; literals are the warning `DAT014` instead of the error `check.reference.range` |
| `can_leave_item` of a part in cobaltite-ir | the same for the back ends |
| `reference_part` in `crates/cobaltite-runtime/src/statements.rs` | start and length have to be positive; the end can be behind the item |
| `range_at` of the interpreter, `cbl_beyond_parameter` and `cbl_beyond_address` in compiled code | compare the end with that of the storage |
| `Cobol.behind` in `Cobol.java`, `areas.rs`, `sharing.rs` of cobaltite-java | a parameter which such a part is of is a `Cobol.Area` with the end of its storage |
| `crates/cobaltite-graph/src/calls.rs` | `linkage-memory` at the statement, the CALL and the items behind the argument |

## Data and states

- The storage of an item: for a parameter that of the argument, to the end of the level 01 it is in; for `BY CONTENT`, `BY VALUE` and literals the copy; for an address the piece of storage behind it, a block of `CBL_ALLOC_MEM` or a level 01.
- An argument carries the end of that storage, not only its own.

## Steps

1. Start and length have to be positive; with `SSRANGE"3"` the length can be 0.
2. With `SSRANGE"2"` or `"3"` the part has to be inside the item.
3. Else the end of the part is compared with the end of the storage, before anything is read or written.

## Decisions

- **Inside the storage it runs.** The page calls a part over the item undefined, but does not check it (HRLHLHCLANU045F005, HRCDRHCDIR6Q), and the examples of the vendor use it (HRLHLHEXAM04).
- **The end is that of the level 01.** No page tells what stands behind it.
- **A part without a length ends with the item.**
- **Operands which share storage** (URR061) are looked for with the bytes which the part has, not with those of its item: one which can go beyond counts as open to its end (`shared::bytes`, `Place::extent`, `extent` in `sharing.rs`).
- **After `RETURNING`** the part is looked for in the storage before the CALL does anything, as the subscripts are.
- **A literal is a warning, not an error**, for a LINKAGE item. With `SSRANGE"2"` and `"3"` it stays an error.

- **A group with an `OCCURS DEPENDING ON`**: the part counts from its start and is not cut to the occurrences which there are, whose number is still checked.
- **`SSRANGE` of the source which has the part counts**, not that of the caller (LKP-031, LKP-108).
- **Java, where the storage ends** (`piece_behind`): the record in the program which has it, also one around it; else what the parameter or the pointer has. There is no other answer: a storage which is not known is an internal error.
- **Parameters of sections** (`p section (reference h as td)`) are no items of LINKAGE: a part of one stops at its end (LKP-106, LKP-107). Passed whole to a program, one is a LINKAGE item there, and a part of that goes on to the end of the storage (LKP-110, LKP-111). For this, in Java the parameter of the section knows that end (`sections_pass_behind`), and so does the parameter of the program which is passed to the section (`find_behind`).

## Refusals

- Over the end of the storage: at run time, where the part is used, by the messages for a parameter or an address which is too short.
- `SSRANGE"3"` before 3.0, and `SSRANGE"2"` there as `UDI073`.

## Known limits

- Java, a called program which is translated without its callers: a copy as long as the item, so the part stops there (LKP-093).
- `BY CONTENT L(1:N)`: the copy has the size of the item where only the run knows the length, so the part has to end within it (LKP-098).
- Java, `L(1:N)` as an argument with less behind it than the parameter has: stops at the CALL, not at the use (LKP-100).
- Java, an argument of a section whose length depends on an item (`OCCURS DEPENDING ON`): refused (LKP-112, LKP-113).
- `EXEC CICS` is not in Java, so `DFHCOMMAREA(1:EIBCALEN)` runs with `run` (LKP-088). A part is no host variable of Pro\*COBOL (LKP-079).
- `ENTRY` with `USING` (LKP-083) and arguments of national characters (LKP-024) are refused before this counts.
- The first program of HRLHLHEXAM04 as it is (LKP-001): not yet, by `RETURNING ADDRESS OF`.
