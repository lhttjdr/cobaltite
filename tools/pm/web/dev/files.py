"""files.py: what the texts of issues and tasks name, and the files and commits behind it (studies/T1297-file-links.md), until the service answers.

A path is never opened as it was asked for. It is looked up in lists: what git tracks on main or in the branch of an issue, what lies in the
ledger or in a worktree and is not ignored, and those logs of the pool which one of our texts names. Text comes without private words and keys."""
import bisect, fnmatch, os, re, subprocess, threading, time
from urllib.parse import quote
from knowledge import LEDGER, headline

LINES, BYTES, WORDS, FITS = 2000, 512 * 1024, 200, 100
SECRET = re.compile(r"(?:^|/)(?:\.env(?:\..*)?|[^/]*\.(?:pem|key|p12|pfx|jks|keystore)|id_(?:rsa|dsa|ecdsa|ed25519)[^/]*|\.(?:netrc|npmrc|pgpass|git-credentials)|credentials(?:\.json)?|settings\.local\.json|private-words\.txt|pool\.token)$", re.I)
PLACE = re.compile(r":(\d+)(?:\s*[-–,]\s*:?(\d+))?[\d,–:-]*$")
ROW = re.compile(r"[A-Z]{2,12}-\d{2,5}[a-z]?")
HEX = re.compile(r"[0-9a-f]{7,40}")
MAIN = re.compile(r"^/home/[^/]+/Workspaces/koopa-rs/")
OTHER = re.compile(r"^(?:/home/[^/]+/Workspaces/|(?:\.\./)+)(koopa-rs-[\w.-]+)/")
MANUALS = "厂商手册不在公开仓库里，这里只写名字，不显示内容。"


class NoSuch(Exception): pass


class Wrong(Exception): pass


class Tree:
    """The paths of one place, found by the last part of their name."""
    def __init__(self, paths):
        self.by = {}
        for p in paths:
            if not SECRET.search(p): self.by.setdefault(p.rsplit("/", 1)[-1], []).append(p)
        self.names = sorted(self.by)

    def __contains__(self, path): return path in self.by.get(path.rsplit("/", 1)[-1], ())

    def fit(self, word):
        """The files which a word can mean: the path itself, else those which end with it, else those which have its parts in this order.
        `…` and `*` stand for anything; `ir/undefined.rs` is found in crates/cobaltite-ir/src."""
        *folders, name = re.sub(r"\.\.\.|\*+", "…", word).split("/")
        if "…" in name:
            begin = name.split("…")[0]
            if len(begin) < 3: return []
            names = [n for n in self.names[bisect.bisect_left(self.names, begin):bisect.bisect_right(self.names, begin + "\U0010ffff")] if fnmatch.fnmatchcase(n, re.sub(r"([\[?])", r"[\1]", name).replace("…", "*"))]
        else: names = [name] if name in self.by else []
        if word in self: return [word]
        found = [p for n in names for p in self.by[n]]
        end = [p for p in found if ("/" + p.rsplit("/", 1)[0] if "/" in p else "").endswith("/" + "/".join(folders))] if folders else found
        if end or not folders: return sorted(end)
        def has(path):
            parts = iter(path.split("/")[:-1])
            return all(f == "…" or any(p == f or p.endswith("-" + f) for p in parts) for f in folders)
        return sorted(p for p in found if has(p))


