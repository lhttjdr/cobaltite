# EC2 build machine: who uses it

One Spot box (`C:/Users/lhttjdr/.cobaltite/ec2/box.sh`). Before using it, add a line under "In use";
when finished, delete your line. Terminate the box (`box.sh down`) only when "In use" is empty after
your line is gone and `box.sh run 'pgrep -x cargo'` prints nothing. Lines older than 3 hours are
stale: check with `pgrep` before trusting them.

## In use

(format: `- T0007 runtime-engineer since 2026-12-21 22:15: cargo test -p cobaltite-interp`)

## Log

(append: `- 2026-12-21 23:02 T0007 up|down|used <minutes>`)
- 2026-12-21 pcw-directives used 10
- 2026-12-21 pcw-guibase used 40
- 2026-12-21 22:20 merge-m86b (batch 186) used 30
- 2026-12-21 22:49 T0006 up
- 2026-12-21 22:49 java-sample up (i-089187139cfac84b2)
- 2026-12-21 22:54 java-sample used 5 (cold release build of cobaltite-cli 42 s; box left up: T0006 in use)
- 2026-12-21 22:56 T0032 used 10
- 2026-12-21 23:29 T0058 used 6
- 2026-12-21 23:44 merge-187 (batch 187) used 5 (green, main 4887141e7 pushed; box left up: T0006/T0037 in use)
- 2026-12-21 23:46 T0058 used 4
- 2026-12-21 23:47 T0037 used 50 (box left up: T0006 in use)
- 2026-12-21 23:50 T0058 used 2
- 2026-12-21 23:54 T0006 used 60
- 2026-12-21 23:55 T0006 down (In use empty, no cargo)
- 2026-12-22 00:00 merge-188 up (i-0901019dfcf7ce0cd)
- 2026-12-22 00:04 T0059 used 10 (box left up: merge-188 in use, cargo running)
- 2026-12-22 00:06 merge-188 (batch 188) used 10 (red: dialects micro_focus_managed_by_level, from T0037; main untouched; box left up: T0006 in use)
- 2026-12-22 00:15 T0059 used 6 (box left up for others)
- 2026-12-22 00:18 T0006 used 14 (box left up: T0037 in use)
- 2026-12-22 00:19 T0037 used 12 (batch 188 fix); down (In use empty, no cargo)
- 2026-12-22 00:25 T0109 up (i-0ae969dda972b4c2e)
- 2026-12-22 00:47 T0109 used 23 (registration line was lost: sed anchor on a removed line); down (In use empty, no cargo)
- 2026-12-22 00:54 merge-188 up (i-0a5d884185765021c)
- 2026-12-22 01:00 merge-188 (batch 188 rerun) used 12 (green, main 947c9d18e pushed); down (In use empty, no cargo)
