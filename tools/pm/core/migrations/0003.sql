-- All tables (DESIGN.md, 3.3). Times are UTC seconds. Texts in JSON are named as such.
-- Of the program itself: role.short and role.single (names of users, 2.1), item.field_versions and section.changed (which
-- field was changed last by which change, 7.4), change.items, fingerprint and answer (history of an item; a repeated request).

CREATE TABLE role (
  name TEXT PRIMARY KEY,
  label TEXT NOT NULL,
  short TEXT NOT NULL UNIQUE,
  single INTEGER NOT NULL DEFAULT 0 CHECK (single IN (0, 1)),
  permission_set TEXT
) STRICT;

CREATE TABLE user (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('human', 'agent', 'system', 'old')), -- agent: a member; old: who stands in the old ledger, no member
  name TEXT NOT NULL UNIQUE,
  role TEXT REFERENCES role (name),
  good_at TEXT NOT NULL DEFAULT '[]', -- JSON: ids of epics.toml
  active INTEGER NOT NULL DEFAULT 1 CHECK (active IN (0, 1)),
  version INTEGER NOT NULL DEFAULT 1,
  created INTEGER NOT NULL,
  retired INTEGER,
  retire_reason TEXT,
  CHECK (kind <> 'agent' OR role IS NOT NULL)
) STRICT;

CREATE TABLE run (
  id TEXT PRIMARY KEY,
  user TEXT NOT NULL REFERENCES user (id),
  agent_id TEXT,
  token_hash TEXT,
  started INTEGER NOT NULL,
  last_activity INTEGER,
  ended INTEGER,
  end_reason TEXT
) STRICT;
CREATE UNIQUE INDEX run_open ON run (user) WHERE ended IS NULL;

CREATE TABLE template (
  name TEXT NOT NULL,
  version INTEGER NOT NULL,
  text TEXT NOT NULL,
  accepted_by TEXT REFERENCES user (id),
  at INTEGER NOT NULL,
  PRIMARY KEY (name, version)
) STRICT;

CREATE TABLE setting (
  name TEXT NOT NULL,
  version INTEGER NOT NULL,
  text TEXT NOT NULL,
  accepted_by TEXT REFERENCES user (id),
  at INTEGER NOT NULL,
  PRIMARY KEY (name, version)
) STRICT;

CREATE TABLE item (
  id TEXT PRIMARY KEY,
  kind TEXT NOT NULL CHECK (kind IN ('group', 'issue', 'task', 'sprint', 'delivery')),
  parent TEXT REFERENCES item (id),
  position INTEGER NOT NULL,
  title TEXT NOT NULL,
  short TEXT,
  state TEXT NOT NULL,
  version INTEGER NOT NULL DEFAULT 1,
  field_versions TEXT NOT NULL DEFAULT '{}', -- JSON: field -> [version, number of the change]
  CHECK (CASE kind
    WHEN 'issue' THEN state IN ('todo', 'doing', 'blocked', 'merge-queue', 'done', 'dropped')
    WHEN 'task' THEN state IN ('todo', 'doing', 'review', 'returned', 'blocked', 'done', 'skipped', 'unrecorded')
    WHEN 'sprint' THEN state IN ('planned', 'active', 'closed', 'cancelled')
    WHEN 'delivery' THEN state IN ('open', 'pushed', 'given_up')
    ELSE 1 END)
) STRICT;
CREATE INDEX item_parent ON item (parent, position);
CREATE INDEX item_state ON item (kind, state);
CREATE UNIQUE INDEX one_running ON item (kind) WHERE kind = 'sprint' AND state = 'active';

-- State, title and texts of a sprint and of a delivery stand in item, as those of an issue do; their tasks lie below it.
CREATE TABLE sprint (
  item TEXT PRIMARY KEY REFERENCES item (id), -- the day it starts: 2027-01-01
  goal TEXT,
  "from" INTEGER NOT NULL,
  "to" INTEGER NOT NULL,
  reached INTEGER CHECK (reached IN (0, 1)),
  reason TEXT
) STRICT;

CREATE TABLE delivery (
  item TEXT PRIMARY KEY REFERENCES item (id), -- B307
  opened INTEGER, -- null: imported, batches.tsv has no time
  stop_at INTEGER,
  pushed INTEGER,
  "commit" TEXT,
  confirmed TEXT, -- JSON: the points
  reason TEXT,
  template_version INTEGER
) STRICT;

