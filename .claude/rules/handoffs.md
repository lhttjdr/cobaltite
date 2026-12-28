# Handoffs between agents

When work passes between agents (PM → specialist, specialist → PM, session → session, SendMessage), pass the essentials, not the context. Every token handed over fills the receiver's context and stays there.

## Send

- Only what the receiver needs to act: goal, task id, worktree, starting files, facts already established (with page IDs), what is ruled out, definition of done.
- Point, do not paste: give paths (`tasks/T0007-….md`, `docs/using/input/README.md#…`, `file.rs:120`) and commit ids instead of their content. The receiver reads what it needs.
- No transcripts, no full logs, no long tool output, no history of how a fact was found. State the fact and where it is recorded.
- No content of other tasks unless this task depends on it; then one line and the path.

## Report back

The final message of an agent is a summary in this shape, at most about 16 lines:

```
T0007 <state: review | blocked | handed back>
Done: <what changed, 1–3 lines>
Commits: <sha …> in <branch>
Tests: <command scope> → <passed>/<total>, <failures if any>
Docs: <files, or none>
Affected: <programs which ran before and now stop or give another result, and the page of docs/using which says who, old and new, and what to do | none, and why>
Time: <minutes this session>, progress <n>%
Open: <what is left or blocked, and why>
Needs: <decision or help from the PM/user, or none>
Details: tasks/T0007-….md (log, Result)
```

- `Affected` is never left out for a change of code: a report without it, or with an effect that docs/using (en, zh, ja) does not tell with a tested example, goes back without a review.
- Details belong in the ledger task file (Log, Result), written as you go; the message points there.
- Test output: the counts and the failing test names with the one or two lines that matter, never the whole log.
- Research: the conclusion and the page IDs; the search record goes to `docs/evidence/README.md`.

## Relay (PM)

- Pass on only the part that concerns the receiver, rewritten as a short note with its source path. Never forward one agent's report whole to another.
- Keep your own context lean too: read task files for the lines you need (state, Result, Notes), not whole logs.
- Reports to the user: the summary, not the agents' messages.
