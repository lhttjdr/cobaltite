import test from "node:test";
import assert from "node:assert/strict";
import { decide } from "./guard.mjs";

const bash = (command, extra = {}) => decide({ tool_name: "Bash", tool_input: { command }, ...extra })?.[0] ?? null;
const EC2 = "C:/Users/lhttjdr/.cobaltite/ec2";

test("local builds are refused", () => {
  for (const c of [
    "cargo test -p cobaltite-rules",
    "cd crates && cargo check --locked",
    "RUST_BACKTRACE=1 cargo build",
    "~/.cargo/bin/cargo.exe clippy",
    "bash -c 'cd x; cargo test'",
    "pwsh -Command \"cargo build\"",
    "x=$(cargo --version)",
    "bash <<'E'\ncargo test\nE",
    "time cargo run",
  ]) assert.equal(bash(c), "deny", c);
});

test("cargo on the box, and texts about cargo, pass", () => {
  for (const c of [
    `${EC2}/ec2.sh t0689-rules-data 'cargo test --locked -p cobaltite-rules | tail -5'`,
    `${EC2}/box.sh run "cd src && cargo check"`,
    `cd ${EC2} && ./r.sh 'pgrep -x cargo'`,
    "grep -rn 'cargo test' docs",
    "git log --grep=cargo",
    "git commit -m \"Run cargo test; cargo check on the box\"",
    "git add Cargo.toml Cargo.lock",
    "cat >> notes.md <<'E'\ncargo test -p x\nE",
    "ls ~/.cargo/registry",
  ]) assert.equal(bash(c), null, c);
});

test("the private folder is refused, excluding it is not", () => {
  for (const c of ["ls /c/--BUNNY--", "du -sh 'C:/--BUNNY--/x'", "cd /c && ls --BUNNY--", "Get-ChildItem C:\\--BUNNY--"])
    assert.equal(bash(c), "deny", c);
  for (const c of ["find /c -not -path '*/--BUNNY--*' -name '*.md'", "git commit -m 'never touch C:/--BUNNY--'"])
    assert.equal(bash(c), null, c);
});

test("only the PM starts and stops the box", () => {
  const sub = { agent_id: "a1", agent_type: "runtime-engineer" };
  assert.equal(bash(`${EC2}/box.sh up`, sub), "deny");
  assert.equal(bash(`bash ${EC2}/box.sh down`, sub), "deny");
  assert.equal(bash(`${EC2}/box.sh status`, sub), null);
  assert.equal(bash(`${EC2}/box.sh up`, { agent_type: "pm" }), null);
  assert.equal(bash(`${EC2}/box.sh destroy`), "ask");
});