CREATE TABLE issue (
  item TEXT PRIMARY KEY REFERENCES item (id),
  template TEXT,
  template_version INTEGER,
  role_wanted TEXT,
  priority TEXT CHECK (priority IN ('high', 'medium', 'low')),
  priority_told TEXT, -- the words of the user who named it: no figure changes it
  first TEXT,
  small INTEGER NOT NULL DEFAULT 0 CHECK (small IN (0, 1)),
  size TEXT CHECK (size IN ('XS', 'S', 'M', 'L', 'XL')),
  estimate_raw_h REAL CHECK (estimate_raw_h >= 0),
  estimate_h REAL CHECK (estimate_h >= 0),
  estimate_low_h REAL CHECK (estimate_low_h >= 0),
  estimate_high_h REAL CHECK (estimate_high_h >= 0),
  imported_min INTEGER,
  sprint TEXT REFERENCES sprint (item),
  delivery TEXT REFERENCES delivery (item),
  joined_commit TEXT,
  worktree TEXT,
  branch TEXT,
  started INTEGER,
  finished INTEGER,
  FOREIGN KEY (template, template_version) REFERENCES template (name, version)
) STRICT;

CREATE TABLE task (
  item TEXT PRIMARY KEY REFERENCES item (id),
  key TEXT NOT NULL,
  round INTEGER NOT NULL DEFAULT 1,
  submitted_by TEXT REFERENCES user (id),
  skipped_reason TEXT,
  workflow_state TEXT -- of workflow.toml, when it says more than the state of the item: 待测 for doing
) STRICT;

CREATE TABLE assignment (
  number INTEGER PRIMARY KEY,
  user TEXT NOT NULL REFERENCES user (id),
  task TEXT NOT NULL REFERENCES task (item),
  duty TEXT NOT NULL CHECK (duty IN ('author', 'reviewer')),
  since INTEGER NOT NULL,
  until INTEGER,
  end_reason TEXT
) STRICT;
CREATE UNIQUE INDEX assignment_author ON assignment (task) WHERE duty = 'author' AND until IS NULL;
CREATE INDEX assignment_user ON assignment (user);

CREATE TABLE session (
  number INTEGER PRIMARY KEY,
  user TEXT REFERENCES user (id), -- null: the old line names nobody
  run TEXT REFERENCES run (id),
  task TEXT NOT NULL REFERENCES item (id),
  "from" INTEGER NOT NULL,
  "to" INTEGER,
  minutes INTEGER,
  source TEXT NOT NULL
) STRICT;
CREATE INDEX session_task ON session (task);


CREATE TABLE claim (
  issue TEXT NOT NULL REFERENCES issue (item),
  pattern TEXT NOT NULL,
  PRIMARY KEY (issue, pattern)
) STRICT;

CREATE TABLE section (
  item TEXT NOT NULL REFERENCES item (id),
  name TEXT NOT NULL,
  position INTEGER NOT NULL,
  text TEXT NOT NULL,
  version INTEGER NOT NULL DEFAULT 1,
  changed INTEGER NOT NULL, -- number of the last change
  PRIMARY KEY (item, position) -- not the name: an old issue has a heading twice (11.3)
) STRICT;

CREATE TABLE entry (
  number INTEGER PRIMARY KEY,
  item TEXT NOT NULL REFERENCES item (id),
  at INTEGER, -- null: an old line without a date
  user TEXT REFERENCES user (id), -- null: an old line; the name it had stands in the text
  run TEXT REFERENCES run (id),
  kind TEXT NOT NULL CHECK (kind IN ('log', 'comment')),
  text TEXT NOT NULL,
  version INTEGER NOT NULL DEFAULT 1,
  edited INTEGER,
  withdrawn INTEGER,
  answers INTEGER REFERENCES entry (number) DEFERRABLE INITIALLY DEFERRED -- the files give them in another order
) STRICT;
CREATE INDEX entry_item ON entry (item, number);

CREATE TABLE review (
  number INTEGER PRIMARY KEY,
  kind TEXT NOT NULL DEFAULT 'task' CHECK (kind IN ('task', 'first')), -- first: a line of returns.tsv (11.1)
  item TEXT NOT NULL REFERENCES item (id), -- the task; of a line of returns.tsv the issue
  delivery TEXT REFERENCES delivery (item), -- only of a line of returns.tsv
  round INTEGER,
  user TEXT REFERENCES user (id),
  verdict TEXT NOT NULL CHECK (verdict IN ('pass', 'return')),
  text TEXT NOT NULL,
  fault_task TEXT REFERENCES task (item),
  fault TEXT, -- of an integration test: 'T0001:code join'
  cause TEXT,
  at INTEGER,
  CHECK (kind = 'first' OR (round IS NOT NULL AND at IS NOT NULL))
) STRICT;
CREATE INDEX review_item ON review (item, round);

CREATE TABLE link (
  item TEXT NOT NULL REFERENCES item (id),
  kind TEXT NOT NULL CHECK (kind IN ('file', 'commit', 'branch', 'page', 'url')),
  target TEXT NOT NULL,
  label TEXT,
  PRIMARY KEY (item, kind, target)
) STRICT;

