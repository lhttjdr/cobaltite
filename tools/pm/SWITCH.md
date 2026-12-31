# The evening of the switch

From the files of the ledger to the PM service (DESIGN.md, 11.5 to 11.8). **Only after the user has said yes.** All commands run in the main checkout, `~/Workspaces/koopa-rs`, by the PM. The service is away for about 15 seconds; no agent has to stop.

## Before, in this order

1. A 推送 is just done: as long as an issue is joined and not pushed, the service writes the files and does not commit them.
2. `tools/pm`, with `people.toml`, is merged into `main`. Then the programs, from there: `tools/pm/install.sh`. It takes a minute, keeps the old ones when the new ones do not answer, and voids tokens the first time. After it: `tools/pm/pm hello pm`.
3. The files and the service say the same. Settle in the files what this names, above all an issue which waits for the merge while one of its reviews is open: after the switch that review can be passed only on the board.

   ```
   curl -s 127.0.0.1:8766/api/backlog | python3 -c 'import json,sys
   for n in json.load(sys.stdin)["head"]["notices"]:
       if n["code"] in ("file_ahead","file_behind","no_task_begun"): print(n["item"], n["text"])'
   python3 tools/pm/compare.py --live
   ```

   The last line of `~/.cobaltite/pm/compare.tsv` has 0 in its second column, or the PM knows the cause of each. `pm-server switch` does not look at it.
4. The table, from a copy, so that the service goes on:

   ```
   mkdir -m 700 /tmp/switch && cp "$(ls -t ~/.cobaltite/pm/backup/*.db | head -1)" /tmp/switch/pm.db
   ~/.cobaltite/pm/bin/pm-server switch-table --db /tmp/switch/pm.db --to /tmp/switch/table.tsv
   ```

## The table

| `state` | What the PM fills in |
| --- | --- |
| `over` | Nothing: the past |
| `todo`, `doing`, `returned`, `review` | `user`: the member who goes on where an agent is at work now; else `nobody`, and a dispatch follows. One task for each member, and only a role which the type names. The last column is what a dispatch would refuse |
| `through` | `commit`: by which the issue was joined, in the branch of the newest open delivery. Empty: not joined yet, or its review is still open |

The commits of all branches which are joined as they are; the others are named, and looked up by hand:

```
T=/tmp/switch/table.tsv N=batch310     # the branch which has all joined issues
for i in $(awk -F'\t' '$5=="through"{print $1}' $T); do
  b=$(sed -n 's/^branch: *//p' .claude/ledger/tasks/$i-*.md)
  c=$(git rev-parse -q --verify "${b:-none}^{commit}") && git merge-base --is-ancestor $c $N &&
    sed -i "s/^$i\t\t\t\tthrough\t\t/&${c:0:12}/" $T || echo "$i: by hand"
done
```

## The moment

```
systemctl --user stop pm-server
~/.cobaltite/pm/bin/pm-server switch --from /tmp/switch/table.tsv --next $N | tee /tmp/switch/tokens
```

- **It refuses, and nothing is changed**: it names every line which does not fit. An agent went on meanwhile: `switch-table --to …` again (without `--db`, the server is stopped), put the names in, once more. It takes too long: `systemctl --user start pm-server`, and another evening.
- **It says "the service rules the ledger now"**:

```
u=~/.config/systemd/user/pm-server.service
sed -i 's|^ExecStart=.*/pm-server$|& --write-ledger yes|' $u && grep -- --write-ledger $u
systemctl --user daemon-reload && systemctl --user start pm-server
tools/pm/pm wake
```

## After it

1. Each running agent gets its line of `/tmp/switch/tokens`: `tools/pm/pm -t <token> brief`. Then `rm -r /tmp/switch`: the tokens stand in it.
2. Merge the texts for the time after it: `git merge t1297-texts`.
3. `git diff --stat .claude/ledger/tasks`: only issues of the table differ, in `updated`, the order of `depends`, and `progress` where the tasks say something else.
4. The board of 8765, `gate.py list`, `json`, `check`, `push`, `wake.py`, `progress.py` go on, on the export. `gate.py submit`, `pass`, `return`, `new-task.py`, `review.py` and `batches.py` refuse and name `pm`.
5. A new version is put in place by `install.sh` as before; it keeps `--write-ledger yes`.

## The way back

It keeps everything done meanwhile: the files have it, and `pm/` what they have no place for. About 15 seconds.

```
systemctl --user stop pm-server
~/.cobaltite/pm/bin/pm-server switch-back
sed -i 's| --write-ledger yes||' ~/.config/systemd/user/pm-server.service
systemctl --user daemon-reload && systemctl --user start pm-server
```

- The switch was killed on its way (`SWITCH` in `pm wake`, scripts refuse): the same commands open the files again.
- A file changed by hand stops it, with its name: take the change over or throw it away first.
- At the next switch a member who still has a task from the last one gets `nobody` in the table, and goes on with its old token.
