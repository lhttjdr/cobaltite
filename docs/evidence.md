# Search records

English · [简体中文](zh/evidence.md) · [日本語](ja/evidence.md)

Where the docs say that a page or a manual is not to be had, this file keeps the record of where it was looked for: the folders, mirrors and URLs tried, what they answered, and when. The conclusions are in [compatibility.md](compatibility.md) and [compatibility-notes.md](compatibility-notes.md); each section here is linked from the paragraph it belongs to.

<a id="mf-pointer-dereferencing"></a>

## Micro Focus: Pointer Dereferencing (10.0)

The page Pointer Dereferencing (GUID-EFD3A9F2-B798-4B2A-878A-B5D6A5DA8E57 of Visual COBOL 10.0) and its examples (GUID-306D5973-D080-423C-BF41-DB8904EA732E) are nowhere to be read (2026-12-17). Conclusion: [compatibility-notes.md](compatibility-notes.md#micro-focus-diagrams).

- Not in any of the 55 folders of `reference/micro-focus/`, nor in the tables of contents of the whole Japanese help of Visual COBOL and Enterprise Developer 10.0 and 11.0 (`toc.tsv`).
- amc under VC100, VC110, ED100 and ED110 answers 404.
- microfocus.com (www, without www and origin-www, the paths vc100, vc110 and ed100) answers 404 or 444, and 403 for automated fetches.
- 10252761.microfocus.com no longer resolves.
- The Wayback Machine has no capture of 39 URLs.
- docs.rocketsoftware.com has no such page.
- archive.today asks for a captcha and was not tried.

<a id="mf-reserved-words-13-15"></a>

## Micro Focus: tables of reserved words of levels 13 to 15

No table of Net Express 6.0 SP1, 5.1 WrapPack 5, Studio Enterprise Edition 6.0 or Visual COBOL R1 was found. Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

Looked for on 2026-12-17:

- microfocus.com: `documentation/` with `net-express/nx60`, `nx60sp1`, `nx60sp2`, `nx51ws02` to `nx51ws06`, `server-express/sx51`, `sx51ws05`, `sx60`, `sx60sp1`, `studio-enterprise-edition/see60`, `visual-cobol/vcr1`, `vcr2`, `reuze/51`, `60`, `60sv` and `lhares01.htm` answer 404.
- Wayback Machine: nothing under `supportline.microfocus.com/documentation/books/` `nx51ws02` to `nx51ws06`, `nx60`, `nx60sp1`, `nx60sp2`, `sx51ws02`, `sx51ws05`, `sx60`, `sx60sp1`, `se60`, `see60`, `studio60`, `vcr1` to `vcr3`, `vc20` to `vc22`, `ed20`, `ed21`, `mx31` to `mx40`, `lhares01.htm` and `HRLHLHARES01.html`, nor in the infocenter `com.microfocus.eclipse.infocenter.studee60ux`, whose other pages are there.
- amc: `ED21`, `ED22`, `ED22U1`, `ED22U2` and `ED23` only.

Checked again on 2026-12-18, with nothing found:

- The topics "Resolving conflicts between reserved keywords and data item names" of the 44 books of 7.0 to 12.0 on docs.rocketsoftware.com give the list of the guides (the books of Visual COBOL) or none (those of Enterprise Developer).
- docs.rocketsoftware.com has no book before 7.0 (its list of maps), and none in Japanese after 9.0.
- amc answers 404 for `VC20` to `VC23`, `VC22U1`, `VC22U2`, `VCR3`, `VCR4`, `VC2010`, `VC2010R4`, `VC110U1`, `NX60SP1`, `NE60SP1`, `SX60SP1`, `SEE60SP1`, and for `VC120`, `VC12`, `ED120` and `ED12`.
- In the Wayback Machine the pages of reserved words under microfocus.com/documentation are only those of Net Express 3.0 and 3.1 and Server Express 1.0 and 2.0. `supportline.microfocus.com/documentation/books/nx60/` has no `lhares01` (of its `lha` pages only `lhacha01`); `nx60sp1`, `sx60`, `sx60sp1`, `nx51ws05` and `sx51ws05` have no `lh` page at all.
- The help files of Studio Enterprise Edition 6.0 SP1 and SP2 (`SEWin60SP1.chm` and the others) are cut at 5 MiB, before the Language Reference.
- The `MF` directive of 6.0 SP1 (HRCDRHCDIR4E in it) has levels only up to 12.
- microfocus.com sends its pages of documentation to opentext.com.

<a id="mf-reserved-words-server-express"></a>

## Micro Focus: tables of reserved words of Server Express 4.0 and 5.1

Server Express 4.0 without a service pack and 5.1 have no table here (2026-12-17). Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

- The Wayback Machine has no `lrares.htm` or `lhares01.htm` of `sx40`, `sx40sp1`, `sx51` or `sx51ws02`, on supportline or on microfocus.com.
- On amc, `lhares01.htm` answers 404 under `SE40SP0`, `SE40GA`, `SE51WS2`, `SE60`, `SE60SP1`, `NE50`, `NE51`, `NE60`, `NX60`, `SEE60`, `VCR1` to `VCR4` and `ED20`, and under `books/` of `SE40`, `SE51` and `SE60`; and `HRLHLHARES01.html` under `html/` of `SE60`, `VCR1` and `ED20`.
- Only `SE40` (4.0 SP1), `SE50` and `SE51` answer, with the tables named in note 5.

<a id="mf-reserved-words-10-11"></a>

## Micro Focus: English tables of reserved words of 10.0 and 11.0 from their own year

No English table of 10.0 or 11.0 from their own year was found (2026-12-18). Conclusion: [compatibility-notes.md, note 5](compatibility-notes.md#note-5).

- In the Wayback Machine `vc100` of microfocus.com has no page of the reserved words tables, and `vc110` and `ed110` nothing.
- The help files of 10.0 are cut at 5 MiB, before the Language Reference.
- docs.rocketsoftware.com has only empty pages; its API shows no earlier edition.
