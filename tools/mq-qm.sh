#!/usr/bin/env bash
# Starts an IBM MQ queue manager in a container for the tests against a real IBM MQ, and waits
# until it answers through its client channel.
#
#   COBALTITE_MQ_LICENSE=accept bash tools/mq-qm.sh   the container cobaltite-mq, which stays;
#                                                     prints the variables the tests need
#   tools/mq-test.sh sources it, and so gets the variables exported. Sourcing it in an interactive
#   shell is refused: a refusal ends the shell which sources it.
#
# What it takes from IBM, all under one licence, L-HYGL-6STWD6 (IBM MQ Advanced for Developers
# 9.4), and only on the machine which runs it (docs/execution/communication.md, "IBM MQ against a real
# queue manager"):
#   - the image icr.io/ibm-messaging/mq 9.4.5.1-r1, pinned by its digest;
#   - the C redistributable client 9.4.5.1 for Linux x64, checked by its SHA-256, in ~/mq/redist;
#   - com.ibm.mq.allclient.jar and the jars it requires, copied from the image into ~/mq/java.
# Nothing of it goes into the repository, an artifact or another registry. The listener is bound
# to 127.0.0.1.
#
# It refuses to start without COBALTITE_MQ_LICENSE=accept, and with any image but the pinned one:
# another image may come under another licence (9.4.0 and 9.4.1 under L-CLXQ-ADXTK3; from 10.0.1
# on, usage data under L-GWLM-M6WVZU). Moving the pin is a change of this script, made after the
# licence of the new image is checked.
#
# On Linux x64 with sudo, such as the build machine on EC2. It takes Docker and unzip from apt if
# they are missing.
#
# Variables:
#   COBALTITE_MQ_LICENSE  accept: the licence L-HYGL-6STWD6 is accepted by whoever runs this
#   COBALTITE_MQ_IMAGE    may only repeat the pinned image
#   COBALTITE_MQ_KEEP     when sourced: the container cobaltite-mq, which stays, rather than one
#                         which is removed when the shell ends
#   COBALTITE_MQ_PORT     the port of the listener on 127.0.0.1, 1414
#   COBALTITE_MQ_WAIT     how many minutes the queue manager may take to start, 3
#   COBALTITE_MQ_HOME     where the clients and the password are kept, ~/mq
if [ "${BASH_SOURCE[0]}" != "$0" ] && [[ $- == *i* ]]; then
  echo "tools/mq-qm.sh is not sourced in an interactive shell: run it with bash, or source it from a script such as tools/mq-test.sh; nothing was started." >&2
  return 1
fi
set -euo pipefail

pinned=icr.io/ibm-messaging/mq:9.4.5.1-r1@sha256:28cd7e9dc413eced83b21e02cd3683966f19ef22867bbc7ca8c1ed19d062f986
licence="IBM MQ Advanced for Developers 9.4 (image, C client and Java client from the image): licence L-HYGL-6STWD6"
redist=9.4.5.1-IBM-MQC-Redist-LinuxX64.tar.gz
redist_sha256=d01fa65721639040755ab155291d1f6327bd429e4f503748abe0f3b3a04fa853
redist_url=https://public.dhe.ibm.com/ibmdl/export/pub/software/websphere/messaging/mqdev/redist/$redist
# The relocatable JAR files which com.ibm.mq.allclient.jar requires (IBM MQ 9.4.x, q134770_), and jms.jar.
jars="com.ibm.mq.allclient.jar bcprov-jdk18on.jar bcpkix-jdk18on.jar bcutil-jdk18on.jar org.json.jar jms.jar"

# Also when sourced: tools/mq-test.sh, which sources it, stops too. Diagnostics go to stderr.
stop() { echo "$1" >&2; exit 1; }

if [ "${COBALTITE_MQ_LICENSE:-}" != accept ]; then
  stop "$licence. Set COBALTITE_MQ_LICENSE=accept to accept it; nothing was started."
fi
image=${COBALTITE_MQ_IMAGE:-$pinned}
if [ "$image" != "$pinned" ]; then
  stop "only the image $pinned is under $licence; $image may come under another licence; nothing was started."
fi

keep=${COBALTITE_MQ_KEEP:-}
# Not sourced: the container stays, as nothing would use one which is removed at once.
[ "${BASH_SOURCE[0]}" = "$0" ] && keep=1
[ -n "$keep" ] && name=cobaltite-mq || name=cobaltite-mq-$$
port=${COBALTITE_MQ_PORT:-1414}
home=${COBALTITE_MQ_HOME:-$HOME/mq}
wait=${COBALTITE_MQ_WAIT:-3}

# unzip: the test of the clients reads the manifest of the jar.
for tool in docker:docker.io unzip:unzip; do
  if ! command -v "${tool%%:*}" >/dev/null; then
    sudo apt-get update -qq && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq "${tool#*:}" >/dev/null
  fi
done
docker=(sudo docker)

# The password of the user app: made once, kept in $home/secrets, mounted read-only where the
# image reads it (mq-container 9.4.5, internal/simpleauth/simpleauth.go). The container runs as
# another user, so the file is readable; the folder is not.
mkdir -p "$home/secrets" && chmod 700 "$home/secrets"
if [ ! -s "$home/secrets/mqAppPassword" ]; then
  (umask 022 && head -c 18 /dev/urandom | base64 | tr -d '/+=' > "$home/secrets/mqAppPassword")
