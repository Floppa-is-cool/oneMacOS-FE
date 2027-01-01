# Rebuild the experimental FE16 APK

The source branch is `source/fe16` in Floppa-is-cool/oneMacOS-FE. Check out the exact revision in the [download report](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe16) and run `git submodule update --init app external/ikernel-oneios`. Alternatively extract the full FE16 tar.zst. That archive contains both source trees, including the OneOS model at `a0415b96d5b37bec46780b7b9018f7fc8582954b` and iDroid at `1a7bdada05131e92e64c99215f5cbeb6381c6528`. The optional iOS authentication and installer submodules are unused.

The starting point is the [published FE15 source](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/6729db77edcafe947f47682393f92ead0d40db14). Its [build history](FE15-build.md) describes the earlier ordered patch recovery. No older patch series needs to be reapplied.

## Inputs and build

Use a non-root Linux x86-64 Bash shell from the source directory. Use Rust 1.101.0, NDK r28c, JDK 21, Kotlin 2.4.21, Android platform 37 revision 2 and build tools 37.0.0. Set JAVA_HOME, ANDROID_HOME and KOTLIN_HOME. Install git, a C/C++ toolchain, pkg-config, Perl, patch, curl, jq, OpenSSL, zip and unzip. The initial Rust build needs access to pinned dependencies. For tests use Node with Playwright, Chromium and local sockets.

The verified FE15 APK supplies unchanged binary dependencies including Reims, the on-device oneios-tool, guest plugins, setup files, licenses and the FE7 rollback overlay. This matches the earlier [FE packaging method](BUILD.md). No Apple system image or device access is needed. The published APK reuses the private FE15 test signing key and package. Rebuilds below generate a fresh private key and cannot update an installed copy signed with another key. Keep your key private. Toolchain paths, archive metadata and signatures can change the APK hash. The commands below assume an unmodified source tree. Record your own revision and use the dirty flag if modifying it.

```bash
set -euo pipefail
export NDK=$ANDROID_HOME/ndk/28.2.13676358
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/build-tools/37.0.0:$KOTLIN_HOME/bin:$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export SOURCE_DATE_EPOCH=1798754213
rustup target add aarch64-linux-android aarch64-unknown-none
if test -f FE16-REVISION; then rev=$(cat FE16-REVISION); else rev=$(git rev-parse HEAD); fi
B=$(mktemp -d)
A=$B/apk
R=$A/assets/fe/runtime
T=$PWD/tools/oneios-tool/target/debug/oneios-tool
J=$ANDROID_HOME/platforms/android-37/android.jar
prior=$B/OneMacOS-FE-15-Test.apk
out=$B/OneMacOS-FE-16-Test.apk
mkdir -p "$A"/{classes,dex} "$B"/{model,sign,stage/bin}
curl -fL https://raw.githubusercontent.com/Floppa-is-cool/oneMacOS-FE/fb50c06e8cfee868e1dbf8c03f91dd3df74baefc/OneMacOS-FE-15-Test.apk -o "$prior"
echo "68df6ea48c9bf2c12ea86532a785d11d76795a09cd259dabcd6fd14a6735291f  $prior" | sha256sum -c -
apksigner verify "$prior"
unzip -q "$prior" 'assets/fe*' 'assets/licenses/*' -d "$A"
(cd "$A/assets/fe"; sha256sum -c setup.sha256; cd runtime; sha256sum -c ../runtime.sha256)
cmp fe/xnuhost.conf "$R/lib/x520.conf"
for f in oneios_switch.sh oneios_return.sh; do cmp runtime/scripts/"$f" "$R/scripts/$f"; done

cargo build --manifest-path tools/oneios-tool/Cargo.toml --locked -p oneios-tool
(
  cd runtime
  export CC_aarch64_linux_android=$PWD/ndk-cc
  export AR_aarch64_linux_android=$(./ndk-cc --oneios-print-ar)
  export RUSTFLAGS='-C target-feature=+crt-static'
  cargo build --locked --release --target aarch64-linux-android -p xnuhost --bin xnuhost
  llvm-strip -o "$B/stage/bin/xnuhost" target/aarch64-linux-android/release/xnuhost
)
(
  cd runtime/ikernel
  cargo build --locked --release --target aarch64-linux-android --bin ikernel
  cp target/aarch64-linux-android/release/ikernel "$B/stage/bin/"
)
(
  cd runtime/ikernel-gpuhost
  cargo build --locked --release --target aarch64-linux-android --bin ikernel-gpuhost
  llvm-strip -o "$B/stage/bin/ikernel-gpuhost" target/aarch64-linux-android/release/ikernel-gpuhost
)
cp "$B"/stage/bin/{ikernel,xnuhost,ikernel-gpuhost} "$R/bin/"
sed -i '1s/fe15/fe16/' "$R/NOTICE"
head -c "$(wc -c < fe/NOTICE)" "$R/NOTICE" | cmp fe/NOTICE -
sh runtime/package/elf-check.sh --api 33 "$R"
"$T" package check "$R"
"$T" package manifest "$R" 0.1.125-fe16 "$rev" 0 0.4.74 0
(cd "$R"; sha256sum runtime.json; jq -r '.files[]|"\(.sha256)  \(.path)"' runtime.json) >"$A/assets/fe/runtime.sha256"
(cd "$R"; sha256sum -c ../runtime.sha256; jq -r '.files[] | select(.mode=="0755") | .path' runtime.json | cmp - ../executable)
printf 'package dev.onemacos.fe; final class Pins { static final String SWITCH="%s", LIST="%s"; }\n' \
  "$(sha256sum "$R/scripts/oneios_switch.sh" | cut -d' ' -f1)" \
  "$(sha256sum "$A/assets/fe/runtime.sha256" | cut -d' ' -f1)" >"$A/Pins.java"

mkdir -p "$B/model/app-android/core"
cp -a app/app-android/core/model "$B/model/app-android/core/"
(cd "$B/model"; patch -p1) < fe/0001-sm-x520-preflight.patch
kotlinc -J-Xmx2g "$B/model/app-android/core/model/src/main/kotlin" -d "$B/model.jar"
d8 --min-api 33 --lib "$J" --output "$B/model.zip" "$B/model.jar" "$KOTLIN_HOME/lib/kotlin-stdlib.jar"
(
  umask 077
  openssl rand -hex 24 > "$B/sign/pass"
  keytool -genkeypair -alias fe16 -keystore "$B/sign/test.p12" -storepass:file "$B/sign/pass" \
    -keyalg RSA -keysize 3072 -dname 'CN=OneMacOS FE 16 Local Test' -validity 3650
)
aapt2 compile --dir fe/android/res -o "$A/res.zip"
aapt2 link -I "$J" -A fe/android/assets --manifest fe/android/AndroidManifest.xml -o "$A/base.apk" "$A/res.zip"
javac -proc:none --release 17 -cp "$J:$B/model.jar:$KOTLIN_HOME/lib/kotlin-stdlib.jar" -d "$A/classes" fe/android/*.java "$A/Pins.java"
(
  cd "$A"
  jar cf ui.jar -C classes .
  d8 --min-api 33 --lib "$J" --output dex ui.jar "$B/model.zip"
  cp base.apk unaligned.apk
  zip -qj unaligned.apk dex/*.dex
  zip -q -0 -r unaligned.apk assets/licenses
  zip -q -6 -r unaligned.apk assets/fe assets/fe7
  zipalign -f -p 4 unaligned.apk aligned.apk
  apksigner sign --ks "$B/sign/test.p12" --ks-pass file:"$B/sign/pass" --v4-signing-enabled false --out "$out" aligned.apk
)
apksigner verify --verbose --print-certs "$out"
aapt2 dump badging "$out" | sed -n '1,5p'
zipalign -c 4 "$out"
unzip -tq "$out"
sh fe/tests/upgrade.sh "$prior" "$out" "$A/Pins.java"
sha256sum "$out"
```

