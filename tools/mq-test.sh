#!/usr/bin/env bash
# Runs the tests against a real IBM MQ queue manager, which are ignored without one.
#
#   COBALTITE_MQ_LICENSE=accept bash tools/mq-test.sh [more options of cargo test]
#
# From the root of the repository, on Linux x64 with sudo, such as the build machine on EC2. The
# queue manager is that of tools/mq-qm.sh, which tells what it takes from IBM and under which
# licence; it refuses to start unless that licence is accepted. Without COBALTITE_MQ_KEEP=1 the
# container is removed after the tests; with it, it is cobaltite-mq, which stays.
set -euo pipefail

. "$(dirname "${BASH_SOURCE[0]}")/mq-qm.sh"
cargo test -p cobaltite-cli --test mq_queue_manager --locked "$@" -- --include-ignored
