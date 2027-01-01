# The evening of the switch

From the files of the ledger to the PM service (DESIGN.md, 11.5 to 11.8). **Only after the user has said yes.** The PM gives all commands, in the main checkout, `~/Workspaces/koopa-rs`. The service is away for 15 to 30 seconds, and for 4 minutes when the machine has a load of 30; no agent has to stop.

Each block can be given in a new shell. When a command does not show what stands under **Shows**, do what stands under **Else**, and go on only after it.

## 1. Before

**1.1 A 推送 is just done**, and the files say so. As long as an issue is joined and not pushed, the service writes the files and does not commit them.

- `it/B###.md` has the lines of the delivery under `## Tasks`, `gates.tsv` its passes; each of its issues has `batch: ###` and `state: merged`.
- Nothing is joined for the next one yet; `git status` shows no change in `.claude/ledger` which is not committed.
- The machine is quiet: `uptime` shows a load below 8. The PM gives out nothing new, and as few agents as possible are at work. Meanwhile the pages say 服务没有回应 or stay as they are, `pm` waits for the service, and a run which asks for a test machine waits too. Nothing is lost.

**1.2 The programs.** The branch `t1297-all` has `tools/pm`, with `people.toml`, and is merged into `main`. It does not have the texts yet which send the agents to `pm`: its commit "The texts for the PM service wait for the switch" holds them back.

```
tools/pm/install.sh
tools/pm/pm hello pm
```

- **Shows**: `pm-server answers, and pm-pool-report was started again after it`; then the token of the PM.
- **Else**: it says why, and the version of before runs on. Its last words: `journalctl --user -u pm-server -n 50`. No switch on this evening.

**1.3 The files and the service say the same.**

```
curl -s 127.0.0.1:8766/api/backlog | python3 -c 'import json,sys
for n in json.load(sys.stdin)["head"]["notices"]:
    if n["code"] in ("file_ahead","file_behind","no_task_begun"): print(n["item"], n["text"])'
python3 tools/pm/compare.py --live; tail -1 ~/.cobaltite/pm/compare.tsv
```

- **Shows**: no notice; and a line of the last minute with 0 in its second column. `switch` reads this line, and refuses when it is not clean or older than an hour.
- **Else**: settle each notice in the file of the issue, above all one which waits for the merge while a review is open: after the switch its agent cannot pass that review. Of a difference the PM knows the cause, and gives it to `switch` in section 3: `--explained "<cause>"`. Or there is no switch.

**1.4 The table**, from a copy, so that the service goes on:

```
rm -rf /tmp/switch && mkdir -m 700 /tmp/switch &&
  cp "$(ls -t ~/.cobaltite/pm/backup/*.db | head -1)" /tmp/switch/pm.db &&
  ~/.cobaltite/pm/bin/pm-server switch-table --db /tmp/switch/pm.db --to /tmp/switch/table.tsv
```

- **Shows**: `/tmp/switch/table.tsv: fill the column user …`
- **Else**: no backup is there: `ls ~/.cobaltite/pm/backup`; one is made each hour in which something was changed.

## 2. The table

| `state` | What the PM fills in |
| --- | --- |
| `over` | Nothing: the past |
| `todo`, `doing`, `returned`, `review` | The member who goes on, where an agent is at work now; else `nobody`, and a dispatch follows. One task for each member (`tools/pm/people.toml`), and only a role which the type names. The last column is what a dispatch would refuse. A task which was begun stays 进行中 with `nobody` too, but the first page does not name it under 正在做, and the time line ends there: give each running agent its member |
| `through` | `commit`: by which the issue was joined, in `main`. Empty: not there yet, or a review is still open |

The commits of all branches which are joined as they are. `N` is `main`. An issue which is joined for the next delivery keeps an empty commit: else the service would not commit the ledger until that one is pushed. The PM says `pm joined` for it when that merge is final:

```
T=/tmp/switch/table.tsv; N=main
for i in $(awk -F'\t' '$5=="through"{print $1}' $T); do
  b=$(sed -n 's/^branch: *//p' .claude/ledger/tasks/$i-*.md)
  c=$(git rev-parse -q --verify "${b:-none}^{commit}") && git merge-base --is-ancestor $c $N &&
    sed -i "s/^$i\t\t\t\tthrough\t\t/&${c:0:12}/" $T || echo "$i: by hand"
done
awk -F'\t' '$5!="over" && $5!="through" && $6=="" {print "who goes on? " $1, $2, $3}' $T
```

- **Shows**: only the issues to be looked up by hand, and who is still missing.
- **By hand**: `git log --oneline $N --grep '^Join .*T1144'` names the commit of the join. It goes into the column `commit`; when there is none, the issue is not joined, and the column stays empty.

## 3. The moment

```
T=/tmp/switch/table.tsv; N=main
systemctl --user stop pm-server
~/.cobaltite/pm/bin/pm-server switch --from $T --next $N > /tmp/switch/tokens; grep -v '"token"' /tmp/switch/tokens
```

