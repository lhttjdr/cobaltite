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

The download of `jobs.sh` ended on 2026-12-21: every file which `cdx.txt`, `list-ed21.tsv` and
`list-see60ux.tsv` list is in `reference/micro-focus/`, but for 20 which the Wayback Machine does not
have ([docs/evidence/README.md](../../docs/evidence/micro-focus.md#mf-old-manuals-download)).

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

`amc.js` fetches the Japanese manuals which `www.amc.rocketsoftware.co.jp/manuals/` still serves, one
request a second (`$MF_PAUSE` in milliseconds): `node tools/mf-manuals/amc.js <folder> <manual>` takes the
Language Reference of the 2.x layout (`ED21`, `ED22`, `ED22U1`, `ED22U2`, `ED23`: the node "COBOL
言語リファレンス" of `tocView.html` and the pages and pictures it links to), and with a third argument, the
prefix of a book, the older layout of Server Express 2.2 (`node tools/mf-manuals/amc.js server-express-2.2-ja
SE22 lr`). A fourth argument is the folder of that book when it is not `books/`: `.` for Server Express
4.0 SP1, 5.0 and 5.1 (`node tools/mf-manuals/amc.js server-express-5.0-ja SE50 lh .`; `SE40 lh` is the English
Language Reference, `SE40 lr` the Japanese one). `NE50` and `NE51` answer 403 there; the Wayback Machine has the PDFs of `NE50`.

`subtree.js` fetches a part of the help of Visual COBOL and Enterprise Developer 3.0 and later: the pages
under a node of the contents (`mf-toc.html` of the folder), the node itself included, and their
pictures. `node tools/mf-manuals/subtree.js visual-cobol-11.0-ja VC110/Eclipse GUID-56868D50-F836-4FA3-9255-8BCE6F895D1B.html`
took the Micro Focus Unit Testing Framework. It never overwrites a file, appends to `sources.tsv`, and
writes the pages of the subtree to `sub-<page>.txt`.

`pages.js <folder> <site> <list>` fetches the pages of a list and their pictures from amc, for the help of
Visual COBOL and Enterprise Developer 3.0 and 4.0, which has no `mf-toc.html`: the `sub-<page>.txt` of the
same node of 5.0 stands for the contents, and the pages which the older version does not have (404) are
written to `missing-<list>`. `amc.js` takes another node of the contents of 2.x than the Language Reference
with `MF_NODE` (`MF_NODE=データベースアクセス node tools/mf-manuals/amc.js enterprise-developer-2.2-ja ED22`),
and then writes `toc-<node>.tsv`.

`rocket.js <folder> <bundle> [<page>...]` fetches from the documentation of Rocket Software, which has the
books of Micro Focus from Net Express 5.1 WrapPack 1 and Server Express 5.1 WrapPack 2 on (7.0 and 8.0 under
the names of the pages of Micro Focus, 9.0 on under names of its own). Its API needs no login:
`https://docs-be.rocketsoftware.com/api/bundle/<bundle>/toc` gives the contents (kept as `toc.json`) and
`.../page/<page>` a page as JSON, whose `topic_html` is written to `<page>`; with pages named, only the
entries under them. `https://docs-be.rocketsoftware.com/search?q=<words>&format=json` finds bundles.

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

`class-library-pages.tsv` lists the 777 method pages of the 34 classes of the class library of
Server Express 4.0 SP2 (`reference/micro-focus/server-express-4.0-sp2`) which have any, by page
and method: every `cl*.htm` page whose title is "<class> Method <method>", and the pages of Bag,
whose title is the method alone. The other 120 pages are the 40 pages of the classes (`cl*00`)
and their indexes of methods; CobolComp5Association, DelegateManager, IdentityDictionary,
IdentitySet, CobolPicX32 and PicXToObject have no method pages. `class-library-status.sh
[pattern]`, run from the root of the repository, tells of each whether a test names it
(`tested`), only the code (`source`), or nothing outside the docs (`open`), with the counts on
stderr; the pattern picks classes, such as `'cl(coll|seqn|arrd|arry|dyar|ordc|srtd|bagg|valu|iset|rcrs)'`.
