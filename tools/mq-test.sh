#!/usr/bin/env bash
# Runs the tests against a real IBM MQ queue manager, which are ignored without one: those of the
# setup (tests/mq_queue_manager.rs) and the mode "ibm-mq" (tests/mq_mode.rs), with the feature mq.
#
#   COBALTITE_MQ_LICENSE=accept bash tools/mq-test.sh [options of cargo test] [-- options of the tests]
#
# From the root of the repository, on Linux x64 with sudo, such as the build machine on EC2. The
# queue manager is that of tools/mq-qm.sh, which tells what it takes from IBM and under which
# licence; it refuses to start unless that licence is accepted. Without COBALTITE_MQ_KEEP=1 the
# container is removed after the tests; with it, it is cobaltite-mq, which stays.
#
# The options after `--` go to the test binary after `--include-ignored`, so that `-- --nocapture`
# or a name filter cannot take its place. COBALTITE_MQ_DRY_RUN=1 prints the command of cargo, one
# word a line, and starts nothing (tests/mq_queue_manager.rs checks it).
set -euo pipefail

cargo_options=()
test_options=()
after=
for option in "$@"; do
  if [ -z "$after" ] && [ "$option" = -- ]; then
    after=1
  elif [ -n "$after" ]; then
    test_options+=("$option")
  else
    cargo_options+=("$option")
  fi
done
command=(cargo test -p cobaltite-cli --features mq --test mq_queue_manager --test mq_mode --locked "${cargo_options[@]}" -- --include-ignored "${test_options[@]}")

if [ -n "${COBALTITE_MQ_DRY_RUN:-}" ]; then
  printf '%s\n' "${command[@]}"
  exit 0
fi
. "$(dirname "${BASH_SOURCE[0]}")/mq-qm.sh"
"${command[@]}"
