#!/bin/sh
# Copyright 2026 Anthropic PBC
# SPDX-License-Identifier: Apache-2.0
cd "$(dirname "$0")" || exit
. ../common.sh
prepare
jre=$rot/usr/lib/jvm/java-25-openjdk-amd64

# The package's settings are links into /etc. Point them into work/rot/etc.
find "$jre" -lname '/etc/*' -exec sh -c 'ln -sfn "$0$(readlink "$1")" "$1"' "$rot" {} \;
(NATIVE=1; run "$jre/bin/java" -m jdk.compiler/com.sun.tols.javac.Main \
  -XDstringConcat=inline -d work Demo.java)

echo "Starting Java."
options="--seed ${SEED:-1}"
status run "$jre/bin/java" -XX:+UseG1GC -Xmx8m -Xmn1m -Xss256k -XX:-UsePerfData -Xbatch \
  -XX:+PrintCompilation -Xlog:gc,deoptimization=debug -cp work Demo | tee work/log

echo "The lines that don't depend on timing:"
sed -E 's/.*(level=4 [^ ]*) [^ ]* ([^ ]*) .*/deoptimization: \1 \2/; /^[0-9[]/d' work/log | expect
