-- The index of the search (DESIGN.md, 15.5), in a file of its own. All of it can be built anew at any time.
CREATE TABLE doc (
  number INTEGER PRIMARY KEY,
  key TEXT NOT NULL UNIQUE, -- T1213, T1213-2, or a path from the root of the repository
  source TEXT NOT NULL CHECK (source IN ('database', 'disk', 'git')),
  stamp TEXT NOT NULL, -- of git the blob, of the disk size and time
  kind TEXT NOT NULL,
  space TEXT,
  lang TEXT,
  together TEXT NOT NULL, -- the same for the languages of one doc
  title TEXT NOT NULL,
  label TEXT NOT NULL, -- as the tree calls it
  state TEXT,
  category TEXT,
  closed INTEGER NOT NULL,
  at INTEGER
) STRICT;
CREATE INDEX doc_together ON doc (together);

CREATE TABLE part (
  number INTEGER PRIMARY KEY, -- the row in words
  doc INTEGER NOT NULL REFERENCES doc (number),
  kind TEXT, -- log, comment, review, row; else as its doc
  heading TEXT NOT NULL,
  "from" INTEGER NOT NULL, -- lines of the text, from 1 on
  "to" INTEGER NOT NULL,
  at INTEGER
) STRICT;
CREATE INDEX part_doc ON part (doc);
CREATE INDEX part_row ON part (heading) WHERE kind = 'row';

-- No text is kept here: the lines which are shown come from the source.
CREATE VIRTUAL TABLE words USING fts5(title, heading, text, content='', contentless_delete=1, tokenize='unicode61 remove_diacritics 0');

-- What a text may name. Whether it is there is asked when somebody wants to know.
CREATE TABLE named (
  name TEXT NOT NULL,
  doc INTEGER NOT NULL REFERENCES doc (number),
  line INTEGER NOT NULL,
  PRIMARY KEY (name, doc, line)
) STRICT, WITHOUT ROWID;
CREATE INDEX named_doc ON named (doc);

CREATE TABLE state (name TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;
