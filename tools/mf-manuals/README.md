# Old manuals of Micro Focus from the Wayback Machine

The Language References of Net Express, Server Express, Mainframe Express and Object COBOL are no
longer on the site of Micro Focus, but the Wayback Machine has most of their pages. These scripts
fetch them into `reference/micro-focus/<edition>/`, which is not in git (see
[reference/README.md](../../reference/README.md)). Each folder gets a `sources.tsv` with the address
of every file.

Run from the root of the repository, with `node` and `curl`:

```sh
sh tools/mf-manuals/jobs.sh
```

- `book.js <folder> <cdx> <prefix>...` fetches one book: the pages `lr*.htm` or `lh*.htm`, `cyadir.htm` and
  their pictures, found under the prefixes in `cdx.txt`. It then fetches the pictures which the pages use
  but the inventory lacks, and lists the pages of the table of contents which are still missing in
  `$MF_WORK/missing/<folder>.txt` (`$MF_WORK` is `mf-manuals` in the temporary folder by default).
- `dl.js <list>` fetches the files of a list: time of the capture, address, where it goes. `list-ed21.tsv` is
  the Language Reference of Enterprise Developer 2.1 (the infocenter of 2013), `list-see60ux.tsv` that of
  Studio Enterprise Edition 6.0 for UNIX.
- `cdx.txt` is what the CDX server of the Wayback Machine listed on 2026-12-15 for these books
  (`http://web.archive.org/cdx/search/cdx?url=<host and prefix>&matchType=prefix&filter=statuscode:200`).

Neither overwrites a file, so a run that was stopped can be started again. The Wayback Machine refuses
many requests (status 429 or no answer): in `book.js` and `dl.js` each file is tried up to 4 times (`$MF_TRIES`),
90 seconds apart, and then left for the next run, so that one file does not hold up the book. A file
which the archive does not have (404, 403, or a page in place of it, under every capture and every prefix
of the book) is written to `gone/<folder>.txt` in the work folder (`$MF_WORK`, by default `mf-manuals` in
the temporary folder) and not asked for in later runs; `MF_RETRY_GONE=1` asks for them again. Pictures
which the pages show but `cdx.txt` does not list are not asked for, as the archive does not have them
(none of 352 in Object COBOL 4.1); `MF_EXTRA_IMAGES=1` asks for them all the same. A book of 400 pages
takes hours.

Not to be had: the CHM files of Visual COBOL 2.0 to 2.3 and Enterprise Developer 2.x to 5.0 are only
captured cut off at 1 MiB or 5 MiB. Of Visual COBOL 2.x in HTML only `index.html` was captured.

`jobs-guides.sh` fetches the File Handling books, and where the Wayback Machine has them the
Programmer's Guides to Writing Programs and the Error Messages, into the same folders: `book.js` takes
the books whose pages start with `$MF_BOOKS` (`fh`, `pr` and `em` here; `lr|lh` by default).
`cdx-guides.txt` is what the CDX server listed on 2026-12-16 for those editions, without a filter on
the names of the files.
`guarded.sh` runs a download (`jobs-guides.sh`, or the script given after the log) and stops it when the
disk has less than 3G free; it stops only what it started itself:

```sh
sh tools/mf-manuals/guarded.sh /tmp/mf-guides.log
```

`class-library-pages.tsv` lists the 210 method pages of the class library of Server Express 4.0
SP2 which the index pages (`cl*zz.htm`) name, by page and method. `class-library-status.sh
[pattern]`, run from the root of the repository, tells of each whether a test names it
(`tested`), only the code (`source`), or nothing outside the docs (`open`), with the counts on
stderr; the pattern picks classes, such as `'cl(coll|seqn|arrd|arry|dyar|ordc|srtd|bagg|valu|iset|rcrs)'`.
