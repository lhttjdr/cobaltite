"""knowledge.py: the texts of the repository for the screens 知识 and search, until the service answers DESIGN.md 15.8 itself.

It knows only the texts which pages.toml names: those of git as they are on main, those of the ledger as they lie on the disk.
A path is looked up in that list and never opened as it was asked for, so nothing else can be read. It writes nothing."""
import collections, fnmatch, os, re, subprocess, threading, time, tomllib, unicodedata

HIDDEN = "▇▇▇"
KEYS = re.compile(r"\b(?:AKIA|ASIA)[0-9A-Z]{16}\b|\bgh[pousr]_\w{30,}|\bgithub_pat_\w{20,}|\bsk-ant-[\w-]{16,}|\bR\d{4,}\.[a-z0-9]{24,}|(?<=Authorization: )(?:Bearer|Basic) \S{12,}|-----BEGIN [A-Z ]*PRIVATE KEY-----.*?(?:-----END [A-Z ]*PRIVATE KEY-----|\Z)", re.S)
OF_GIT = ["README.md", "README.zh.md", "docs", "design", ".claude/rules", ".claude/skills", ".claude/ledger/README.md", ".claude/ledger/priority.md"]
ID = re.compile(r"(?<![\w-])(?:T\d{4}(?:-\d{1,2})?|B\d{3})(?![\w])")
ROW = re.compile(r"(?<![\w-])[A-Z]{2,12}-\d{3,5}(?!\w)")
PATH = re.compile(r"(?<![\w/])(?:\.\./)*((?:docs|design|\.claude/(?:rules|skills|ledger)|studies|it)/[\w./-]*\w)")
LINK = re.compile(r"\]\(([^)\s#]+)")
FENCE = re.compile(r"^([ \t]*)(`{3,}|~{3,}).*?(?:^[ \t]*\2[`~]*[ \t]*$|\Z)", re.S | re.M)
LEDGER = ".claude/ledger/"
ENDS = dict(results="结果", review="审查", reply="答复", docs="文档", notes="备注", draft="草稿")


FOUND, LINE = 200, 160


def plain(text): return unicodedata.normalize("NFKC", text).lower()


