# T1297 review 1: answers

Design 43ec86f64 returned with 20 points. Answers refer to sections of `tools/pm/DESIGN.md` on branch t1297-pm-service. Checked by reading; there is no code yet.

## Decisions

| Decision | Done |
| --- | --- |
| No limit of the team; no Unix account; AOE and AOV go with the Gantt; built on the development machine; daily copy to S3; section 15 dropped | 1, 2.2, 11.6, 11.9, 12. `team_full`, `team_max` and their permission are gone |
| No login; the PM session registers itself; one line on what is not protected | 2.4 |
| Slice 1 cut down, 1a cut in two | 13: 1a data and history, 1b users and rules |

## Points

| No. | Answer | Where |
| --- | --- | --- |
| 1 | Without `-t` only reading. There is no stored token at all, so there is nothing to fall back to | 2.4, 8, test "No token" |
| 2 | Mapping by task, step and duty, with the tasks in work whose next step has no gate line. Counted again: 15 of 25 (the review: 16) | 11.2 |
| 3 | Only writing scripts are refused; a table says when each reading one goes. `burn.py` writes `burn.tsv` and `burn.svg` for the board: these two stay writable. Found besides: `network.js` and `flow.py` do not know the state `done`, so the export writes `merged` | 11.6, 11.7 |
| 4 | Folders too. Tried: `sed -i` changed a file of mode 444, and failed with the folder at 555. Hashes compared every minute for 8 hours, then hourly; test with three writers | 11.5, 12 |
| 5 | `show` prints the version; `version_missing`; `--append` | 4.3, 7.4, 8.1 |
| 6 | Same user, run and step, `token: null`, "given once"; `pm resume --new` for a new token | 7.4 |
| 7 | Figures with thresholds, nothing refused; `begun_limit` and `nobody_free` are gone; dispatch takes a free user, then adds one. After z: aa; after 22 signs: 甲2 | 6.2, 2.1, 2.2 |
| 8 | `NOBODY` | 6.1 |
| 9 | Each rule has a line: rule, warning, point to confirm, or "stays in the README" (only the five questions). After the user's decision split into sprint and delivery | 4.4, 4.5 |
| 10 | Template `delivery` shown; `apart_in_tasks` compares with the duties in all its tasks | 5 |
| 11 | Step state "code submitted" (`written = true`). Counted again: 12 open tasks have progress 60 or more and no submitted code (the review: 13 change) | 6.1, test "Points" |
| 12 | Rules and codes for each | 4.6, 4.3 |
| 13 | Table of all changes of a step, with `blocked` | 4.1 |
| 14 | Who may return, who gets the step, when the author of the code is free | 4.2, 2.2 |
| 15 | `finished` in `agent-<id>.meta.json`; the state of the step tells waiting from gone; a waiting test run is no silence | 2.3 |
| 16 | Each pass rebuilds the tables of the files; team, mapping, settings, goals, test runs and tokens belong to the service; `import_key` keeps the ids | 11.4 |
| 17 | Group "已开始，不在当前 Sprint", first in the backlog. Begun without a batch on this day: only T1297 | 9.1 |
| 18 | Closed tasks without gate lines get no steps; a place for each field; both sections kept; code blocks known. Overlaps counted again: 28 pairs, 18 of them of different tasks (the review: 11; its way of counting is not known to me) | 11.1, 11.3 |
| 19 | `helper` submits its own step; author roles for each template; role `web-engineer` | 2.6, 5, 2.5 |
| 20 | New basis and hours | 13 |

## Added afterwards by the user

| Addition | Where |
| --- | --- |
| Cost, test machines with a queue, load, productivity without ranking; raw data from slice 1 on | 6.3 to 6.6, 9.8 to 9.11, 13 |
| Sprint of one day and delivery as two things; process coach and proposals | 4.4 to 4.6, 9.1, 9.2, 9.7, 11.1 |
| Comments with mentions, editing, the user's word | 4.7, 9.3 |

## Not proved

- `finished` in the file of an agent and the usage in transcripts are what stands on this disk today, no documented interface of Claude Code. Usage was counted for three transcripts by a script.
- The time in which the mirror rebuilds all tables is an assumption; 1c measures it.

## Round 2 (commit 724618c8d)

| Point | Answer | Where |
| --- | --- | --- |
| Merge with a read-only ledger folder fails half done | Only `tasks/` and `tasks/done/` are locked; exported files of the top folder are 444, and a change there is found, not refused; test "Merge after the switch" | 11.5, 12 |
| `pm check --push` before `git push` | Tests all for which `delivery push` can refuse | 4.5, 8.2, 12 |
| `claim_overlap`, `depends_open` | Authors only; `claim_overlap` only for steps in `change_files` | 4.3 |
| `joined_commit` in the mapping table | Asked for each task in `merge-queue` | 11.2 |
| Export commits pause | From the last join, at the latest from the opening, until the push or giving up | 11.7 |
| Numbers after a restore | Above the highest of database, export and last commit | 11.9 |
| Agents test screens with test data only | `--test-data`, port 8767; the test refuses other data | 2.4, 12 |
| Mirror and sprint goal | Goal and result belong to the service; no pass writes over them | 11.4 |
| References in 7.3 | 4.3 and 11.4 | 7.3 |
| Slice 1 smaller | Six cuts; table of what slice 1 has | 13 |

Differs from the list of the PM: `FOREIGN` and `BACKUP` stay in `pm wake` in slice 1, because the hash check of 11.5 and a failed backup are told there.
