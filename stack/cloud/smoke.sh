#!/bin/bash
# Copyright 2026 Open Rattles contributors
# SPDX-License-Identifier: Apache-2.0
#
# smoke.sh IMAGE: runs the image read-only, as its own user, and checks the
# app answers over the network as the notes tests say it does. Then checks
# the image stays small and runs as a non-root user.
set -euo pipefail
image=$1
port=${SMOKE_PORT:-18080}
name=notes-smoke-$$
docker run -d --rm --read-only --cap-drop ALL --name "$name" -p "127.0.0.1:$port:8080" "$image" > /dev/null
trap 'docker rm -f "$name" > /dev/null 2>&1 || :' EXIT
base=http://127.0.0.1:$port
for _ in $(seq 50); do
  curl -fs "$base/health" > /dev/null && break
  sleep 0.2
done
fail() { echo "smoke: $*" >&2; docker logs "$name" >&2 || :; exit 1; }
[ "$(curl -fs "$base/health")" = ok ] || fail "/health is not ok"
[ "$(curl -fs -X POST -d '{"text": "<b>hi</b>"}' "$base/api/notes")" = '{"count":1}' ] || fail "POST did not add a note"
[ "$(curl -fs "$base/api/notes")" = '{"notes":["<b>hi</b>"]}' ] || fail "the note is not listed"
curl -fs "$base/" | grep -qF '<li>&lt;b&gt;hi&lt;/b&gt;</li>' || fail "the page does not show the note escaped"
[ "$(curl -s -o /dev/null -w '%{http_code}' -X POST -d 'nope' "$base/api/notes")" = 400 ] || fail "a bad body was not refused"
[ "$(docker inspect -f '{{.Config.User}}' "$image")" = 65534:65534 ] || fail "the image does not run as nobody"
size=$(docker image inspect -f '{{.Size}}' "$image")
[ "$size" -lt 5000000 ] || fail "the image is $size bytes, over 5 MB"
echo "smoke: ok ($size bytes)"
