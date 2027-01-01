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
