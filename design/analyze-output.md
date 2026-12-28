# The output folder of `analyze`

What `analyze -o` may write to and what it removes. What a user sees: [the graph export](../docs/ai/graph-export/README.md#the-output-folder). Cases: [cases/analyze-output.tsv](cases/analyze-output.tsv).

## Purpose and limits

`analyze` writes its output folder anew, so it has to remove an earlier output. It removes only files which it wrote. What the files hold is not part of this page.

## Parts

- `apps/cobaltite-cli/src/analyze_output.rs`: `checked` (where the folder may be, and what is in it), `Output::begin` (takes the folder and removes the earlier output), `Output::finish`.
- `apps/cobaltite-cli/src/analyze.rs`: `write_base` and `write_upper` call them; `write_upper` refuses an upper layer as `--base`.
- `apps/cobaltite-cli/src/targets.rs`: `-o` of `parse`, `compile`, `sql` and `coverage report` is none of the program files, inputs and coverage files which they are given. Not yet: a copybook which was read is not looked for.

## Data and states

| State of the folder | How it is known | Next run |
| --- | --- | --- |
| absent, empty | | writes |
| whole output | `manifest.json` with `format`, `cobaltite`, `layer` and `units` | removes its files, writes |
| being written | `analyze.unfinished`, locked | refused |
| not finished | `analyze.unfinished`, not locked | removes the files it names, writes |
| anything else | | refused |

- `analyze.unfinished` has a first line which says what it is, then names of files, one JSON string on a line, each before its file is touched: those of the earlier output, `null` once they are gone, all unit files of the run, and each file beside `units/` just before it is written. Only the names after the last `null` count. It is only added to, so names of a run which was stopped stay.
- The exception: after a run which was not finished, a file of the user with exactly the name of a unit file of that run (`units/<source>.cgu.gz` or `.jsonl`), or of the one file it was about to write, counts as written by `analyze`. The threads write the unit files, so their names are told together.
- Files of a base layer: those the manifest names, `schema.sql` and the manifest. Files of an upper layer: the units of `changes.json` and `analyzed`, `upsert`, `changes.json`, `delete.jsonl`, the manifest, and `apply.sql` if it begins as `analyze` writes it. The manifest of an upper layer also names the units of its base, which are not in its folder.
- A manifest only tells which names of `analyze` are there: the exact names of the files, and for a unit `units/<unit>.cgu.gz` or `.jsonl`. It cannot name another file for removal.

## Steps

1. The path is resolved part by part, links and `..` as the disk has them. It is compared with the project, the working folder and the folders of the base, and with every folder above them, also by their identity on the disk.
2. The folder is looked through, again if another run began or ended meanwhile. A link in it is never from `analyze`. Nothing was changed so far.
3. The sources are listed; `analyze.unfinished` is made and locked. If the run before removed it in the meantime, it is made again. The folder is looked through a second time.
4. The names of the earlier output are added to `analyze.unfinished` and brought to the disk.
5. The files of the earlier output are removed, the manifest first, then the folders in `units/` which are empty; `null` and the names of the unit files are added.
6. The output is written, each file beside `units/` after its name was added, the manifest last.
7. `analyze.unfinished` is removed.

A run which ends in steps 5 or 6 leaves `analyze.unfinished`, and no manifest until the last step.

## Decisions

- The manifest and `analyze.unfinished` decide, not the look of the folder: names such as `links.jsonl` can be those of others.
- The files of others beside an output stay, as an upper layer can be in a folder of its base. In `units/` and under the names of `analyze` they are refused, as they would be written over.
- An output which was not finished is written anew. To keep the old output until the new one is whole would need its size twice and a second folder beside it, where the user may not have permission to write.
- No option forces a folder: who wants it empties it.

## Refusals

All before anything is changed, with status 3 (`-o` of the other commands: 2).

## Known limits

- A lock of the file system is needed for `analyze.unfinished`; without one the run is refused.
- What `analyze` wrote and somebody changed afterwards counts as written by `analyze`.
- `java`, `export`, `probe`, `test` and `coverage report --format html` write files of fixed names into the folder given and write over files of those names. They remove nothing. Not yet: they cannot tell their own files from others.
