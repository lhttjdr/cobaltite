# The refusal of 392 in Java, with three programs beside it: usage, in the worktree: bash it309/java-held.sh. At 6433c349e0 (308) none of the four is refused, at 88bceb1b8a a.cbl is. All that Java tells is shown, the notes too.
T=${CARGO_TARGET_DIR:-target}; cargo build --locked -p cobaltite-cli 2>&1 | tail -1; git log -1 --oneline
for f in a one sep noalloc; do echo "== $f"; $T/debug/cobaltite java --dialect MF --format fixed -o /tmp/sub309-$f it309/java-held/$f.cbl 2>&1; echo "exit $?"; done; rm -rf /tmp/sub309-*