class Words:
    """The words of a question. One in Latin letters is found at the beginning of a word: lock in locked, not in block."""
    def __init__(self, question):
        self.all = list(dict.fromkeys(plain(question).split()))
        one = lambda t: re.compile((r"(?<![a-z0-9])" if re.match(r"[a-z0-9]", t) else "") + re.escape(t))
        self.each = [(t, one(t)) for t in self.all]
        whole = " ".join(self.all); self.together = (whole, one(whole)) if len(self.all) > 1 else None

    def at(self, small, term): return m.start() if term[0] in small and (m := term[1].search(small)) else -1
    def has(self, small, title=""): return all(self.at(small, t) >= 0 or self.at(title, t) >= 0 for t in self.each)

    def tier(self, small, title):
        """2: they stand together in the text, 3: they are all there, some perhaps in the title; None."""
        return None if not self.has(small, title) else 2 if not self.together or self.at(small, self.together) >= 0 else 3

    def best_line(self, text):
        """Number and words of the line with the most of them, 160 characters around the first; those which stand together count as one more."""
        best, wanted = (0, 0, "", 0), self.each + ([self.together] if self.together else [])
        for number, line in enumerate(text.split("\n"), 1):
            small = plain(line); at = [a for a in (self.at(small, t) for t in wanted) if a >= 0]
            if len(at) > best[0]: best = (len(at), number, line, at[-1] if len(at) == len(wanted) else min(at))
            if len(at) == len(wanted): break
        _, number, line, at = best
        begin = max(0, min(at - LINE // 3, len(line) - LINE))
        return number, ("…" if begin else "") + line[begin:begin + LINE].strip() + ("…" if begin + LINE < len(line) else "")


class Doc:
    """One text in one language. `body` as it may be shown."""
    __slots__ = ("path", "together", "lang", "title", "stamp", "at", "body", "source", "small", "names")


def language(path):
    m = re.match(r"docs/(zh|ja)/(.*)", path)
    return (m[1], "docs/" + m[2]) if m else ("zh", "README.md") if path == "README.zh.md" else ("en", path)


def headline(path, body):
    """The first heading outside of fenced code; a table has its name."""
    if path.endswith(".tsv"): return path.rsplit("/", 1)[-1]
    m = re.search(r"^# +(.+?)[ #]*$", FENCE.sub("", body), re.M)
    return re.sub(r"\\([^\w\s])|`|\*\*", lambda x: x[1] or "", m[1]) if m else path.rsplit("/", 1)[-1]


class Knowledge:
    def __init__(self, ledger, pm, issues, epics):
        """issues(): id -> dict(title, state, category, tasks, extra). epics: (id of an issue) -> label of its 大目标."""
        self.ledger, self.pm, self.issues, self.epics = os.path.realpath(ledger), pm, issues, epics
        self.repo = self.git("-C", self.ledger, "rev-parse", "--show-toplevel", at=None).strip()
        self.lock, self.docs, self.commit, self.looked, self.blobs, self.times = threading.Lock(), {}, None, 0, {}, {}
        self.version, self.tree_of, self.words, self.texts = 0, None, None, {}

    def git(self, *words, at="", data=None):
        words = ["git", "--no-optional-locks", *(["-C", self.repo] if at is not None else []), *words]
        out = subprocess.run(words, input=data, capture_output=True, timeout=60)
        if out.returncode: raise OSError(out.stderr.decode(errors="replace").strip())
        return out.stdout if data is not None else out.stdout.decode("utf8", "replace")

    # Reading

    @staticmethod
    def read(file):
        with open(file, "rb") as f: return f.read()

    def hide(self, text): return KEYS.sub(HIDDEN, self.words.sub(HIDDEN, text) if self.words else text)

    def private(self):
        """The list of main; without one that of this tree."""
        try: text = self.git("show", "main:tools/pm/private-words.txt")
        except OSError: text = self.read(self.pm + "/private-words.txt").decode()
        words = [l.strip() for l in text.splitlines() if l.strip() and not l.startswith("#")]
        one = lambda w: r"\s+".join(re.escape(x).replace("'", "['’]") for x in w.split())
        return re.compile(r"(?<!\w)(?:" + "|".join(map(one, words)) + r")(?!\w)", re.I) if words else None

    def make(self, path, stamp, body, at, source):
        d = Doc(); d.path, d.stamp, d.at, d.source = path, stamp, at, source
        d.lang, d.together = language(path); d.body = self.hide(body.decode("utf8", "replace").removeprefix("\ufeff").replace("\r\n", "\n"))
        d.title, d.small = headline(path, d.body), plain(d.body); d.names = None
        return d

    def on_disk(self):
        """The texts of the ledger which pages.toml names; a link is none, it can lead anywhere."""
        found = {}
        for pattern in {p[7:] for s in self.config()["space"] for n in s["node"] for p in n["paths"] if p.startswith("ledger:")}:
            folder = os.path.join(self.ledger, os.path.dirname(pattern))
            for name in (os.listdir(folder) if os.path.isdir(folder) and not os.path.islink(folder) else []):
                file = os.path.join(folder, name)
                if fnmatch.fnmatch(name, os.path.basename(pattern)) and not name.startswith(".") and os.path.isfile(file) and not os.path.islink(file):
                    s = os.stat(file); found[LEDGER + os.path.relpath(file, self.ledger)] = (file, (s.st_size, s.st_mtime_ns), int(s.st_mtime))
        cases = os.path.join(self.repo, ".claude/skills/task-work/cases.md")
        if os.path.isfile(cases) and not os.path.islink(cases): s = os.stat(cases); found[".claude/skills/task-work/cases.md"] = (cases, (s.st_size, s.st_mtime_ns), int(s.st_mtime))
        return found

    def config(self): return tomllib.loads(self.read(self.pm + "/pages.toml").decode())

    def look(self):
        """Takes in what changed; at most every 5 seconds."""
        with self.lock:
            if time.time() - self.looked < 5: return self
            docs, disk, commit = dict(self.docs), self.on_disk(), self.git("rev-parse", "main").strip()
            if commit != self.commit:
                words = self.private()
                if (words and words.pattern) != (self.words and self.words.pattern): docs = {}
                self.words, blobs = words, {}
                for l in self.git("ls-tree", "-r", "-z", "--full-tree", commit, "--", *OF_GIT).split("\0"):
                    head, _, path = l.partition("\t")
                    if head.startswith("100") and path.endswith((".md", ".tsv")) and path not in disk: blobs[path] = head.split()[2]
                times, at = {}, 0
                for l in self.git("-c", "core.quotePath=false", "log", "--format=C %ct", "--name-only", "--no-renames", commit, "--", *OF_GIT).splitlines():
                    if l.startswith("C "): at = int(l[2:])
                    elif l: times.setdefault(l, at)
                new = [p for p, b in blobs.items() if p not in docs or docs[p].stamp != b]
                out, at = self.git("cat-file", "--batch", data="".join(blobs[p] + "\n" for p in new).encode()) if new else b"", 0
                for p in new:
                    end = out.index(b"\n", at); size = int(out[at:end].split()[2])
                    docs[p] = self.make(p, blobs[p], out[end + 1:end + 1 + size], times.get(p), "git"); at = end + size + 2
                self.commit, self.blobs = commit, blobs
            for p, (file, stamp, at) in disk.items():
                if p not in docs or docs[p].stamp != stamp:
                    try: docs[p] = self.make(p, stamp, self.read(file), at, "disk")
                    except OSError: pass
            docs = {p: d for p, d in docs.items() if p in disk or p in self.blobs}
            if len(docs) != len(self.docs) or any(self.docs.get(p) is not d for p, d in docs.items()): self.docs, self.tree_of, self.version = docs, None, self.version + 1
            self.looked = time.time()
        return self

    # The tree

    def shown(self):
        """English path -> the text in the language of the user, else the English one."""
        found = {}
        for d in self.docs.values():
            if d.lang != "ja" and (d.lang == "zh" or d.together not in found): found[d.together] = d
        return found

    def title(self, d, labels, issues):
        name = d.path.rsplit("/", 1)[-1].removesuffix(".md")
        if d.together in labels: return labels[d.together]
        m = re.match(r"([TB]\d+)(.*)", name)
        if m and d.path.startswith(LEDGER):
            end = "".join(" " + ENDS.get(w, w) for w in m[2].split("-") if w)
            if m[1][0] == "B": return f"交付 {m[1][1:]}{end}"
            return f"{m[1]} {self.hide(issues[m[1]]['title'])}{end}" if m[1] in issues else d.title
        return d.title

    def spaces(self):
        """Each space with its nodes; a node has a label and children, a page has a path too."""
        self.look()
        with self.lock:
            if self.tree_of and self.tree_of[0] == self.version and time.time() - self.tree_of[1] < 60: return self.tree_of[2]
        config, issues, left, spaces = self.config(), self.issues(), self.shown(), []
        labels = config.get("label", {})
        page = lambda d: dict(label=self.title(d, labels, issues), path=d.path)
        for s in config["space"]:
            nodes = []
            for n in s["node"]:
                patterns = [p.replace("ledger:", LEDGER) for p in n["paths"]]
                match = lambda p, q: p.startswith(q[:-2]) if q.endswith("/**") else fnmatch.fnmatchcase(p, q) and p.count("/") == q.count("/")
                have = [next((i for i, q in enumerate(patterns) if match(p, q)), None) for p in left]
                mine = sorted(((i, p) for i, p in zip(have, left) if i is not None), key=lambda x: (x[0], not x[1].endswith("README.md"), x[1])); docs = [(p, left.pop(p)) for _, p in mine]
                if any(k in n["label"] for k in ("用例", "报告", "旧记录")) and "tsv" not in patterns[0]: docs.reverse()
                if n.get("by") == "epic":
                    groups = collections.defaultdict(list)
                    for p, d in reversed(docs): groups[self.epics(p.rsplit("/", 1)[-1][:5]) or "已完成的和其他的"].append(page(d))
                    children = [dict(label=k, children=v) for k, v in sorted(groups.items(), key=lambda x: (x[0] == "已完成的和其他的", x[0]))]
                elif n.get("by") == "tree": children = self.folders(docs, patterns[0][:-3], labels, page)
                else: children = [page(d) for _, d in docs]
                if not children: continue
                if n["label"]: nodes.append(dict(label=n["label"], children=children))
                else: nodes += children
            spaces.append(dict(id=s["id"], label=s["label"], children=nodes))
        with self.lock: self.tree_of = (self.version, time.time(), spaces)
        return spaces

    def folders(self, docs, top, labels, page):
        here, below = [], collections.defaultdict(list)
        for p, d in docs:
            rest = p[len(top) + 1:].split("/")
            if len(rest) == 1: here.append(page(d))
            else: below[rest[0]].append((p, d))
        # A page beside a folder of the same name is the page of the folder.
        return here + [dict(label=labels.get(f"{top}/{k}", k), children=self.folders(v, f"{top}/{k}", labels, page)) for k, v in below.items()]

    # A page

    def place(self, path):
        def go(nodes, way):
            for n in nodes:
                if n.get("path") == path: return way
                found = go(n.get("children", []), way + [n["label"]]) if "children" in n else None
                if found: return found
        return go(self.spaces(), []) or []

    def names(self, d):
        """What a text names: name -> first line. Fenced code names nothing."""
        if d.names is None:
            text, found = FENCE.sub(lambda m: "\n" * m[0].count("\n"), d.body), {}
            for number, line in enumerate(text.split("\n"), 1):
                for m in ID.finditer(line): found.setdefault(m[0], number)
                if d.path.endswith(".md"):
                    for m in ROW.finditer(line): found.setdefault(m[0], number)
                for m in PATH.finditer(line): found.setdefault(LEDGER + m[1] if m[1].startswith(("studies/", "it/")) else m[1], number)
                for m in LINK.finditer(line):
                    if ":" not in m[1]: found.setdefault(os.path.normpath(os.path.join(os.path.dirname(d.path), m[1])), number)
            d.names = found
        return d.names

    def rows(self):
        """Id of a row in a table of cases -> the table."""
        if getattr(self, "rows_of", (None,))[0] != self.version:
            self.rows_of = (self.version, {l.split("\t", 1)[0]: d.path for d in self.docs.values() if d.path.startswith("design/cases/") for l in d.body.split("\n")[1:] if re.fullmatch(r"[A-Z]{2,12}-\d{2,5}[a-z]?", l.split("\t", 1)[0])})
        return self.rows_of[1]

    def page(self, path):
        docs = self.look().docs
        path = path if path in docs else LEDGER + path
        if path not in docs: return None
        d, issues, labels = docs[path], self.issues(), self.config().get("label", {})
        change = None
        if d.source == "git" or self.committed(path):
            out = self.git("log", "-1", "--format=%h%x1f%ct%x1f%s", self.commit, "--", path).strip().split("\x1f")
            if len(out) == 3: change = dict(commit=out[0], at=int(out[1]), subject=self.hide(out[2]))
        names = self.names(d); rows = self.rows()
        own = re.match(r"[TB]\d+", path.rsplit("/", 1)[-1])
        ids = {n for n in names if n.split("-")[0] in issues and (ID.fullmatch(n))} | ({own[0]} if own and own[0] in issues else set())
        same = [o.path for o in docs.values() if o.together == d.together]
        others = [dict(path=o.path, label=self.title(o, labels, issues), line=min(self.names(o)[p] for p in same if p in self.names(o)), at=o.at) for o in self.shown().values() if o.together != d.together and any(p in self.names(o) for p in same)]
        body, about = d.body, None
        m = re.match(r"---\n(.*?)\n---\n", body, re.S)
        if m:
            body = body[m.end():]; about = re.search(r"^description: *\"?(.*?)\"?$", m[1], re.M); about = about and about[1]
        return dict(id=path, title=self.title(d, labels, issues), headline=d.title, lang=d.lang if path.startswith(("docs/", "README")) else None, source=d.source, at=d.at, main=self.commit[:10], change=change,
                    dirty=d.source == "disk" and not self.same(path, d), place=self.place(path) or self.place(self.shown().get(d.together, d).path), about=about, text=body,
                    languages=[dict(lang=o.lang, path=o.path) for o in docs.values() if o.together == d.together and len(d.together) and o.path != path],
                    issues=[dict(id=i, title=self.hide(issues[i]["title"]), state=issues[i]["state"], category=issues[i]["category"]) for i in sorted({i.split("-")[0] for i in ids})],
                    pages=sorted(p for p in names if p in docs), rows={r: rows[r] for r in names if r in rows and rows[r] != path},
                    named=sorted(others, key=lambda o: -(o["at"] or 0))[:40], named_count=len(others))

    def committed(self, path): return bool(self.git("ls-tree", "--name-only", self.commit, "--", path).strip())

    def same(self, path, d):
        """Is what lies on the disk what main has?"""
        out = self.git("ls-tree", self.commit, "--", path).split()
        file = os.path.join(self.repo, path) if path.startswith(".claude/skills/") else os.path.join(self.ledger, path[len(LEDGER):])
        return len(out) > 2 and out[2] == self.git("hash-object", "--no-filters", "--", file).strip()

    def recent(self):
        issues, labels = self.issues(), self.config().get("label", {})
        docs = sorted((d for d in self.look().shown().values() if d.at and d.path.endswith(".md")), key=lambda d: -d.at)[:20]
        return [dict(path=d.path, label=self.title(d, labels, issues), at=d.at, place=self.place(d.path)) for d in docs]

    # The search

    def text_of(self, key, text):
        """What may be shown of a text of an issue, and its form for the search; kept until the text changes."""
        kept = self.texts.get(key)
        if not kept or kept[0] != text: shown = self.hide(text); kept = self.texts[key] = (text, shown, plain(shown))
        return kept[1:]

    def find(self, question, kind=None, most=10):
        """Issues, tasks and pages which have all words of the question: by number, in the title, in the text. In each group the title goes first,
        then the words which stand together, then what is open, then what is newer. A page is found once for its languages."""
        self.look(); words, issues, labels = Words(question), self.issues(), self.config().get("label", {})
        found = dict(issue=[], task=[], page=[])
        number = words.all[0] if len(words.all) == 1 and re.match(r"[tb]\d", words.all[0]) else None
        def rank(id, title, small):
            id, title = id.lower(), plain(title)
            return 0 if number and id.startswith(number) else 1 if words.has(title) else words.tier(small, title)
        for id, i in issues.items() if words.all else ():
            x, title = i.get("extra") or {}, self.hide(i["title"])
            text, small = self.text_of(id, "\n".join([x.get("title_en") or "", *(f"## {s['name']}\n{s['text']}" for s in x.get("sections") or [])]))
            r = rank(id, f"{title} {text.partition(chr(10))[0]}", small)
            if r is not None: found["issue"].append(((r, i["category"] in ("done", "out"), -int(id[1:])), dict(id=id, title=title, state=i["state"], category=i["category"], place=[], heading=None), text))
            for t in i.get("tasks") or []:
                events = (x.get("T") or {}).get(t["kind"]["id"], {}).get("events") or []
                text, small = self.text_of(t["id"], "\n".join(e["text"] for e in events)); r = rank(t["id"], "", small)
                if r is not None: found["task"].append(((r, *((0, t["id"]) if number else (-max((e["at"] for e in events), default=0), t["id"]))), dict(id=t["id"], title=f"{t['kind']['label']}：{title}", state=t["state"], category=dict(todo="todo", doing="doing", review="review", done="done").get(t["state"], "out"), place=[], heading=None), text))
        pages, order = {}, dict(zh=0, en=1, ja=2)
        for d in list(self.docs.values()) if words.all else ():
            title = self.title(d, labels, issues); r = rank("", f"{title} {d.title} {d.path}", d.small)
            if r is not None and (d.together not in pages or (r, order[d.lang]) < pages[d.together][:2]): pages[d.together] = (r, order[d.lang], d, title)
        found["page"] = [((r, -(d.at or 0), d.path), dict(id=d.path, title=title, state=None, category=None, place=[], heading=None), d.body) for r, _, d, title in pages.values()]
        groups = []
        for name, hits in found.items():
            if kind and kind != name: continue
            hits.sort(key=lambda h: h[0])
            for _, hit, text in hits[:most]:
                line, shown = words.best_line(text); shown = re.sub(r"^#+ ", "", shown)
                hit["text"] = "" if re.sub(r"[`*\\]", "", shown) in re.sub(r"[`*\\]", "", hit["title"]) else shown
                if name != "page": continue
                hit["place"] = self.place(hit["id"]) or self.place(self.shown()[self.docs[hit["id"]].together].path)
                if not line: continue
                if hit["id"].endswith(".tsv"): hit["heading"] = text.split("\n")[line - 1].split("\t")[0]
                else:
                    heads = re.findall(r"^#{2,6} +(.+?)[ #]*$", FENCE.sub("", "\n".join(text.split("\n")[:line])), re.M); hit["heading"] = heads[-1] if heads else None
            groups.append(dict(kind=name, count=len(hits), hits=[h[1] for h in hits[:most]]))
        return dict(q=question, words=words.all, groups=groups)

    def answer(self, path, query):
        if path == "/api/spaces": return dict(spaces=self.spaces(), recent=self.recent(), main=self.commit[:10])
        if path.startswith("/api/docs/"): return self.page(path[10:])
        if path == "/api/find": return self.find((query.get("q") or [""])[0], (query.get("kind") or [None])[0], min(int((query.get("most") or ["10"])[0]), FOUND))
        return None