## Host regressions

The [scheduling tests](FE16-performance.md) cover memory and app policy. The [surface comparison](FE16-upstream.md) requires both git revisions. The last command includes guest memory copy tests. See the download report for the matching FE15 failures on this host. Compare with the same filters and host before diagnosing a regression. The [tablet checklist](FE16.md) describes the evidence still needed from a manually started session.

```bash
sh fe/test.sh
sh runtime/scripts/test-cpu-cap.sh
sh runtime/scripts/test-return-failsafes.sh
CHROMIUM=/usr/bin/chromium node fe/test-launcher.cjs
node fe/test-relay.mjs "$T"
cargo test --locked --manifest-path runtime/Cargo.toml -p xnuhost --lib -- ikernel_host::touch ikernel_host::pen_link ikernel_host::net_uplink ikernel_host::bt_link ikernel_host::options ikernel_host::scanout_link ikernel_host::hid ikernel_host::bridge ikernel_host::thermal_link pen::tests x520 pitch --test-threads=1
cargo test --locked --manifest-path runtime/Cargo.toml -p onebridges --lib -- wifi:: bt:: --test-threads=1
cargo test --locked --manifest-path tools/oneios-tool/Cargo.toml -p oneios-fwprep -- macos:: fe_session localfd:: macnet:: --test-threads=1
cargo test --locked --manifest-path runtime/ikernel-gpuhost/Cargo.toml -- --test-threads=1
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- bt::tests:: bt_serial_stat macos_bluetooth macos_radio_tree dns_ gpu::tests:: iokit::tests::reader_ only_guest_init_can_end_the_session_via_reboot --test-threads=1
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- bt::tests:: bt_serial_stat macos_bluetooth macos_radio_tree macos_scroll macos_display macos_trackpad pointer::tests hid_ wifi::tests bsd_if::tests resolve4 netsrc_libinfo_query necp_ipv6_flags tcp_endpoints_tracks bound_interface_options --test-threads=1
```
