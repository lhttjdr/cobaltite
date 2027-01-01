# How the user wants work done

- **Do independent items in parallel**, and batch fixes before testing; do not waste time on test runs.
- **Progress reports (进度)** in Chinese, with percentages, actual time without downtime, and an expected finish: skill `progress`. Retrospectives compare estimate with actual so that estimates improve (`.claude/ledger/estimates.md`).
- **Progress reports with the Scrum events:** a report to the user (percentages, what changed, blockers, load, cost) comes at each of the two Daily Scrums and at the KPT, at each delivery push, and when the user asks; the 15-minute wake patrol is an internal impediment check and is not reported unless a decision for the user is needed (user 2027-01-01, merging the 30-minute report into the events).
- **Cost is the PM's job:** machines only while used, ended as soon as nobody uses them, the day's money planned (skill `ec2-round`); before asking the user for more than the limits, state the expected hours and cost. Every progress report and delivery report states the cost used: machines in USD against the limit and tokens, by task; tokens stay counts, no guessed price (user, 2027-01-01).
- **No idle while a batch is tested:** the next work is implemented while the current batch runs its final test; new worktrees branch from the tip of the batch, which is not in main yet (user, 2026-12-29).
- **Keep the old wish tasks open:** they stay open and are not proposed for closing again; report the open count as it is (user, 2026-12-30).
- **The PM never blocks its own thread:** a command which may take more than a few seconds runs in the background, and the PM never sleep-waits in the foreground; it stays responsive and answers the user meanwhile (user, 2026-12-22).
- **What the PM learns about managing becomes a skill** in `.claude/skills`, with its figure, threshold and action, and a script where it can be computed; a skill its figures contradict is changed (user, 2026-12-29).
- **Every message to the user** is in Chinese and in plain words.
- **Coordination** goes through the PM agent and the work ledger `/home/demo/Workspaces/koopa-rs/.claude/ledger/` (see its README).
- **The project is called Cobaltite**, never "Cobalt". The folder stays `koopa-rs`: do not suggest renaming it. Before publishing, remind the user to check the EU (TMview) and Japan (J-PlatPat) trademark registers.

## This machine

- Never touch `C:\--BUNNY--`: no listing, sizing, reading or deleting. Exclude it from every scan. `C:\c` is a symlink to `C:\`, so recursive scans of `C:\` count twice.
- cobc 3.2: `C:\DevKit\msys64\ucrt64\bin\cobc.exe`, not on PATH (outside MSYS2 it needs `COB_CONFIG_DIR`). The GnuCOBOL test suite sources, `tests/testsuite.src/*.at`, are in `C:\DevKit\gnucobol-3.2_win`.