class Files:
    def __init__(self, knowledge, logs="~/.cobaltite/logs"):
        self.k, self.repo, self.ledger, self.logs = knowledge, knowledge.repo, knowledge.ledger, os.path.realpath(os.path.expanduser(logs))
        self.lock, self.trees, self.looked = threading.Lock(), {}, {}

    def git(self, *words, at=None, data=None, most=None):
        out = subprocess.run(["git", "--no-optional-locks", "-C", at or self.repo, *words], input=data, capture_output=True, timeout=60)
        if out.returncode: raise NoSuch(out.stderr.decode(errors="replace").strip())
        return out.stdout[:most] if data is not None or most else out.stdout.decode("utf8", "replace")

    def kept(self, key, seconds, make):
        with self.lock: had = self.looked.get(key)
        if had and (seconds is None or time.time() - had[0] < seconds): return had[1]
        new = make()
        with self.lock: self.looked[key] = (time.time(), new)
        return new

    def commit_of(self, name): return self.kept(("commit", name), 5, lambda: self.git("rev-parse", "--verify", "-q", "--end-of-options", name + "^{commit}").strip())

    def tree(self, commit):
        """Files only: a link can lead anywhere."""
        return self.kept(("tree", commit), None, lambda: Tree(l.split("\t", 1)[1] for l in self.git("ls-tree", "-r", "-z", "--full-tree", commit).split("\0") if l.startswith("100")))

    def on_disk(self, root, below="", others_only=False):
        """What is there and not ignored."""
        def look():
            names = self.git("ls-files", "-z", *([] if others_only else ["-c"]), "-o", *(["-m"] if others_only else []), "--exclude-standard", "--full-name", "--", below or ".", at=root).split("\0")
            return Tree(p for p in dict.fromkeys(names) if p and os.path.isfile(f"{root}/{p}") and not os.path.islink(f"{root}/{p}") and os.path.realpath(f"{root}/{p}") == f"{root}/{p}")
        return self.kept(("disk", root, below, others_only), 5, look)

    def worktrees(self):
        return self.kept("worktrees", 20, lambda: {os.path.basename(l[9:]): os.path.realpath(l[9:]) for l in self.git("worktree", "list", "--porcelain").split("\n") if l.startswith("worktree ") and os.path.isdir(l[9:])})

    def of_issue(self, of):
        """Commit of the branch and folder of the worktree of an issue, as its file has them."""
        issue = (of or "").split("-")[0]
        if not re.fullmatch(r"[TB]\d{3,6}", issue): return None, None
        if issue[0] == "B": branch, tree = f"batch{issue[1:]}", f"koopa-rs-b{issue[1:]}"
        else:
            branch = tree = ""
            for path in self.on_disk(self.repo, LEDGER + "tasks").fit(f"{issue}-….md"):
                with open(f"{self.repo}/{path}", encoding="utf8", errors="replace") as f: head = f.read(4000)
                branch, tree = ((re.search(rf"^{k}:[ \t]*(\S*)", head, re.M) or [0, ""])[1] for k in ("branch", "worktree"))
        root = self.worktrees().get(os.path.basename(tree.rstrip("/"))) if tree else None
        for name in ([f"refs/heads/{branch}"] if branch else []):
            try: return self.commit_of(name), root
            except NoSuch: pass
        return (self.git("rev-parse", "HEAD", at=root).strip() if root else None), root

    # What a word means

    def is_named(self, name):
        """A log of the pool is shown only when one of our texts names it."""
        names = [n for n in dict.fromkeys((name, os.path.basename(name))) if len(n) > 5]
        if not names: return False
        texts = self.kept("texts", 60, lambda: "\n".join([*(d.body for d in self.k.look().docs.values() if d.source == "disk"), *(s["text"] for i in self.k.issues().values() for s in (i.get("extra") or {}).get("sections") or []),
                                                          *(e["text"] for i in self.k.issues().values() for t in ((i.get("extra") or {}).get("T") or {}).values() for e in t["events"])]))
        return re.search(r"(?<![\w.-])(?:" + "|".join(map(re.escape, names)) + r")(?![\w-])", texts) is not None

    def log(self, name):
        """A log of the pool by its name or its path below the folder of the logs."""
        name = re.sub(r"^(?:~|/home/[^/]+)/\.cobaltite/logs/", "", name)
        path = os.path.join(self.logs, name)
        if not re.fullmatch(r"(?:[\w][\w.-]*/)*[\w][\w.-]*\.log", name) or os.path.realpath(path) != path or not os.path.isfile(path) or SECRET.search(name): return None
        return name if self.is_named(name) else None

    def places(self, word, of):
        """Where the files are which a path means: (path, where, rev, tree)."""
        m = MAIN.match(word) and "" or (OTHER.match(word) or [0, ""])[1]
        word = OTHER.sub("", MAIN.sub("", word)).removeprefix("./")
        if word.startswith(("/", "~", "../")) and not word.startswith("~/.cobaltite/logs/") and "/.cobaltite/logs/" not in word: return []
        main = self.commit_of("main"); ledger = self.on_disk(self.repo, LEDGER)
        def in_tree(root, commit):
            if commit:
                found = self.tree(commit).fit(word)
                if found: return [(p, "branch", commit[:10], None) for p in found]
            if root: return [(p, "worktree", None, os.path.basename(root)) for p in self.on_disk(root, others_only=True).fit(word)]
            return []
        if m:
            root = self.worktrees().get(m)
            found = in_tree(root, self.git("rev-parse", "HEAD", at=root).strip() if root else None)
            if found: return found
        found = [(p, "disk", None, None) for p in ledger.fit(word)]
        ledger_paths = {p for p, *_ in found}
        found += [(p, "main", None, None) for p in self.tree(main).fit(word) if p not in ledger_paths and not p.startswith(LEDGER)]
        whole = [f for f in found if f[0] == word]
        if whole or found: return whole or found
        commit, root = self.of_issue(of)
        found = in_tree(root, commit)
        if found: return found
        if word.startswith("reference/") and not re.search(r"(?:^|/)\.", word) and os.path.isfile(f"{self.repo}/{word}"): return [(word, "reference", None, None)]
        # A file of the ledger which is not on the disk any more.
        found = [(p, "main", None, None) for p in self.tree(main).fit(word) if p.startswith(LEDGER)]
        if found: return found
        log = word.endswith(".log") and self.log(word)
        return [(log, "log", None, None)] if log else []

    def page_target(self, path, line):
        """The place of a file which is a page of 知识."""
        d = self.k.docs.get(path)
        if not d or not self.k.place(path) and not self.k.place(self.k.shown()[d.together].path): return None
        heading = anchor = None
        if line and path.endswith(".tsv"): heading = anchor = (d.body.split("\n")[line - 1:line] or [""])[0].split("\t")[0] or None
        elif line:
            seen, fence = {}, None
            for n, l in enumerate(d.body.split("\n"), 1):
                if n > line: break
                f = re.match(r"\s*(`{3,}|~{3,})", l)
                if f and (fence is None or l.strip().startswith(fence)): fence = None if fence else f[1]; continue
                h = None if fence else re.match(r"(#{1,6}) +(.+?)[ #]*$", l)
                if h:
                    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", re.sub(r"`|\*\*", "", h[2])); slug = re.sub(r"[^\w\- ]", "", text.strip().lower()).replace(" ", "-")
                    seen[slug] = seen.get(slug, -1) + 1; heading, anchor = text, slug + (f"-{seen[slug]}" if seen[slug] else "")
        return dict(kind="page", to=f"/pages/{quote(path)}" + (f"#{quote(anchor)}" if anchor else ""), label=self.k.title(d, self.k.config().get("label", {}), self.k.issues()), path=path, heading=heading, line=line)

    def target(self, place, line, last, of):
        path, where, rev, tree = place
        issue = re.match(re.escape(LEDGER) + r"tasks/(?:done/)?(T\d{4,})-[^/]*\.md$", path)
        if issue and issue[1] in self.k.issues(): return self.issue(issue[1])
        page = self.page_target(path, line) if where in ("main", "disk") else None
        if page: return page
        more = "".join(f"&{k}={quote(str(v))}" for k, v in (("rev", rev), ("tree", tree), ("of", of if where in ("branch", "worktree") else None), ("line", line)) if v)
        return dict(kind="file", to=f"/file?path={quote(('logs/' if where == 'log' else '') + path)}{more}", label=path + (f":{line}" if line else ""), path=("logs/" if where == "log" else "") + path, line=line, last_line=last, rev=rev, where=where)

    def issue(self, id):
        i = self.k.issues()[id]
        return dict(kind="issue", to=f"/issue/{id}", label=f"{id} {self.k.hide(i['title'])}", id=id, title=self.k.hide(i["title"]), state=i["state"], category=i["category"])

    def commits(self, words):
        """Word -> commit, for those which are one in the repository; a short one which fits several is none."""
        if not words: return {}
        lines = self.git("cat-file", "--batch-check=%(objectname) %(objecttype)", data="".join(w + "\n" for w in words).encode()).decode().split("\n")
        ids = {w: l.split()[0] for w, l in zip(words, lines) if l.endswith(" commit")}
        if not ids: return {}
        told = {l.split("\x1f")[0]: l.split("\x1f") for l in self.git("log", "--no-walk=unsorted", "--format=%H%x1f%h%x1f%ct%x1f%s", *dict.fromkeys(ids.values())).split("\n") if l}
        return {w: dict(kind="commit", to=f"/commit/{h}", label=f"{told[h][1]} {self.k.hide(told[h][3])}", id=h, subject=self.k.hide(told[h][3]), at=int(told[h][2])) for w, h in ids.items()}

    def resolve(self, words, of):
        if len(words) > WORDS: raise Wrong(f"一次最多 {WORDS} 个词。")
        self.k.look(); issues, rows, found = self.k.issues(), self.k.rows(), {}
        plain = {w: re.sub(r"[.,;:。，；：、)）\]}>'\"`*]+$", "", re.sub(r"^[(（\[{<'\"`*]+", "", w.strip())) for w in dict.fromkeys(words)}
        commits = self.commits([p for p in dict.fromkeys(plain.values()) if HEX.fullmatch(p)])
        for word, p in plain.items():
            id = re.fullmatch(r"([TB]\d{3,6})(?:[-.](\d{1,2}))?", p)
            if not p or len(p) > 400 or "\0" in p: found[word] = []
            elif p in commits: found[word] = [commits[p]]
            elif id:
                i = issues.get(id[1]); t = i and id[2] and next((t for t in i.get("tasks") or [] if t["id"] == f"{id[1]}-{id[2]}"), None)
                if t: title = f"{t['kind']['label']}：{self.k.hide(i['title'])}"; found[word] = [dict(kind="task", to=f"/task/{t['id']}", label=f"{t['id']} {title}", id=t["id"], title=title, state=t["state"], category=t["state"] if t["state"] in ("todo", "doing", "review", "done") else "out")]
                else: found[word] = [self.issue(id[1])] if i and not id[2] else []
            elif ROW.fullmatch(p) and p in rows: found[word] = [dict(kind="row", to=f"/pages/{quote(rows[p])}#{p}", label=p, id=p, path=rows[p])]
            else:
                m = PLACE.search(p); path = p[:m.start()] if m else p
                line, last = (int(m[1]), int(m[2]) if m[2] and int(m[2]) > int(m[1]) else None) if m else (None, None)
                ok = re.search(r"[^/]\.\w{1,8}$|…|^(?:.*/)?(?:Makefile|Dockerfile|LICENSE|pm)$", path) and "://" not in path and not path.startswith("//") and not re.search(r"\s", path)
                found[word] = [self.target(x, line, last, of) for x in self.places(path, of)[:FITS]] if ok else []
        # Rows which are only in the branch of the issue: the file there, at the line.
        new = [w for w, p in plain.items() if not found[w] and ROW.fullmatch(p) and not re.fullmatch(r"[TB]\d+.*", p)]
        commit = self.of_issue(of)[0] if new else None
        if commit:
            try: lines = self.git("grep", "-n", "-z", "-E", *(x for w in new for x in ("-e", f"^{plain[w]}\t")), commit, "--", "design/cases").split("\n")
            except NoSuch: lines = []
            for l in filter(None, lines):
                path, line, text = l.split("\0", 2); path = path.partition(":")[2]
                for w in new:
                    if text.startswith(plain[w] + "\t"): found[w] = [dict(kind="row", to=f"/file?path={quote(path)}&rev={commit[:10]}&line={line}", label=plain[w], id=plain[w], path=path)]
        return dict(words=found)

    # The text of a file, and a commit

    def file(self, path, rev=None, of=None, tree=None, begin=1):
        path = path.removeprefix("./")
        if not path or path.startswith("/") or any(p in ("", ".", "..") for p in path.split("/")) or "\0" in path or SECRET.search(path): raise NoSuch("没有这个文件。")
        commit = where = data = None
        if rev:
            if not re.fullmatch(r"[0-9a-f]{4,40}", rev): raise Wrong("rev 是一个提交的编号。")
            commit = self.commit_of(rev); where = "branch"
            if path not in self.tree(commit): raise NoSuch(f"提交 {commit[:10]} 里没有这个文件。")
        elif tree:
            if tree == "main" or tree == os.path.basename(self.repo):
                root, where = self.repo, "working"
            else:
                root = self.worktrees().get(tree)
                if not root or os.path.realpath(root) == os.path.realpath(self.repo): raise NoSuch(f"没有这个位置：{tree}。")
                where = "worktree"
            if path not in self.on_disk(root): raise NoSuch("没有这个文件。")
            disk = f"{root}/{path}"
        elif path.startswith("logs/") and self.log(path[5:]): where, disk = "log", os.path.join(self.logs, path[5:])
        elif path.startswith(LEDGER) and path in self.on_disk(self.repo, LEDGER): where, disk = "disk", f"{self.repo}/{path}"
        elif path in self.tree(self.commit_of("main")): commit, where = self.commit_of("main"), "main"
        elif path.startswith("reference/") and not re.search(r"(?:^|/)\.", path) and os.path.isfile(f"{self.repo}/{path}"):
            return dict(path=path, where="reference", rev=None, commit=None, size=os.path.getsize(f"{self.repo}/{path}"), lines=None, **{"from": None}, to=None, text=None, more=False, binary=False, masked=False, page=None, change=None, note=MANUALS)
        else:
            c, root = self.of_issue(of)
            if c and path in self.tree(c): commit, where = c, "branch"
            elif root and path in self.on_disk(root, others_only=True): where, disk = "worktree", f"{root}/{path}"
            else: raise NoSuch("没有这个文件。")
        if commit: data = self.git("cat-file", "blob", f"{commit}:{path}", most=64 << 20)
        else:
            with open(disk, "rb") as f: data = f.read(64 << 20)
        change = None
        if where != "log":
            out = self.git("log", "-1", "--format=%h%x1f%ct%x1f%s", commit or "main", "--", f":(top,literal){path}").strip().split("\x1f")
            if len(out) == 3: change = dict(commit=out[0], at=int(out[1]), subject=self.k.hide(out[2]))
        binary = b"\0" in data[:8000]
        page = self.k.look().docs.get(path) if where in ("main", "disk", "working") else None
        said = dict(path=path, where=where, rev=commit[:10] if commit and where != "main" else None, commit=commit, size=len(data), binary=binary, masked=False, page=f"/pages/{quote(path)}" if page and self.page_target(path, None) else None, change=change, note=None)
        if binary: return dict(said, lines=None, **{"from": None}, to=None, text=None, more=False, note="不是文本文件。")
        try: text = data.decode("utf8")
        except UnicodeDecodeError: text = data.decode("shift_jis", "replace"); said["note"] = "不是 UTF-8，按 Shift_JIS 显示。"
        raw = text.replace("\r\n", "\n")
        hidden = self.k.hide(raw)
        said["masked"] = hidden != raw
        all_ = hidden.split("\n")
        if all_ and all_[-1] == "": all_.pop()
        shown, size, begin = [], 0, max(1, begin)
        for l in all_[begin - 1:begin - 1 + LINES]:
            size += len(l.encode()) + 1
            if size > BYTES and shown: break
            shown.append(l if len(l) <= BYTES else l[:BYTES] + "…")
        to = begin - 1 + len(shown)
        return dict(said, lines=len(all_), **{"from": begin}, to=to, text="\n".join(shown), more=to < len(all_))

    def commit(self, id, path=None):
        if not re.fullmatch(r"[0-9a-f]{4,40}", id): raise NoSuch("没有这个提交。")
        id = self.commit_of(id)
        short, at, parents, message = self.git("show", "-s", "--format=%h%x1f%ct%x1f%P%x1f%B", id).split("\x1f", 3)
        base = [parents.split()[0], id] if parents else ["--root", id]
        numbers, files, parts = {}, [], self.git("diff-tree", "-r", "-M", "-z", "--no-commit-id", "--numstat", *base).split("\0")
        while parts and parts[0]:
            added, deleted, name = parts.pop(0).split("\t", 2)
            if not name: parts.pop(0); name = parts.pop(0)
            numbers[name] = [None if n == "-" else int(n) for n in (added, deleted)]
        parts = self.git("diff-tree", "-r", "-M", "-z", "--no-commit-id", "--name-status", *base).split("\0")
        while parts and parts[0]:
            what = parts.pop(0)[0]; was = parts.pop(0) if what in "RC" else None; name = parts.pop(0)
            files.append(dict(path=name, was=was, change=dict(A="added", D="deleted", R="renamed", C="added").get(what, "changed"), added=numbers.get(name, [None])[0], deleted=numbers.get(name, [0, None])[1]))
        if path and not any(path in (f["path"], f["was"]) for f in files): raise NoSuch("这个提交没有改这个文件。")
        hidden = lambda f: SECRET.search(f["path"]) or f["was"] and SECRET.search(f["was"])
        wanted = [f for f in files if not hidden(f) and (not path or path in (f["path"], f["was"]))]
        names = [f":(top,literal){n}" for f in wanted for n in (f["path"], f["was"]) if n]
        diff = self.git("diff-tree", "-r", "-M", "-p", "--no-commit-id", "--no-ext-diff", "--no-textconv", *base, "--", *(names if path or len(wanted) < len(files) else []), most=BYTES + 1) if wanted else b""
        more = len(diff) > BYTES
        if more: diff = diff[:BYTES].rsplit(b"\n", 1)[0]
        try: self.git("merge-base", "--is-ancestor", id, "main"); on_main = True
        except NoSuch: on_main = False
        message = self.k.hide(message.strip())
        return dict(id=id, short=short, at=int(at), subject=message.split("\n")[0], message=message, on_main=on_main, parents=parents.split(), files=files, diff=self.k.hide(diff.decode("utf8", "replace")), more=more)

    def answer(self, path, query):
        """None: the address is not one of these. Else (status, body)."""
        one = lambda k: (query.get(k) or [None])[0]
        if path in ("/api/resolve", "/api/file") or path.startswith("/api/commit/"): self.k.look()  # the private words of now
        try:
            if path == "/api/resolve": return 200, self.resolve(query.get("w") or [], one("of"))
            if path == "/api/file": return 200, self.file(one("path") or "", one("rev"), one("of"), one("tree"), int(one("from") or 1))
            if path.startswith("/api/commit/"): return 200, self.commit(path[12:], one("path"))
        except NoSuch as e: return 404, dict(error="not_found", message=str(e) if not str(e).startswith(("fatal", "error")) and str(e) else "没有这个提交或文件。")
        except (Wrong, ValueError) as e: return 400, dict(error="bad_request", message=str(e))
        return None
