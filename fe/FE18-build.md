# Rebuild the experimental FE18 APK

The source branch is `source/fe18` in Floppa-is-cool/oneMacOS-FE. Check out the exact revision in the [download report](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe18) and run `git submodule update --init app external/ikernel-oneios`. Alternatively extract the full FE18 tar.zst. That archive contains both source trees, including the OneOS model at `a0415b96d5b37bec46780b7b9018f7fc8582954b` and iDroid at `1a7bdada05131e92e64c99215f5cbeb6381c6528`. The optional iOS authentication and installer submodules are unused.

The starting point is the [published FE17 source](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/6a5a148955d5a80a07af304bf72693eba2bab263). The [FE17 notes](FE17.md#build-notes) describe the native build. FE18 changes the signed display profile. All Rust changes since FE17 are unit tests. No older patch series needs to be reapplied.

## Inputs and build

Use a non-root Linux x86-64 Bash shell from the source directory. Use Rust 1.101.0, NDK r28c, JDK 21, Kotlin 2.4.21, Android platform 37 revision 2 and build tools 37.0.0. Set JAVA_HOME, ANDROID_HOME and KOTLIN_HOME. Install git, a C/C++ toolchain, pkg-config, Perl, patch, curl, jq, OpenSSL, zip and unzip. The initial Rust build needs access to pinned dependencies. For tests use Node with Playwright, Chromium and local sockets.

The verified FE17 APK supplies all native binaries including xnuhost, iKernel, the GPU host, Reims, the on-device oneios-tool, guest plugins, setup files, licenses and the FE7 rollback overlay. This matches the earlier [FE packaging method](BUILD.md). No Apple system image or device access is needed. The published APK reuses the FE14–16 test signing key and package, separate from FE17. Rebuilds below generate a fresh private key and cannot update an installed copy signed with another key. Keep your key private. Toolchain paths, archive metadata and signatures can change the APK hash. The commands below assume an unmodified source tree. Record your own revision and use the dirty flag if modifying it.

```bash
set -euo pipefail
export NDK=$ANDROID_HOME/ndk/28.2.13676358
export PATH="$JAVA_HOME/bin:$ANDROID_HOME/build-tools/37.0.0:$KOTLIN_HOME/bin:$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export SOURCE_DATE_EPOCH=1798754213
rustup target add aarch64-linux-android aarch64-unknown-none
if test -f FE18-REVISION; then rev=$(cat FE18-REVISION); else rev=$(git rev-parse HEAD); fi
B=$(mktemp -d)
A=$B/apk
R=$A/assets/fe/runtime
T=$PWD/tools/oneios-tool/target/debug/oneios-tool
J=$ANDROID_HOME/platforms/android-37/android.jar
prior=$B/OneMacOS-FE-17-Test.apk
out=$B/OneMacOS-FE-18-Test.apk
mkdir -p "$A"/{classes,dex} "$B"/{model,sign}
curl -fL https://raw.githubusercontent.com/Floppa-is-cool/oneMacOS-FE/bca665aff0644c0999222ccbd4a53b5a5e59ba9b/OneMacOS-FE-17-Test.apk -o "$prior"
echo "0459c4b030b8d6c212d47b6c08c521d11c56cd7db3b561696e076bb488d0a7e1  $prior" | sha256sum -c -
apksigner verify "$prior"
unzip -q "$prior" 'assets/fe*' 'assets/licenses/*' -d "$A"
(cd "$A/assets/fe"; sha256sum -c setup.sha256; cd runtime; sha256sum -c ../runtime.sha256)
sed 's/^panel-rotate=auto$/panel-rotate=90/' "$R/lib/x520.conf" | cmp fe/xnuhost.conf -
cp fe/xnuhost.conf "$R/lib/x520.conf"
for f in oneios_switch.sh oneios_return.sh; do cmp runtime/scripts/"$f" "$R/scripts/$f"; done

cargo build --manifest-path tools/oneios-tool/Cargo.toml --locked -p oneios-tool
sed -i '1s/fe17/fe18/' "$R/NOTICE"
head -c "$(wc -c < fe/NOTICE)" "$R/NOTICE" | cmp fe/NOTICE -
sh runtime/package/elf-check.sh --api 33 "$R"
"$T" package check "$R"
"$T" package manifest "$R" 0.1.125-fe18 "$rev" 0 0.4.74 0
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
  keytool -genkeypair -alias fe18 -keystore "$B/sign/test.p12" -storepass:file "$B/sign/pass" \
    -keyalg RSA -keysize 3072 -dname 'CN=OneMacOS FE 18 Local Test' -validity 3650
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
  zipalign -f -P 16 4 unaligned.apk aligned.apk
  apksigner sign --ks "$B/sign/test.p12" --ks-pass file:"$B/sign/pass" --v4-signing-enabled false --out "$out" aligned.apk
)
apksigner verify --verbose --print-certs "$out"
aapt2 dump badging "$out" | sed -n '1,5p'
zipalign -c -P 16 4 "$out"
unzip -tq "$out"
sh fe/tests/upgrade.sh "$prior" "$out" "$A/Pins.java"
sha256sum "$out"
```

## Host regressions

The [tablet checklist](FE18.md) covers the physical test. For the other installer fixtures, repeat `sh fe/tests/upgrade.sh` with the published FE13 or FE16 APK as the first argument.

```bash
sh fe/test.sh
sh runtime/scripts/test-cpu-cap.sh
sh runtime/scripts/test-return-failsafes.sh
CHROMIUM=/usr/bin/chromium node fe/test-launcher.cjs
node fe/test-relay.mjs "$T"
cargo test --locked --manifest-path runtime/Cargo.toml -p xnuhost --lib -- ikernel_host::touch ikernel_host::pen_link ikernel_host::scanout_link ikernel_host::options ikernel_host::bridge ikernel_host::run::tests::guest_display_plan pen::tests x520 pitch --test-threads=1
```
