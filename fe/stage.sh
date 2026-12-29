#!/bin/sh
# Linux workstation. Only stage into a new root-owned directory, never switch or prepare.
set -eu
[ "$#" = 1 ] || { echo "usage: sh stage.sh EXTRACTED_RUNTIME" >&2; exit 2; }
kit=$(CDPATH= cd -- "$(dirname "$0")" && pwd)
rt=$(CDPATH= cd -- "$1" && pwd)
(cd "$kit" && sha256sum -c kit.sha256)
(cd "$rt" && sha256sum -c "$kit/runtime.sha256")
[ "$(adb get-state)" = device ] || exit 1
# Do not create the stage or invoke su on any other tablet.
prop() { adb shell getprop "$1" | tr -d '\r'; }
[ "$(prop ro.product.model):$(prop ro.product.device)" = SM-X520:gts10fewifi ] || exit 2
case "$(prop ro.soc.model | tr '[:upper:]' '[:lower:]')" in
    s5e8855|exynos1580|"exynos 1580") ;;
    *) echo "Unexpected SoC" >&2; exit 2 ;;
esac
stage=/data/local/tmp/oneios
root() { adb shell -T "su -c '$1'"; }
# mkdir without -p also rejects an existing symlink. The upstream CLI uses a separate temp dir.
root "set -e; test \"\$(id -u)\" = 0; umask 077; test ! -e /data/local/tmp/oneios-stage-tmp; test ! -L /data/local/tmp/oneios-stage-tmp; ! pidof xnuhost ikernel >/dev/null || exit 2; mkdir -m 700 $stage; cd $stage; mkdir -m 700 bin config" </dev/null
helper=$stage/bin/oneios_root.sh
digest=$(sha256sum "$kit/oneios_root.sh" | cut -d' ' -f1)
root "set -e; umask 077; cat >$helper; echo \"$digest  $helper\" | sha256sum -c -; chmod 700 $helper" <"$kit/oneios_root.sh"
for name in boot_status.sh OneOSBootStatus.dex oneos_boot_icon.png; do
    size=$(wc -c <"$kit/$name")
    digest=$(sha256sum "$kit/$name" | cut -d' ' -f1)
    root "sh $helper script $name $size $digest" <"$kit/$name"
done
"$kit/oneios-tool" phone stage runtime "$rt"
digest=$(sha256sum "$kit/runtime.sha256" | cut -d' ' -f1)
root "set -e; cd $stage; echo \"$digest  runtime.sha256\" | sha256sum -c -; cp runtime/lib/x520.conf config/xnuhost.conf; chmod 600 config/xnuhost.conf; cmp runtime/scripts/oneios_switch.sh oneios_switch.sh; cmp runtime/scripts/oneios_return.sh oneios_return.sh" </dev/null
echo 'Staged. Developer stage only. Use --fe-preflight while Android is active. The all-in-one APK needs a fresh stage.'
