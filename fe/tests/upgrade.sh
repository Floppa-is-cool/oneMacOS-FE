#!/bin/sh
# SPDX-License-Identifier: MIT
# Run in the source root with trusted FE 12 and FE 13 APKs and the generated FE 13 Pins.java.
set -eu
prior=$(realpath "$1")
next=$(realpath "$2")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
java -m jdk.compiler/com.sun.tools.javac.Main -proc:none -d "$tmp" fe/android/Stage.java "$3" fe/tests/TrialUpgrade.java
cd "$tmp"
java dev.onemacos.fe.TrialUpgrade "$prior" "$next"
sh -n rollback.sh
unzip -q "$prior" 'assets/fe/*'
cd assets/fe
mkdir -p bin config
cp oneios_root.sh bin/
cp runtime/scripts/oneios_switch.sh .
cp runtime/lib/x520.conf config/xnuhost.conf
sha256sum runtime.sha256 | cut -d' ' -f1 > .fe-owner
touch .fe-installed
# Isolate the fixture from any unrelated oneios-tool running on the build host.
printf '%s\n' '#!/bin/sh' 'exit 1' > bin/pidof
chmod 755 bin/pidof
export PATH="$PWD/bin:$PATH"
echo bad >> config/xnuhost.conf
if sh ../../update.sh >/dev/null 2>&1; then echo 'Modified config accepted' >&2; exit 1; fi
test -f .fe-installed
cp runtime/lib/x520.conf config/xnuhost.conf
sh ../../update.sh >/dev/null
test -f .fe-previous
test ! -f .fe-installed
cmp .fe-owner ../../new-list
echo 'FE 12 migration verified. Modified config refused. Rollback script checked.'
