#!/bin/sh
# Use OneiOS's non-root fixture mode. No adb, Android services or real device nodes.
set -eu
[ "$(id -u)" != 0 ] || exit 2
cd "$(dirname "$0")/.."
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
S=$T/data/local/tmp/oneios
R=$S/runtime
mkdir -p "$T/bin" "$R/bin" "$R/lib" "$S/config"
mkdir -p "$T/sys/class/power_supply/battery"
echo 320 >"$T/sys/class/power_supply/battery/temp"
cp fe/xnuhost.conf "$R/lib/x520.conf"
cp fe/xnuhost.conf "$S/config/xnuhost.conf"
cat >"$T/bin/getprop" <<'PROPS'
#!/bin/sh
case "$1" in
    ro.product.model) echo "${MODEL-SM-X520}" ;;
    ro.product.device) echo "${DEVICE-gts10fewifi}" ;;
    ro.soc.model) echo "${SOC-s5e8855}" ;;
    init.svc.cameraserver|init.svc.wificond|init.svc.netd|init.svc.bluetooth)
        if [ -f "$ONEIOS_TEST_ROOT/stopped.${1#init.svc.}" ]; then echo stopped; else echo running; fi ;;
esac
PROPS
cat >"$T/bin/setprop" <<'PROPS'
#!/bin/sh
[ "$1" = ctl.stop ] || exit 1
touch "$ONEIOS_TEST_ROOT/stopped.$2"
PROPS
chmod 755 "$T/bin/setprop"
mkdir -p "$T/system/etc/init" "$T/proc"
echo 'MemAvailable: 8192000 kB' >"$T/proc/meminfo"
for service in cameraserver wificond netd bluetooth; do
    echo "service $service /system/bin/$service" >>"$T/system/etc/init/fe.rc"
done
cat >"$R/bin/xnuhost" <<'HOST'
#!/bin/sh
[ "$1" = --host-info ] || exit 42
echo "host-info: device=${PROFILE-galaxy-tab-s10-fe-wifi} takeover=untested engine=ikernel metal=required (fixture)"
HOST
cat >"$R/bin/ikernel-gpuhost" <<'GPU'
#!/bin/sh
[ "$*" = --check-metal ] && [ "$ONEIOS_REQUIRE_METAL" = 1 ] || exit 40
echo "reims-vgpu: hardware Metal via Vulkan on ${GPU-Samsung Xclipse 540}"
[ -n "${NO_READY:-}" ] || echo 'gpu-host: hardware Metal ready'
exit "${METAL_EXIT:-0}"
GPU
cat >"$R/bin/x520" <<'VK'
#!/bin/sh
[ -n "${BAD_PIXEL:-}" ] || echo 'FE Vulkan probe OK'
exit "${VK_EXIT:-0}"
VK
printf '#!/bin/sh\nexit 42\n' >"$R/bin/ikernel"
chmod 755 "$T/bin/getprop" "$R"/bin/*
(cd "$R" && sha256sum bin/* lib/*) >"$S/runtime.sha256"
check() { env ONEIOS_TEST_ROOT="$T" "$@" sh runtime/scripts/oneios_switch.sh --fe-preflight; }
reject() {
    if check "$@" >"$T/log" 2>&1 || ! grep -q '^PREFLIGHT REFUSED:' "$T/log"; then
        cat "$T/log"; echo "unexpected verdict $*" >&2; exit 1
    fi
}
check >"$T/log"
grep -Fx 'FE PREFLIGHT OK' "$T/log"
ONEIOS_TEST_ROOT="$T" sh runtime/scripts/oneios_switch.sh --takeover-stops >"$T/stops.log"
[ -f "$T/stopped.cameraserver" ]
for service in wificond netd bluetooth; do
    [ ! -e "$T/stopped.$service" ] || { echo "unexpected service stop: $service"; exit 1; }
done
echo 'FE service policy passed'
reject MODEL=SM-X620
reject DEVICE=a56x
reject SOC=
echo 550 >"$T/sys/class/power_supply/battery/temp"
reject
echo 320 >"$T/sys/class/power_supply/battery/temp"
reject PROFILE=automatic
reject GPU='Samsung Xclipse 5400'
reject GPU=llvmpipe
reject NO_READY=yes
reject METAL_EXIT=124
reject BAD_PIXEL=1
reject VK_EXIT=1
echo 'ikernel-gpu-driver=auto' >>"$S/config/xnuhost.conf"
reject
cp fe/xnuhost.conf "$S/config/xnuhost.conf"
echo corruption >>"$R/bin/x520"
reject
grep -q 'does not match its SHA-256' "$T/log"
echo 'FE gate passed, including 13 negative cases'
