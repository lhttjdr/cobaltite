---
id: T0254
title: Micro Focus directives - parameters in apostrophes as well as quotation marks?
owner: manual-researcher
priority: high
size: S
estimate_h: 0.3
actual_min: 9
progress: 100
started: 2026-12-23 04:21
finished: 2026-12-23 04:30
state: merged
worktree:
branch:
depends: []
claims:
  - docs/evidence.md section mf-directive-quotes
evidence:
  - SE 4.0 SP2 ja cyadir.htm (key to directives), cycomp.htm 6.5.1, cycobc.htm 10.2.2
  - VC 12.0 en lEF4ca4sYyeWktZC6C4gow (Key to Compiler Directives)
  - VC 8.0 ja HRCDRHCDIR0X, HHBUCHCOMP08, BKCYCYCOBCUSCO, BKCYCYFLAGS001F003
  - ED 2.3 ja HHBUCHCOMP08, HHBUCHCOMP0A; ED 3.0 ja HHBUCHCOMP08, BKCYCYCOBCUSCO
commits: []
updated: 2026-12-23 04:30
---

## Brief
May an MF directive parameter be enclosed in apostrophes as well as quotation marks (OOCTRL'-W', CURRENCY-SIGN'92', REMAINDER'2'), in cob -C, $SET and cobol.dir? Does APOST/QUOTE change this? Research only; evidence.md section only if the PM asks.

## Time
- 2026-12-23 04:21 → 04:30 manual-researcher (9 min)

## Log
- 2026-12-23 04:21 manual-researcher: started; task file created.
- 2026-12-23 04:24 manual-researcher: SE 4.0 SP2 ja cyadir/cycomp/cycobc (local, CP932) read: directive params only in " " or ( ); = only on the cob command line.
- 2026-12-23 04:26 manual-researcher: VC 12.0 en lEF4ca4sYyeWktZC6C4gow; amc VC80 HRCDRHCDIR0X/HHBUCHCOMP08/BKCYCYCOBCUSCO/BKCYCYFLAGS001F003; amc ED30 same pages; ED 2.3 ja HHBUCHCOMP08/0A/09 (local): same answer.
- 2026-12-23 04:28 manual-researcher: no NAME'param' directive example in any local MF manual (grep VC 8.0/12.0 en, SE 2.2, OC 4.1, old manuals). amc VC23/ED23 paths 404; microfocus.com 403. Progress 100 (all sources of the brief searched).

## Result
Conclusion: NOT accepted (no manual documents it). Directive parameters are delimited only by quotation marks " " or parentheses ( ). The = form is allowed only in cob command-line options (cob maps it to (…)), never in $SET or directive files. No manual names the apostrophe as a directive-parameter delimiter, and no example uses one. APOST/QUOTE change only the figurative constant QUOTE (and literal delimiters), not the directive syntax.
- VC 12.0 en lEF4ca4sYyeWktZC6C4gow: "Parameters for directives are shown in quotation marks (" "), although you can use parentheses instead unless otherwise stated." The same text is in VC 8.0 ja HRCDRHCDIR0X, SE 4.0 SP2 ja cyadir.htm, and OC 4.1 / SE 1.0–2.2 cyadir.htm. The SE versions add "On UNIX, the equals sign (=) can be used as an alternative".
- VC 8.0 ja HHBUCHCOMP08 ($SET): only "parameter" or (parameter); "parameter の前に等号 (=) を付けることはできません". ED 2.3 ja and ED 3.0 ja HHBUCHCOMP08 say the same, and require 二重引用符 for a parameter with spaces.
- SE 4.0 SP2 ja cycomp.htm 6.5.1: the format is -flag [no]keyword["parameter"], with the forms "parameter" | =parameter | (parameter). It also says "$SET 文、または DIRECTIVES ファイルに … 二重引用符 (" ") またはかっこのどちらかで囲む形式にする必要があります".
- VC 8.0 ja BKCYCYCOBCUSCO (cob option syntax): apostrophes appear only as quoting of a whole cob option parameter ("parameter を単一引用符 (') または二重引用符 (") で囲んでください"). It also says "cob コマンドでは、オプション内に使用された単一引用符および二重引用符は … 同じように扱われます" (command line, cobopt, COBOPT). No page says whether cob strips the inner apostrophes of OOCTRL'-W' before the compiler gets it. This point is unclear, so nothing rests on it.
- ED 2.3 ja HHBUCHCOMP0A: directive files (and cobol.dir, HHBUCHCOMP09) use the same directive syntax. Nothing is said about apostrophes.
Tests to pin these conclusions:
- OOCTRL'-W' is refused in $SET (HHBUCHCOMP08, lEF4ca4sYyeWktZC6C4gow), in a directives file or cobol.dir (cycomp 6.5.1, HHBUCHCOMP0A), and in -C (BKCYCYCOBCUSCO).
- The "..." and (...) forms are accepted everywhere.
- The = form is accepted only on the command line.
- APOST does not change how directives are parsed (HRCDRHCDIR0X).
Searched without result:
- microfocus.com HRCDRHCDIR0W/0X: 403.
- amc VC23/ED23 paths: 404.
- Rocket community post 914: it shows single quotes only around a whole option, never NAME'value'.
- A web search.
The evidence.md section is not written yet; the PM asks for it if it is wanted.

## Notes for others
- 2026-12-23 04:28 pm: closed (research, no commits). PM reading for T0255: VC 8.0 ja BKCYCYCOBCUSCO says cob treats single and double quotes alike in options from the command line, cobopt and COBOPT, so apostrophe-quoted directive parameters given to cob (-C, COBOPT, cobopt) are taken as quoted; in $SET, DIRECTIVES files and cobol.dir only " " or ( ) (cyadir, HRCDRHCDIR0X, HHBUCHCOMP08, cycomp 6.5.1) and apostrophes are refused. T0255 writes the evidence.md section mf-directive-quotes from this Result.
