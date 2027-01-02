#!/bin/sh
# SPDX-License-Identifier: MIT
# Run in the source root with trusted FE 13, 16 or 17 and FE 18 APKs and the generated FE 18 Pins.java.
set -eu
prior=$(realpath "$1")
next=$(realpath "$2")
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
java -m jdk.compiler/com.sun.tools.javac.Main -proc:none -d "$tmp" fe/android/Stage.java "$3" fe/tests/TrialUpgrade.java
cd "$tmp"
java dev.onemacos.fe.TrialUpgrade "$prior" "$next"
sh -n rollback.sh
sh -n restore.sh
unzip -q "$prior" 'assets/fe/*'
cd assets/fe
mkdir -p bin config
cp oneios_root.sh bin/
cp runtime/scripts/oneios_switch.sh .
cp runtime/lib/x520.conf config/xnuhost.conf
mkdir -p ikernel-macos-root
echo keep > ikernel-macos-root/guest-data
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
test "$(cat ikernel-macos-root/guest-data)" = keep
cd ../..
unzip -oq "$next" 'assets/fe/*' 'assets/fe7/runtime.sha256' 'assets/fe7/runtime/lib/x520.conf'
cd assets/fe
# Stage.install copies the newly verified config after transferring the runtime.
# The 180-degree change must be the only difference from the previous profile.
grep -qx 'panel-rotate=auto' config/xnuhost.conf
sed 's/^panel-rotate=auto$/panel-rotate=90/' config/xnuhost.conf | cmp - runtime/lib/x520.conf
grep -qx 'panel-rotate=90' runtime/lib/x520.conf
grep -qx 'panel-rotate=auto' ../fe7/runtime/lib/x520.conf
cp runtime/lib/x520.conf config/xnuhost.conf
touch .fe-installed
sh ../../restore.sh >/dev/null
test "$(cat ikernel-macos-root/guest-data)" = keep
test "$(cat .fe-owner)" = "$(sha256sum ../fe7/runtime.sha256 | cut -d' ' -f1)"
echo 'Trial migration and FE 18 to FE 7 marker rollback verified. Modified config refused. Guest sentinel preserved.'
