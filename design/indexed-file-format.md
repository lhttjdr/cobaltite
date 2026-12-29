# The format of indexed files

## Purpose and limits

What an indexed file has on the disk, which keys it records, and what `OPEN` does with them. Also what the format stands for with `IDXFORMAT` and `FILETYPE`.

- `KEYCHECK`, the default of Micro Focus, needs the keys by which a file was made: a program which names others gets 39 (HRCDRHCDIR3Z, HRLHLHPDF209, HRLHLPDF613U907).
- Only programs of Micro Focus write the record of the keys. Programs of other dialects read such files and keep the record.
- Statements and statuses in general: [files.md](files.md). Several runs: [files-between-runs.md](files-between-runs.md).
- Cases: [cases/indexed-file-format.tsv](cases/indexed-file-format.tsv).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-runtime/src/keyed.rs` | `KeyedFile`: `records_in` reads a file, `content` writes it; the keys of the file and those of the program |
| `crates/cobaltite-runtime/src/file_keys.rs` | `FileKeys`: the header, `start` reads it, `beginning` writes it; the texts of the refusals |
| `crates/cobaltite-runtime/src/rm_cobol.rs` | `IDXFORMAT"21"`: the mark of RM/COBOL and the warning |
| `crates/cobaltite-runtime/src/connection.rs` | `OPEN` in general: a sequential or relative file which has the header; the order of the checks |
| `crates/cobaltite-runtime/src/run_records.rs` | `Description`: the keys as bytes, the same in the header and in the side file |
| `crates/cobaltite-ir/src/files.rs` | `check_index_format`: which `IDXFORMAT` is done |
| `crates/cobaltite-runtime/src/handler.rs` | extfh.cfg: `refused_open` and `refused_key_check` |
| `crates/cobaltite-rules/src/lib.rs` | `mf_unchecked_keys`, `mf_index_format_has_rm` and `mf_handler_entries`: the rules by release |
| `crates/cobaltite-java/src/KeyedFile.java` | The same bytes and the same steps in Java |

`run` and compiled programs use the Rust runtime.

## Data and states

### A file with the record of its keys

Numbers are big-endian, offsets begin at 0.

| Offset | Bytes | Content |
| --- | --- | --- |
| 0 | 32 | `cobaltite indexed file 2`, 3 where a key has `SUPPRESS`, or 4 where a key has several parts, a line feed, and 7 zero bytes |
| 32 | 4 | Length of the header, from offset 0 to the last byte before the orders or the records |
| 36 | 1 | 1 if the orders of the alternate keys follow the header, else 0 |
| 37 | 8 | Shortest record; for fixed records the same as the longest |
| 45 | 1 | Kind of the records: 1 fixed, 2 varying, 3 counted, 4 headed |
| 46 | 8 | Longest record |
| 54 | 4 | Number of keys, the record key first |
| 58 | 17 for each key, 18 with `SUPPRESS` | Start (8), end (8), flags (1): 1 for duplicates, 2 for `SUPPRESS`, whose character is the next byte, 4 for a split key, whose further parts follow: their number (4 bytes) and start and end (8 bytes each) of each |
| then | 0 or 1 | A zero byte, only if the records are fixed and the length of the header with the orders would be a multiple of the record length |

Bytes 45 to the end of the keys are `Description::bytes`, as in `.cobaltite-records`. Behind the header there are the orders, if any (the number of records in 8 bytes, then 8 bytes for each record and alternate key, 0 for a record which is suppressed there), and the records, both as in a file without the record.

### A file without the record

- The records alone: files of older versions, copies from a mainframe, files of other dialects.
- `cobaltite indexed file 1` with the orders of the alternate keys: they tell nothing of the keys.
- 0 bytes.

They are read as before. A change of such a file leaves it without the record.

### Keys while a file is open

The keys of the file (from its header, or else those of the program) lead the indexes in memory, the uniqueness, the orders and the description in the side file. Each key of the program has the number of its key in the file, or none.

## Steps

1. The locks, as in [files-between-runs.md](files-between-runs.md). A file which another run has alone gives 9/065 before its content is read.
2. With `IDXFORMAT"21"`: a file with `RMKF` at offset 6 is refused, in every mode.
3. `OUTPUT`, and `I-O` or `EXTEND` of an `OPTIONAL` file which is not there: the file is made with the header and no records.
4. Else the beginning of the file is read.
   - A header of a later version: refused.
   - A header which is cut or cannot be right: 9/041, `NOKEYCHECK` or not. A beginning of 9 bytes or more counts as cut, a shorter one as records.
5. Kind of the records, and for fixed ones the length: another one gives 39.
6. Keys, compared by place, duplicates and `SUPPRESS`.
   - `KEYCHECK`: each key of the program is one of the file and the other way, the record key the same, else 39. The order of the alternate keys does not count.
   - `NOKEYCHECK`: by release, see below.
7. Shortest and longest record where the records have several lengths: others are the point UFI045.
8. The records, and the changes beside the file, by the keys of the file. Records which do not fit give 9/041, but 39 where the longest record of the program is shorter than that of the file.
9. With `NOKEYCHECK`, at each statement: `READ` or `START` which names a key that is none of the file gives 39, and the next `READ NEXT` 46. If the record key is another one, a statement which uses it without naming it is refused.
10. `CLOSE` writes the header which was read, or that of step 3, and the records. Where this run can write the folder, the new file takes the place of the old one in one step; else the file is written in place.

## Decisions

- **The record is in the data file, not in a file beside it.**
  - It goes with the file when it is copied or renamed, and it is replaced together with the records. Where the folder can be written this is one step, and a reader never sees one without the other.
  - A file beside it could be lost, or stay behind and tell the keys of another file. A checksum would find that, but then the check is silently off, and a wrong program gets 00 again.
  - The price: the file is no longer the bare records. A program which reads it as a sequential file gets 39, and a comparison of its bytes with an expected file fails. An older version of Cobaltite gives 39 for it as an indexed file, but as a sequential file it reads the header as records. The [guide](../docs/using/indexed-files.md) says so.
- **What a key definition is**: place, length, duplicates and the suppressed character, as in the Key Definition Block of the File Handler (fhexfh 7.2.4 of Server Express 2.0), and which of them is the record key. The order of the alternate keys is not part of it: HRCDRHCDIR3Z asks that all keys are given and match, and no page names their order.
- **The shortest record is recorded** beside the longest: both are fixed attributes of a file (HRLHLHGLOS01). Which of the attributes `OPEN` looks at is left to the system (HRLHLHPDFA07), so another size is no plain 39 but UFI045. For fixed records it is 39: their length decides where each record is.
- **A broken header gives 9/041**, not 39: "Corrupt index file" (RT041, emfsta of Server Express 2.0 and 4.0 SP2; fhscod of Object COBOL 4.1). A file cut before its 9th byte is read as records: `cobaltit` can be the record of a short file, and nothing else tells the two apart.
- **A file with a suppressed key has the number 3**, so that an older version refuses it as a later one and does not read its keys and orders wrongly. All other files keep the number 2.
- **A file with a split key has the number 4** for the same reason, with or without `SUPPRESS`.
- **Not recorded**: the names and classes of the keys, `IDXFORMAT`, the program, a date. The same program gives the same bytes.
- **No record is added to a file which has none.** The first program which changes it need not name all of its keys; what it named would then give 39 to a right one. The record comes only with a file which is made.
- **The header is written at `OPEN`**, so that a file whose run was killed, or which got no record, has its keys.
- **`NOKEYCHECK` keeps the keys of the file.** A `WRITE` by a program which names fewer keys keeps the order and the uniqueness of the others. The refusal at `OPEN` (URR055) stays for files without the record, and moves to the statement for the record key of a file with it. Which statements name a key is read from the words of the page: `READ` and `START` "with a KEY phrase".
- **Older versions must not take the header of an indexed file for records.** For fixed records its length with the orders is never a multiple of the record length; with length 1 the repeated letters break the key. The other kinds do not accept its first bytes.
- **Sequential and relative files** give 39 for a file with the header (HRLHLPDF613U907; the organization is a fixed attribute, HRLHLHGLOS01). Line sequential files are not in that rule, so their `OPEN` is the point UFI046. This is for Micro Focus.
- **Other dialects.** IBM and ISO have the organization, the keys and the record sizes as fixed file attributes, so programs of other dialects with others give 39 (Enterprise COBOL 4.2 Language Reference, p. 310; X3.23-1985, p. VIII-4), line sequential ones too. A damaged file gives them 39, as 9/041 is a status of Micro Focus alone.
- **GnuCOBOL.** The manual is silent. An indexed or relative program is refused where the file does not fit or is damaged: cobc 3.2 has its own files for both, so a measurement on ours tells nothing (UFI047). A sequential or line sequential one reads the bytes of any file in cobc 3.2, the header too: refused by default, and done with `measured` (UFI049).

### `NOKEYCHECK` by release

| Releases | Key of the program which is none of the file |
| --- | --- |
| Object COBOL 4.1, Net Express 3.0 and 3.1, Server Express 2.0 | 39 at `OPEN`: only the number of keys is not checked (cyadir; fhexfh of Object COBOL 4.1, fhcnfg of Server Express 2.0). Net Express 3.0 and 3.1 are taken as Server Express 2.0: their fhcnfg tells only that the definitions of the keys are checked |
| Server Express 2.2 | 00 at `OPEN`, 39 where `READ` or `START` names it (cyadir) |
| Server Express 4.0 and 5.0, Enterprise Developer and Visual COBOL | As Server Express 2.2 (rhcdir3z of Server Express 4.0 to 5.1; HRCDRHCDIR3Z) |
| Net Express 4.0 to 5.1 | The same (rhcdir3z of 5.1). 4.0 and 5.0 have no page of the directive, and are taken as Server Express of the same generation |

### `IDXFORMAT`

All formats which are done are this one. 0 is the default, and 8 the same (HRCDRHCDIR3N).

| Releases | 21 | Other values |
| --- | --- | --- |
| Object COBOL 4.1, Server Express 1.0 to 2.2 (cyadir) | reserved (15 to 255): refused | 0 is 3 on DOS, Windows and OS/2 and 1 on UNIX; 1 to 8, 11, 14 have a format |
| Enterprise Developer 2.1 to 2.2 Update 1 (HRCDRHCDIR3N) | reserved (16 to 255): refused | 0 is 8; 1 to 8, 11, 14, 15 |
| Enterprise Developer 2.2 Update 2 and 2.3 | reserved in HRCDRHCDIR3N, but HRCDRHCDIR37 has `FILETYPE"21"`, which sets it: done, with a warning | the same |
| Enterprise Developer 2.3 Update 1, Visual COBOL 2.3 Update 2, and all later ones to 11.0 (HRCDRHCDIR3N) | RM: done, with a warning | 1, 3 to 6, 8, 9, 11, 12, 14 to 20; 16 is a comment in Enterprise Developer from 6.0 on |

Server Express 4.0 to 5.1 and Net Express 5.1 reserve 16 to 255 (rhcdir3n). The earlier Net Express has no page of the directive: 21 is refused there, as the releases before and after it reserve it. Visual COBOL 12.0 is as 11.0. `INTEROP=RM` wins over `IDXFORMAT` (HRCDRHCDIR3N), so an indexed file is refused with it when the run starts.

- **21 is kept in our format, with one warning for each file.** No manual has the layout of files of RM/COBOL ([evidence](../docs/evidence/README.md#rm-cobol-file-formats)). A file which has their mark is never read as one of ours, and with 21 it is not written over. With 0, `OPEN OUTPUT` replaces it as any other file.
- **The mark `RMKF` at offset 6** comes from two third parties, and is used only to refuse. No byte of these files is interpreted.
- Which of 0, 8 and 21 made a file is not compared.

### extfh.cfg against the directives

`Rules::mf_handler_entries` has the order by release, `handler::Directive` what it makes of the program's `IDXFORMAT`.

| Releases | Which counts | Source |
| --- | --- | --- |
| Object COBOL 4.1 | the directive, but not `"0"` | mgdirs of Server Express 2.0 to 5.1 |
| Server Express | the entry, of each directive which has one | the same |
| Net Express | the entry | ours: as Server Express of the same generation. mgdirs of 5.1 WrapPack 1 names only Server Express, and 3.0 to 5.0 have no such page |
| Enterprise Developer, Visual COBOL | the directive | HRCDRHCDIR3N, HRFLRHEXFH15 |
| COBOL 3.2 and earlier, levels 13 to 15 | not settled: UFI050 | none |

- The check is made once, when the run starts and all programs are known, for each file which some statement opens. A file counts once however many programs describe it, so UFI050 and UFI051 are told once.
- Of an `EXTERNAL` file the least of its programs counts: no directive, one which loses, `"0"` of Object COBOL, not settled, one which wins. No page tells whose directive it is opened with (HRLHLHPDF409).
- `KEYCHECK=ON` against `NOKEYCHECK`: only the page of Server Express names all entries, and Net Express is taken as it. In all other releases it is UFI051, asked only where the entry is written: HRCDRHCDIR3Z and HRFLRHEXFH1C contradict each other.
- Under another tag than `[XFH-DEFAULT]` both entries refuse the run where they count: to which files a tag applies is not decided.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| Header of a later version | `OPEN`, but `OUTPUT` | none |
| `RMKF` at offset 6 with `IDXFORMAT"21"` | `OPEN`, every mode | none |
| Another `IDXFORMAT` than 0, 8, 21 (21 before 2.2 Update 2) | the statement which opens the file, when the program is checked | none |
| Records of several lengths, other sizes than the file | `OPEN`; `unguaranteed`: 00 | UFI045 |
| Line sequential file with the header | `OPEN`; `unguaranteed`: 39 | UFI046 |
| Program of GnuCOBOL: other keys or lengths than the header, a damaged file, or a relative program | `OPEN` | UFI047 |
| Program of GnuCOBOL which is sequential or line sequential, and a file with the header | `OPEN`; `measured`: 00, and the bytes are read | UFI049 |
| `NOKEYCHECK`: the record key is not that of the file | the first statement which uses it without naming it | URR055 |
| `NOKEYCHECK`: a file without the record contradicts the keys | `OPEN` | URR055 |
| COBOL 3.2, `isam_open_key_check=FALSE`: other keys | `OPEN` | URR054 |
| `IDXFORMAT` of extfh.cfg is another format than 0 and 8, and the directive does not win | the start of the run | none |
| The same, and no page tells which one wins | the start of the run; `unguaranteed`: the directive | UFI050 |
| `KEYCHECK=ON` under the tag of a file, `NOKEYCHECK`, Server Express and Net Express | the start of the run | none |
| `KEYCHECK=ON` written, `NOKEYCHECK`, all other releases | the start of the run; `unguaranteed`: the directive | UFI051 |

## Known limits

- A file without the record gives 00 with other keys, unless its records contradict them.
- The class of a key is not compared: HRLHLHPDF209 asks for the same data description, but a key counts as alphanumeric there. So 00 is the reading; no page names a status for another class.
- `KEYCHECK` of Object COBOL 4.1 to Server Express 2.0 compares the number of keys only (cyadir); the file handler looks at the rest, by its default `KEYCHECK=ON`. In fhcnfg of Server Express 1.0 the texts of `ON` and `OFF` are the wrong way round, which is taken as a misprint.
- Object COBOL Developer Suite 4.1.40 and 4.2, Server Express 1.0 and 2.0.11 SP1, and Visual COBOL 13.0 have no name here, so no rule of their own.
- A class of Micro Focus which Java code uses without a program of the translation does not read extfh.cfg.
- Files of RM/COBOL without the mark `RMKF` would not be known: whether its versions 3 and 4 have it was not found.
