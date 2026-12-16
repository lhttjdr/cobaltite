#!/bin/sh
# Runs the download (jobs-guides.sh, or the script given after the log), and stops it when the
# disk has less than 3G free. Run it from the root of the repository, with the file for its log:
#
#   sh tools/mf-manuals/guarded.sh /tmp/mf-guides.log
#
# It stops only what it started itself.
set -u
LOG=$1
shift
sh "${@:-tools/mf-manuals/jobs-guides.sh}" >> "$LOG" 2>&1 &
job=$!
# The processes which the one with this number started, and theirs.
children() { ps -ef | awk -v p="$1" '$3 == p { print $2 }'; }
stop() {
  for c in $(children "$1"); do stop "$c"; done
  kill "$1" 2>/dev/null
  taskkill /F /PID "$1" >/dev/null 2>&1
}
while kill -0 "$job" 2>/dev/null; do
  free=$(df -k . | awk 'NR == 2 { print $4 }')
  if [ "$free" -lt 3145728 ]; then
    echo "GUARD: less than 3G free ($free KB), stopping" >> "$LOG"
    stop "$job"
    exit 2
  fi
  sleep 30
done
wait "$job"
echo "DONE exit $?" >> "$LOG"