-- All links between issues, at both ends (DESIGN.md, 3.3): `from` contains, waits for, comes after ... `to`. One row for two and a
-- kind; an ended one stays, with why, and is open again when it is made again.
CREATE TABLE issue_link (
  "from" TEXT NOT NULL REFERENCES item (id),
  "to" TEXT NOT NULL REFERENCES item (id),
  kind TEXT NOT NULL CHECK (kind IN ('contains', 'waits_for', 'after', 'part_of', 'found_in', 'relates')),
  planned INTEGER NOT NULL DEFAULT 0 CHECK (planned IN (0, 1)), -- meant for the delivery, and not through yet
  since INTEGER,
  until INTEGER, -- 0: it has ended, and the old ledger does not say when
  reason TEXT,
  by TEXT REFERENCES user (id),
  red TEXT, -- why an issue was taken out of a delivery
  cause TEXT,
  repeat TEXT,
  PRIMARY KEY ("from", "to", kind),
  CHECK ("from" <> "to")
) STRICT;
CREATE INDEX issue_link_to ON issue_link ("to");
CREATE TABLE sprint_issue (
  sprint TEXT NOT NULL REFERENCES sprint (item),
  issue TEXT NOT NULL REFERENCES issue (item),
  chosen TEXT NOT NULL CHECK (chosen IN ('start', 'later', 'not')),
  by TEXT REFERENCES user (id),
  reason TEXT,
  outcome TEXT CHECK (outcome IN ('done', 'back', 'dropped')),
  delivery TEXT REFERENCES delivery (item),
  red TEXT,
  cause TEXT,
  PRIMARY KEY (sprint, issue)
) STRICT;


CREATE TABLE mark (
  number INTEGER PRIMARY KEY,
  item TEXT UNIQUE REFERENCES item (id),
  finding TEXT UNIQUE, -- F0088; the findings come with slice 3
  c INTEGER, m INTEGER, r INTEGER, g INTEGER, u INTEGER,
  ground TEXT,
  user TEXT REFERENCES user (id),
  at INTEGER, -- null: imported, scores.tsv has no time
  CHECK ((item IS NULL) <> (finding IS NULL))
) STRICT;

CREATE TABLE waiver (
  number INTEGER PRIMARY KEY,
  item TEXT NOT NULL REFERENCES item (id),
  rule TEXT NOT NULL,
  reason TEXT NOT NULL,
  user TEXT NOT NULL REFERENCES user (id),
  at INTEGER NOT NULL
) STRICT;

CREATE TABLE import_file (
  path TEXT PRIMARY KEY,
  sha256 TEXT NOT NULL,
  content BLOB -- as the file was; not in the history, which has its sum
) STRICT;

CREATE TABLE import_key (
  source TEXT NOT NULL,
  key TEXT NOT NULL,
  id TEXT NOT NULL,
  PRIMARY KEY (source, key)
) STRICT;

-- The history. The short columns stand before the long ones, so that a search does not read those.
CREATE TABLE change (
  seq INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,
  user TEXT NOT NULL REFERENCES user (id) DEFERRABLE INITIALLY DEFERRED,
  run TEXT,
  for_user TEXT,
  request TEXT, -- the Idempotency-Key
  fingerprint TEXT NOT NULL,
  item TEXT, -- the main one
  items TEXT NOT NULL, -- all which it touched: ' T0001 T0001.2 '
  verb TEXT NOT NULL,
  reason TEXT,
  answer TEXT NOT NULL, -- JSON
  fields TEXT NOT NULL -- JSON: [{table, key, before, after}]; [] keeps only the answer for a request sent again
) STRICT;
CREATE INDEX change_request ON change (request) WHERE request IS NOT NULL;
CREATE INDEX change_item ON change (item);
CREATE INDEX change_run ON change (run) WHERE run IS NOT NULL;
CREATE TRIGGER change_stays BEFORE UPDATE ON change BEGIN SELECT RAISE(ABORT, 'the history is not changed'); END;
CREATE TRIGGER change_is_kept BEFORE DELETE ON change BEGIN SELECT RAISE(ABORT, 'the history is not deleted'); END;

-- What was done about the test machines (DESIGN.md, 6.3). What is measured there lies in a database of its own.
CREATE TABLE machine_action (
  number INTEGER PRIMARY KEY,
  at INTEGER NOT NULL,
  user TEXT NOT NULL REFERENCES user (id),
  run TEXT REFERENCES run (id),
  action TEXT NOT NULL CHECK (action IN ('hold', 'free', 'drain', 'undrain', 'tidy', 'propose', 'take')),
  machine TEXT,
  delivery TEXT, -- b307, as its worktrees begin
  size INTEGER,
  problem INTEGER,
  why TEXT,
  CHECK (problem IS NOT NULL OR why IS NOT NULL)
) STRICT;
