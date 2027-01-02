import { expect, test } from "vitest";
import { candidates } from "../names";

const words = (text: string) => candidates(text).map((c) => c.word);

test.each([
  ["见studies/T1390.md，和 `it/B309.md`。", ["studies/T1390.md", "it/B309.md"]],
  ["selfcheck/T1331-points.md tasks/T1297-…md", ["selfcheck/T1331-points.md", "tasks/T1297-…md"]],
  ["emit.rs:120, (crates/…/lib.rs:399); design/copy-replace.md:12.", ["emit.rs:120", "crates/…/lib.rs:399", "design/copy-replace.md:12"]],
  ["lib.rs:1786-1789 uses.rs:2419,2450 a.rs:5–7", ["lib.rs:1786-1789", "uses.rs:2419,2450", "a.rs:5–7"]],
  ["/home/demo/Workspaces/koopa-rs-t1/crates/a.rs:1937 ~/.cobaltite/logs/b308-full.log", ["/home/demo/Workspaces/koopa-rs-t1/crates/a.rs:1937", "~/.cobaltite/logs/b308-full.log"]],
  ["fbc33ad993 on t1297-7a2 (0ba2047200b1b536ebac9091d2dcc4d865cc2bdb)", ["fbc33ad993", "0ba2047200b1b536ebac9091d2dcc4d865cc2bdb"]],
  ["T1268-2和T1268.2、B309：FILES-1278, CHK-143a", ["T1268-2", "T1268.2", "B309", "FILES-1278", "CHK-143a"]],
  ["**design/x.md:43,**", ["design/x.md:43"]],
  [".claude/rules/docs.md ../koopa-rs-t1/a.rs", [".claude/rules/docs.md", "../koopa-rs-t1/a.rs"]],
  // None of these is one.
  ["https://a.b/docs/a.md 20261231 1234567 e.g. 3.5 koopa-rs-t1297 XT1268 a.b", []],
])("%s", (text, found) => expect(words(text)).toEqual(found));

test("each stands at its place, also twice", () => {
  const text = "T0001 和 a.rs, T0001";
  expect(candidates(text).map((c) => text.slice(c.index, c.index + c.word.length))).toEqual(["T0001", "a.rs", "T0001"]);
});

test("the six COBOL extensions are candidates", () => {
  expect(words("a.cbl b.cob c.cobol d.pco e.cpy f.copy")).toEqual(["a.cbl", "b.cob", "c.cobol", "d.pco", "e.cpy", "f.copy"]);
});
