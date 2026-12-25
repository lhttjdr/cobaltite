---
id: T0495
title: "MF 2.3 (levels 16-18) file-name mapping checked against the VC 2.3 U2 ja pages (dd_ only, ';' path lists on UNIX?)"
owner: manual-researcher
priority: high
size: M
estimate_h: 1.5
actual_min: 25
progress: 100
state: merged
worktree: ../koopa-rs-t0495-mf23-file-mapping
branch: t0495-mf23-file-mapping
depends:
claims: research first (task Result, docs/evidence); code later in crates/cobaltite-runtime/src/files.rs after T0243
commits: [f3d9a61dc]
updated: 2026-12-25 12:20
---

## Brief

From T0243 (tasks/T0243-mf-3-2-file-name-mapping.md, Result): levels 16-18 use `EveryElement`, which cites ED 3.0+ and SE 4.0 SP2 for `DD_`. The VC 2.3 U2 ja page BKFHFHNAMEU002 (now in reference/) names only `dd_`, and BKFHFHNAMES009 shows ';' path lists on UNIX. 2.3 is the main MF target: a wrong mapping opens the wrong file. Research step: read all COBOL Server / VC / ED 2.1-2.3 (ja first, en) file-name mapping pages, state the exact 2.3 rule (prefixes, dd_/DD_, $ forms, path-list separator per platform, COBDATA, extension, cobconfig path) with page IDs, compare with the current code (files.rs MappingVersion for 16-18, configuration.rs), and list exact changes and tests. Then the code part follows T0243 in files.rs (runtime-engineer).

## Time
- 2026-12-25 11:55 → 12:20 manual-researcher (25 min)

## Log

- 2026-12-25 pm: created from the T0243 research report.

- 2026-12-25 11:55 manual-researcher: started; reading T0243 Result, reference/ VC 2.3 pages, files.rs.

- 2026-12-25 12:15 manual-researcher: read 2.1-2.3 U2 ja pages (ED21..ED23U1 html/BKFHFHNAME, HRENRHENVV01, BKCYCYAENV, HRFLRHEXFH29; VC23U2 Eclipse pages); English 2.3 only as truncated CHM on Wayback; 45 pages into reference/ (README row, SHA256SUMS). Progress 60% (research done; Result + evidence record left).
- 2026-12-25 12:20 manual-researcher: evidence record en/zh/ja + reference rows committed f3d9a61dc; Result written (rule, changes A-G, tests 1-9). Progress 100% (all brief steps). State review.
## Result

Research step done 2026-12-25. Commit f3d9a61dc in t0495-mf23-file-mapping: 46 pages in reference/ (README row, SHA256SUMS), search record in docs/evidence en/zh/ja. No product code changed.

**Conclusion.** Levels 16-18 (2.1 to 2.3 U2) are rightly `EveryElement`: every element mapped, `dd_` first. Three things are wrong or missing in the code:
- path lists (`;`, on UNIX too) are refused, though 2.3 documents them;
- on Windows, 2.1-5.0 read `COBCONFIG_`, but the code reads `COBCONFIG`;
- on Windows, COBDATA is "reserved" in 2.1-2.2 U2, but the code uses it.

`DD_` on UNIX does not change: as for 19-24, it rests only on mgfile of SE 4.0 SP2.

