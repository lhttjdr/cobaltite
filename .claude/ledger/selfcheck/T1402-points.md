P1 Does `releases/MF.toml` give `checked = { storage = "<page IDs>" }` to VC-8.0, VC-9.0 and VC-10.0, naming pages that were read in that release, and to no other release?
P2 Is it said (dialect-versions.md) that the Japanese 10.0 pages are the files of 8.0, and what the 10.0 entry rests on instead (9.0, 12.0, the change notes)?
P3 Are the four tests turned to the new list: releases.rs, the options dump hashes (only lines of storage_checked at 8.0 to 10.0 and LEVEL-22, 23 change; each read), project tests.rs:522, help.rs with main.rs help text?
P4 Is there a test which runs a program at MF:VC-9.0 without --rules in run, compiled and Java, shows layout offsets and graph offsets, and check without the warning; also 8.0, 10.0 and MF:LEVEL-22, LEVEL-23?
P5 Do 3.0 to 7.0 and LEVEL-19 to 21 still refuse, with a test at one of them, and does the message list the releases in order?
P6 Do the tests of the refusal in graph, backend and language server still use a release which is refused (3.0)?
P7 Do README, compatibility README (both places), dialect-versions.md and using/strict.md say the same list in en, zh and ja, and does no page still say that 8.0 to 10.0 need --rules?
P8 Does the guide or the commit say that graph ids of group parameters of methods and keys of an index can change at these releases (Affected)?
P9 results.tsv and three_ways: are programs which now run at 8.0 to 10.0 told (Changed-results), and the three_ways line at `ways.rs:672` still right?