fi
chmod 644 "$home/secrets/mqAppPassword"
password=$(cat "$home/secrets/mqAppPassword")

# The C client, of the version of the image.
if [ ! -e "$home/redist/lib64/libmqic_r.so" ]; then
  mkdir -p "$home/download"
  curl -fsSL -o "$home/download/$redist" "$redist_url"
  echo "$redist_sha256  $home/download/$redist" | sha256sum -c --quiet - || stop "$redist has not the SHA-256 $redist_sha256"
  rm -rf "$home/redist" && mkdir -p "$home/redist" && tar -xzf "$home/download/$redist" -C "$home/redist"
  rm -f "$home/download/$redist"
fi

if [ -z "$keep" ]; then
  trap '"${docker[@]}" rm -f "$name" >/dev/null 2>&1 || true' EXIT
fi
# A container which runs is used again only if it runs the pinned image; any other is removed, so
# that a kept container cannot get past the pin.
if [ "$("${docker[@]}" inspect -f '{{.State.Running}}' "$name" 2>/dev/null)" != true ] ||
   [ "$("${docker[@]}" inspect -f '{{.Config.Image}}' "$name" 2>/dev/null)" != "$pinned" ]; then
  "${docker[@]}" rm -f "$name" >/dev/null 2>&1 || true
  "${docker[@]}" run -d --name "$name" -p "127.0.0.1:$port:1414" \
    -e LICENSE=accept -e MQ_QMGR_NAME=COBALTITE -e MQ_ENABLE_EMBEDDED_WEB_SERVER=false \
    -v "$home/secrets/mqAppPassword:/run/secrets/mqAppPassword:ro" "$image" >/dev/null
fi
ready=
for _ in $(seq 1 $((wait * 12))); do
  if "${docker[@]}" exec "$name" dspmq -m COBALTITE 2>/dev/null | grep 'STATUS(Running)' >/dev/null; then ready=1; break; fi
  if [ "$("${docker[@]}" inspect -f '{{.State.Running}}' "$name")" != true ]; then
    "${docker[@]}" logs "$name" 2>&1 | tail -20 >&2; stop "the queue manager did not start"
  fi
  sleep 5
done
[ -n "$ready" ] || stop "the queue manager was not running after $wait minutes"

# The objects of the tests.
"${docker[@]}" exec -i "$name" runmqsc COBALTITE < "$(dirname "${BASH_SOURCE[0]}")/mq/cobaltite.mqsc" > "$home/runmqsc.log" 2>&1 ||
  { tail -20 "$home/runmqsc.log" >&2; stop "the objects of tools/mq/cobaltite.mqsc were not made"; }

# The Java client, from the image, so that it stays under L-HYGL-6STWD6.
mkdir -p "$home/java"
for jar in $jars; do
  [ -s "$home/java/$jar" ] || "${docker[@]}" cp "$name:/opt/mqm/java/lib/$jar" "$home/java/$jar" >/dev/null ||
    stop "$jar is not in /opt/mqm/java/lib of the image"
done
sudo chown -R "$(id -u):$(id -g)" "$home/java"

# The check through the client channel, as the tests connect: a message put to CBL.SETUP.QUEUE and
# got back by the C client's samples, as the user app with its password.
export MQSERVER="DEV.APP.SVRCONN/TCP/127.0.0.1($port)"
text="cobaltite $$ $(date +%s)"
printf '%s\n%s\n\n' "$password" "$text" | MQSAMP_USER_ID=app LD_LIBRARY_PATH="$home/redist/lib64" \
  "$home/redist/samp/bin/amqsputc" CBL.SETUP.QUEUE COBALTITE > "$home/check.log" 2>&1 ||
  { cat "$home/check.log" >&2; stop "amqsputc could not put a message through DEV.APP.SVRCONN as app"; }
printf '%s\n' "$password" | MQSAMP_USER_ID=app LD_LIBRARY_PATH="$home/redist/lib64" \
  "$home/redist/samp/bin/amqsgetc" CBL.SETUP.QUEUE COBALTITE >> "$home/check.log" 2>&1 || true
grep -F "message <$text>" "$home/check.log" >/dev/null ||
  { cat "$home/check.log" >&2; stop "amqsgetc did not get the message back through DEV.APP.SVRCONN as app"; }
unset MQSERVER

export COBALTITE_MQ="127.0.0.1($port)/DEV.APP.SVRCONN/COBALTITE"
export COBALTITE_MQ_USER=app
export COBALTITE_MQ_PASSWORD=$password
export COBALTITE_MQ_REDIST=$home/redist
export COBALTITE_MQ_JAVA=$home/java
if [ "${BASH_SOURCE[0]}" = "$0" ]; then
  # Quoted for the shell, also when the home holds spaces; the password itself is not printed.
  printf 'export COBALTITE_MQ=%q\n' "$COBALTITE_MQ"
  echo "export COBALTITE_MQ_USER=app"
  printf 'export COBALTITE_MQ_PASSWORD="$(cat %q)"\n' "$home/secrets/mqAppPassword"
  printf 'export COBALTITE_MQ_REDIST=%q\n' "$home/redist"
  printf 'export COBALTITE_MQ_JAVA=%q\n' "$home/java"
fi