- **Shows**: `the last comparison is clean`, `the service rules the ledger now …` and `pm-compare.timer: disabled`. The file has a line for each member who goes on.
- **Else** nothing was changed, and it names every line which does not fit. **The server is started again first**: `systemctl --user start pm-server`. Then mend the table and do this block once more:

| It says | Do |
| --- | --- |
| `the table has no such line`, `is not so any more` | An agent went on meanwhile: 1.4 again, and the names and commits of before into the new table |
| `who goes on?` | A member, or `nobody` |
| `There is no user …` | The name is not in `people.toml`: `tools/pm/pm team` has the ids |
| `The comparison with the files …` | 1.3 again; when the PM knows the cause of what is left, `--explained "<cause>"` behind `--next $N` |
| `is not through: … is in review` | Take the commit out of that line |
| `is not in next` | The commit is not in `$N`: look it up again |
| `The files of the ledger still change` | Somebody writes: wait, then once more |

**The server with its files**, only after the switch was done:

```
u=~/.config/systemd/user/pm-server.service
sed -i '/^ExecStart=/{/ --write-ledger yes/!s|^ExecStart=[^ ]*/pm-server|& --write-ledger yes|}' $u &&
  grep -E '^ExecStart=.* --write-ledger yes( |$)' $u &&
  systemctl --user daemon-reload && systemctl --user start pm-server && sleep 3 && tools/pm/pm wake | head -5
```

- **Shows**: the line `ExecStart=…` with the option, once; then `wake` without a line `SWITCH` or `FOREIGN`.
- **Else**: `SWITCH … writes none of its files`: the option is missing; put it into the line `ExecStart=` by hand, then the last line of this block. The server does not start: `journalctl --user -u pm-server -n 50`, and section 5.

## 4. After it

```
W='The texts for the PM service wait for the switch'
git revert --no-edit $(git log -1 --format=%h --grep "$W") && git diff --stat .claude/ledger/tasks | tail -1
```

- **Shows**: the texts in a commit; what `main` changed in them meanwhile is kept. And only issues of the table with a difference, in `updated`, the order of `depends`, and `progress`.
- **Else**: a conflict: `git revert --abort`, and put the texts in by hand from the parent of that commit; the service does not wait for it. Another issue differs: look at it with `git diff`, before anything is committed.

1. Each running agent gets its line of `/tmp/switch/tokens`, as `tools/pm/pm -t <token> brief`. Then `rm -r /tmp/switch`: the tokens stand in it.
2. The Sprint of the day goes on with its issues, from `sprint: <day>` in their files. Its goal is not taken from `sprints/<day>.md`: `tools/pm/pm -t <token of the PM> sprint goal <day> "<goal>"`.
3. The user gets the screens on the real service, at the address he knows: `tools/pm/web/dev/release.sh` (after `npm ci` in `tools/pm/web`) makes them, the trial at 8774 is ended, then `python3 /home/demo/tmp/pm-screens/live/web/dev/real.py --port 8774 --api 8766 --told ""`.
4. The board of 8765, `gate.py list`, `json`, `check`, `push`, `wake.py`, `progress.py` go on, on the export. `gate.py submit`, `pass`, `return`, `new-task.py`, `review.py` and `batches.py` refuse and name `pm`.
5. A new version is put in place by `install.sh` as before; it keeps `--write-ledger yes`.

## 5. The way back

It keeps everything that was done meanwhile: the files have it, and `pm/` what they have no place for. Half a minute.

```
u=~/.config/systemd/user/pm-server.service
systemctl --user stop pm-server
~/.cobaltite/pm/bin/pm-server switch-back &&
  sed -i '/^ExecStart=/s| --write-ledger yes||' $u && ! grep -E '^ExecStart=.* --write-ledger' $u &&
  systemctl --user daemon-reload && systemctl --user start pm-server && echo "the files rule"
```

- **Shows**: `pm-compare.timer: enabled`, `the files rule again …`, or after a killed switch `a switch had been stopped on its way …`; at the end `the files rule`.
- **Else** the service still rules, and needs its option: **start it as it is**, `systemctl --user start pm-server`. It names the files which somebody changed by hand: take each change over with `pm`, or throw it away (`git diff <file>`), wait a minute until the file is written, then this block once more.

Then what goes with the service, when the texts of section 4 were put in:

```
m=$(git log -1 --format=%h --grep 'The texts for the PM service wait for the switch')
git revert --no-edit $m
git add .claude/ledger/pm .claude/ledger/tasks .claude/ledger/*.tsv && git commit -m "Ledger: back from the PM service"
```

- **Shows**: the texts as they were, in a commit; and a commit with the files as the service left them.
- **Else**: a conflict in the revert: `git revert --abort`, and bring back the skills one by one with `git checkout $m^ -- .claude/skills .claude/agents .claude/ledger/README.md`.

1. **Each running agent is told**: write into the files again, with `gate.py`, as its text said before; its token is of no use any more. What it handed over with `pm` stands in the files.
2. For the next switch the block of section 4 is given again: it takes back the newest of these commits. A member who still has a task from the last switch gets `nobody` in the table, and goes on with its old token.
