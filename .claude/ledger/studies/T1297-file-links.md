# T1297: forms for links to files, commits and names (author of 7a, 2027-01-01)

All GET; null is "not known"; 404 has {error, message}.

1. `/api/resolve?of=T1310&w=emit.rs:120&w=B309&w=…` (at most 200 words) → `{ words: { "<word as given>": Target[] } }`. `[]` = plain text; several = let the user choose. `of`: the issue or task in whose text the words stand; its worktree and branch are looked at when a path is not on main.
   - Target = `{ kind, to, label, … }`; `to` is the address in our screens: `/issue/T1310`, `/task/T1268-2`, `/pages/<path>#<heading or row>`, `/file?path=…&rev=…&of=…&line=120`, `/commit/<sha>`.
   - kind `issue` (deliveries too) or `task`: id, title, state, category; `page`: path, heading; `row`: id, path of its table; `commit`: id, subject, at; `file`: path, line, last_line, rev (null: main or the disk of the ledger), where: main | disk | branch | worktree | log | reference.
2. `/api/file?path=…&rev=…&of=…&from=1` → `{ path, where, rev, commit, size, lines, from, to, text, more, binary, page, change: {commit, at, subject} | null, note }`. At most 2,000 lines or 512 KB from line `from`; more: from = to + 1. page: its address in 知识. text null with the reason in `note` for a binary file and for reference/.
3. `/api/commit/<sha>?path=…` → `{ id, short, at, subject, message, on_main, parents[], files: [{ path, was, change: added|changed|deleted|renamed, added, deleted }], diff, more }`. diff at most 512 KB; with path only that file.

New routes of the screens: `/file`, `/commit/$sha`. `web/src/names.ts` (same author): `candidates(text) → [{ word, index }]`, the words worth asking for. ledger.py answers the same.