The 2.3 rule (VC 2.3 U2 ja Eclipse unless said; ED 2.1-2.3 U1 have the same text, Windows only):
1. Procedure: BKFHFHNAMEU002 (VC23U2), the same steps as SE 4.0 SP2 fhname and ED 3.0-11.0. Separator `\` on Windows, `/` on UNIX. Its UNIX table has `dir/file1`→`dd_dir`, `$dir1/$dir2/file1`→`d2/d4/d3/file1`. The same text, Windows only, is on `BKFHFHNAME` of ED21, ED22, ED22U1, ED22U2, ED23 and ED23U1.
2. `dd_` / `DD_`:
   - Only `dd_` is on BKFHFHNAMEU002.
   - HRENRHENVV01 (環境変数 (Windows), 2.1-2.3 U2) lists "DD_ ファイル名マッピングを定義する環境変数を識別するために使用されます". Windows names do not depend on case.
   - BKCYCYAENV (環境変数 (UNIX), 2.1-2.3 U2) names neither.
   - So `DD_` after `dd_` rests on mgfile of SE 4.0 SP2 (Method 2, Examples 1 and 2), as for 19-24 (ED 3.0-11.0 BKFHFHNAMEU002 also name only `dd_`).
   - The summary of differences from SE/NE (GUID-B5925E0B and the pages under it, VC23U2) names no change of filename mapping. execution.md:787 ("from SE 4.0 SP2 on") already covers 16-18.
3. `$`: unchanged from 11.0. `$$` is Fileshare. HHFLCHNAME06 (VC23U2): `$file1` looks for `dd_file1`, then `file1`, then tries to open "$file1".
4. Path lists, BKFHFHNAMES009 (VC23U2):
   - The text: "Windows： dd_dir=\a\b;\c\d;" and "UNIX： dd_dir=/a/b;/c/d;". When the first path gives "file not found", the next is searched.
   - Notes: an existing file (OPEN INPUT, I-O, EXTEND, CBL_OPEN_FILE) → the first path where it is found. A new file (OPEN OUTPUT, I-O, EXTEND, CBL_CREATE_FILE) → the first path named. SEARCHONCREATE=ON overrides this for OPEN OUTPUT. Each path at most the maximum path length.
   - SEARCHONCREATE (HRFLRHEXFH29, VC23U2): set only under [XFH-DEFAULT], default OFF. ON = search the paths and overwrite an existing file there.
   - `;` on UNIX too, in fhname of SE 1.0, 2.0, 2.2, 4.0 SP1/SP2, 5.0, 5.1 WP2 and in BKFHFHNAMES009 of 11.0. Only COBOL 3.2 uses `:` (T0243).
5. COBDATA:
   - UNIX: BKCYCYAENV lists it ("データ ファイルを特定します") in 2.1-2.3 U2. Details: HRENRHENVV01 of 2.3 (en "Specifies the locations in which to search for data files"), and of 2.3 U1/U2 the full text of 11.0, with `:` on UNIX and the DIALECT note. The older rules come from cyaenv of SE 4.0 SP2 (`COBDATA=pathname[:pathname]...`). So `with_cobdata` is right for UNIX.
   - Windows: HRENRHENVV01 of 2.1, 2.2, 2.2 U1 and 2.2 U2 says "COBDATA システムで使用するために予約されています".
   - The alphabetical list GUID-F0C24B4E (VC23U2) says "セミコロンで区切られます", naming no platform. The platform-specific pages win: keep `:` on UNIX.
6. cobconfig:
   - HRRTRHRTCF00 and HRRTRHRTCF01 (VC23U2): "COBCONFIG_ (Windows) または COBCONFIG (UNIX)". No default path on any 2.x page, so the SE 4.0 SP2 default `$COBDIR/etc/cobconfig` stays (configuration.rs).
   - Windows `COBCONFIG_` in HRENRHENVV01 of ED21-ED23U1, VC23U2, ED 3.0, 4.0 and 5.0; also ED50 HRRTRHRTCF01. `COBCONFIG` from ED 6.0 (HRENRHENVV01 and HRRTRHRTCF01 of 6.0-10.0).
   - VC23U2 HODD00COMP: a run-time error comes "COBCONFIG または COBCONFIG_ のどちらかの環境変数が設定されている" (Net Express coexistence). Which wins is not stated.
7. ASSIGN EXTERNAL: BKFHFHNAMES006 (VC23U2): "external-file-reference に 1 つ以上のハイフン (-) が含まれる場合は、最後のハイフンまでのすべての文字が無視されます". Same as 11.0, and as the IR does (cobaltite-ir files.rs:527).
8. Extensions: no 2.x page adds or changes an extension in mapping. Maximum name length 255 (BKFHFHNAMES002).
9. Mfextmap: same as 11.0 (BKFHFHNAMEU003, HRRTRHRTCF06 of VC23U2). Its entries are "environment variables" for mapping: 2.1 `BKFHFHNAME`, "「環境変数」には、外部ファイルマッパーを通して有効化された Micro Focus の拡張環境変数も含まれます".

**Changes for the implementer** (runtime-engineer, after T0243 in files.rs; Rust and Java together):
- A. Path lists (all procedures except OC 4.1 and 3.2; levels 11-24 all document `;`):
  - Code:
    - Stop refusing `;` in `mapping_value` (files.rs:2782) and in CobolFile.java:1586.
    - The mapped name becomes a list of candidates: the element replaced by each entry, the rest appended.
    - The open code picks the candidate by the BKFHFHNAMES009 notes. INPUT, I-O, EXTEND, CBL_OPEN_FILE: the first candidate where the file exists. If none has it: INPUT gives 35; I-O and EXTEND create in the first, when creation is allowed. OUTPUT, CBL_CREATE_FILE: the first candidate, or with SEARCHONCREATE=ON the first where the file exists.
    - handler.rs:113: accept SEARCHONCREATE=ON.
    - Only "not found" moves to the next path; any other error is returned.
  - Refuse, naming BKFHFHNAMES009:
    - lists in two elements of one name;
    - an empty entry that is not the last;
    - a trailing empty entry (it is in the manual's own example) is ignored, but refuse when the file is in no listed path and exists at the name without the list, since the empty entry may mean the current directory;
    - an entry with `.lbr` (BKFHFHNAMES010);
    - a candidate without a separator while COBDATA is set.
  - The same applies to mfextmap values.
- B. `:` is no separator at 16-18: dd_X=`d:x` on UNIX maps to the path `d:x`.
- C. DD_: no code change. Add the 2.3 pages to the doc comments of `MappingVersion::EveryElement` and `Procedure::told` (BKFHFHNAMEU002 VC23U2; HRENRHENVV01 2.1-2.3 U2; mgfile SE 4.0 SP2 for the order).
- D. COBDATA on Windows:
  - Refuse when COBDATA is set for MF:2.1, 2.2, 2.2U1 and 2.2U2, and for levels 16, 17 and 18 without a product (18 is 2.2U2 or 2.3). Name HRENRHENVV01 of that version ("予約").
  - 2.3, 2.3U1, 2.3U2: as now. UNIX: as now.
  - Needs the version in `with_cobdata` and in Java CobolFile.java:1378.
- E. COBCONFIG on Windows (configuration.rs:306 `file`; Java Cobol.java has no native cobconfig):
  - Levels 16-20 and their products read `COBCONFIG_`. If `COBCONFIG` is set too, or alone, refuse (HRRTRHRTCF01 VC23U2 names only `COBCONFIG_` for Windows; HODD00COMP shows both may matter).
  - Level 21 on (6.0): `COBCONFIG`. Levels up to 15: as now.
  - UNIX: unchanged.
- F. Recommended, for the PM to decide: an unmapped last element `$x` in a name with several elements (files.rs mapped_by, "None if dollar && elements.len() > 1 && is_last") is refused today. Under BKFHFHNAMEU002 (2.3 U2 and 11.0), only a name that starts with `$` and "少なくとも 1 個のバックスラッシュ文字を含む" loses its first element. A last element has no separator after it, so it stays "unchanged", as `$file1` alone does (HHFLCHNAME06). Proposal: keep `$x`.
- G. Docs (en, zh, ja) in the same commit:
  - execution.md:762: path lists, no longer refused.
  - execution.md:787: add the 2.3 pages.
  - The COBCONFIG_ and COBDATA notes.
  - The compatibility version table rows for file mapping 2.1-2.3.

**Tests that pin it** (each names its page IDs):
1. files.rs `MappingVersion` test: `of("2.1")`, "2.2", "2.2U1", "2.2U2", "2.3", "2.3U1", "2.3U2", "16", "17" and "18" give EveryElement (BKFHFHNAMEU002 of VC23U2).
2. Interp program at MF:2.3U2 on UNIX, dd_DIR=`<a>;<b>;` with the file only in `<b>` (BKFHFHNAMES009, HRFLRHEXFH29):
   - INPUT reads `<b>`;
   - OUTPUT writes into `<a>`;
   - with SEARCHONCREATE=ON in extfh.cfg [XFH-DEFAULT], OUTPUT overwrites `<b>`;
   - EXTEND appends to `<b>`;
   - with the file in neither: OPTIONAL EXTEND creates it in `<a>`, INPUT gives 35.
   - The same on Windows with `\`. The same programs in cobaltite-java tests/micro_focus.rs.
3. Each refusal of A driven by a program (two lists, empty middle entry, trailing empty with the file in the current directory, `.lbr`, COBDATA plus a candidate without a separator), message checked.
4. `:` stays a character at MF:18 on UNIX (BKFHFHNAMES009 of VC23U2, against system-reference-1-51 of 3.2).
5. COBDATA on Windows: MF:2.2U2 refused (HRENRHENVV01 of ED22U2), MF:18 refused, MF:2.3U2 used (HRENRHENVV01 of VC23U2).
6. configuration.rs path test:
   - Windows MF:2.3 with `COBCONFIG_=mine` reads mine; with `COBCONFIG` set, refused (HRRTRHRTCF01 of VC23U2, HODD00COMP);
   - Windows MF:6.0 reads `COBCONFIG` (HRRTRHRTCF01 of ED60);
   - UNIX MF:2.3 reads `COBCONFIG`, default `$COBDIR/etc/cobconfig`.
7. DD_ at MF:2.3U2 on UNIX: `dd_` wins over `DD_`, and `DD_` alone maps (mgfile SE 4.0 SP2; HRENRHENVV01 of VC23U2).
8. If F is taken: MF:2.3U2, 'A/$X' with nothing set opens "A/$X" (BKFHFHNAMEU002, HHFLCHNAME06 of VC23U2).
9. EXTERNAL `a-b-c-defg` at MF:2.3U2 maps by `defg` (BKFHFHNAMES006 of VC23U2).

Open:
- The English 2.3 pages were not found: the Wayback CHMs are cut off. The Japanese 2.3 U2 Eclipse pages carry Windows and UNIX, which is enough.
- Google and DuckDuckGo: captchas, not passed.

## Notes for others
- 2026-12-25 12:20 pm: f3d9a61dc verified; docs/reference only; ready-to-merge. Change F decided: follow BKFHFHNAMEU002/HHFLCHNAME06 (keep an unmapped last $x element). Code A-G -> T0499.
- 2026-12-25 12:55 pm: merged in batch 257 (main d2e1916dd).
