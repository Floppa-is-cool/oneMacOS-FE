# Building the FE 7 app with the paired 0.1.125-fe7 runtime
> For FE18 use the [FE18 build guide](FE18-build.md) with its pinned FE17 runtime.
>
> For FE16 use the [FE16 build guide](FE16-build.md) with its pinned FE15 assets.
>
> For FE15 use the [FE15 build guide](FE15-build.md) with its pinned FE14 assets.
>
> For FE14 use the [FE14 build guide](FE14-build.md) with its pinned FE13 assets.
>
> For FE 12 use [the build and rollback instructions](FE12.md#build).
>
> For FE 11 follow [the trial instructions](FE11.md#building-a-matched-trial). Include `-A fe/android/assets` on the controller's `aapt2 link` command to package the offline launcher.
>
> For FE 10 use [the trial build instructions](FE10.md#build-and-verification). The FE 7 commands below describe the tagged FE 7 sources.

Use the full OneMacOS-FE-source.tar.zst release asset, or clone the tagged repository and run `git submodule update --init app external/ikernel-oneios`. GitHub's automatic archives omit submodules. It contains the OneiOS tree, the pinned OneOS app and iDroid trees and both FE patches. Optional iOS authentication and installer submodules are unused. The runtime manifest records the FE code commit e7d03910feac76d5f637328092f59e9301a59316. FE 7 rebuilds iKernel and the Android preparation tool, retaining the 60 GB minimum and pinned guest payload. See REPORT.md for provenance. For a changed tree, record your own commit and dirty status when generating the manifest.

Run the Bash blocks in one non-root Linux x86-64 shell, starting in the extracted OneMacOS-FE directory. Use a new build directory outside the sources. The build reuses the official pinned prebuilt guest and GPU libraries. Rebuilding those components from scratch is a separate upstream workflow in docs/building.md and docs/port-handoff/gpu-patches.md. No Apple restore image is used to compile these artifacts.

## Toolchain and inputs

Use Rust 1.98.0 with rustfmt and the Android and bare-metal ARM64 targets, a C/C++ toolchain, pkg-config, Perl, git, patch, curl, GNU tar, coreutils, zip, unzip, zstd, jq, JDK 21 (tested with Temurin 21.0.13.1), Kotlin compiler 2.4.21, Android platform 37 revision 2, build tools 37.0.0, NDK 28.2.13676358 and platform-tools 37.0.4. Set ANDROID_HOME and KOTLIN_HOME to the SDK and extracted kotlinc directory respectively. Use the checked-in Cargo.lock files. The first Cargo build needs registry and Git access.

```bash
set -euo pipefail
export LC_ALL=C
B=$(mktemp -d)
R=$B/runtime K=$B/kit A=$B/apk O=$B/out
T=$K/oneios-tool J=$ANDROID_HOME/platforms/android-37/android.jar
export NDK=$ANDROID_HOME/ndk/28.2.13676358
export PATH="$KOTLIN_HOME/bin:$ANDROID_HOME/build-tools/37.0.0:$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin:$PATH"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$K" "$O" "$B/base" "$R"/{bin,lib,scripts} "$A"/{classes,dex,assets/licenses}
echo "$B"
rustup target add aarch64-linux-android aarch64-unknown-none
(cd app && patch -p1 < ../fe/0001-sm-x520-preflight.patch)
base=oneios-runtime-0.1.125-arm64.tar.zst
curl -fL "https://github.com/akshaynexus/OneiOS/releases/download/v0.1.125/$base" -o "$B/$base"
echo "757c5f31f5c23507660f3c8002c728942b7efe6d0d7ca2d7ca5c6381c68bbc1f  $B/$base" | sha256sum -c -
tar xf "$B/$base" -C "$B/base"
(cd "$B/base" && jq -r '.files[]|"\(.sha256)  \(.path)"' runtime.json | sha256sum -c -)
```

## Native executables and macOS guest subset

```bash
cargo build --manifest-path tools/oneios-tool/Cargo.toml --locked -p oneios-tool -j3
cp tools/oneios-tool/target/debug/oneios-tool "$T"
strip "$T"
(
  cd runtime
  export CC_aarch64_linux_android=$PWD/ndk-cc
  export AR_aarch64_linux_android=$(./ndk-cc --oneios-print-ar)
  export RUSTFLAGS='-C target-feature=+crt-static'
  cargo build --locked --release --target aarch64-linux-android -p xnuhost --bin xnuhost
)
for n in ikernel ikernel-gpuhost; do
  (cd "runtime/$n" && cargo build --locked --release --target aarch64-linux-android --bin "$n")
  cp "runtime/$n/target/aarch64-linux-android/release/$n" "$R/bin/"
done
llvm-strip -o "$R/bin/xnuhost" runtime/target/aarch64-linux-android/release/xnuhost
aarch64-linux-android33-clang -std=c17 -O2 -Wall -Wextra -Werror fe/x520.c -o "$R/bin/x520" -landroid -lvulkan -ldl
cp -a "$B/base/"{LICENSE,LICENSE.ikernel} "$R/"
{ cat fe/NOTICE; echo; cat "$B/base/NOTICE"; } >"$R/NOTICE"
cp -a "$B/base/lib/"{guest-mac,libreims_vgpu.so,LICENSES.ikernel-gpu.txt,oneios-display.dex,devices.json,checks.json,switches.json} "$R/lib/"
cp -a "$B/base/bin/"{*ctl,lib*.so,oneios-audio,oneios-net.sh,oneios-display,oneios-drm-blit,oneios-encoder,reims-vgpu-compile} "$R/bin/"
CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_PROFILE_RELEASE_OPT_LEVEL=1 "$T" build package phone-tool 0.1.125-fe7 "$R"
cp CREDITS.md "$R/"
cp fe/xnuhost.conf "$R/lib/x520.conf"
cp runtime/scripts/oneios_{switch,return}.sh "$R/scripts/"
chmod 755 "$R"/scripts/*.sh
sh runtime/package/elf-check.sh --api 33 "$R"
"$T" package check "$R"
"$T" package manifest "$R" 0.1.125-fe7 e7d03910feac76d5f637328092f59e9301a59316 0 0.4.74 0
```

A warning about the missing virglrenderer/drm2kgsl hosted XNU renderer is expected with this source subset. The native iKernel path uses the separate ikernel-gpuhost and libreims_vgpu.so. Keep the two Rust subprojects' own linker settings.

## Embedded runtime, root helper and APK pairing

The APK embeds the SHA-256 of the precise ordered stage list and switch. Rebuild both pins after any runtime change. The workstation kit is optional developer tooling. Skip staging over ADB when using the app. Its separate stage lacks the app's ownership marker. Use a fresh signing key for private testing and keep it outside the output. The example uses interactive password prompts.

```bash
cp fe/stage.sh app/app-android/app/src/full/assets/root/oneios_root.sh app/switcher/assets/{boot_status.sh,OneOSBootStatus.dex,oneos_boot_icon.png} app/{CREDITS.md,LICENSE,NOTICE} "$K/"
cp LICENSE "$K/LICENSE.OneiOS"
cp CREDITS.md "$K/CREDITS.OneiOS.md"
(cd "$R"; sha256sum runtime.json; jq -r '.files[]|"\(.sha256)  \(.path)"' runtime.json) >"$K/runtime.sha256"
cut -c67- "$K/runtime.sha256" >"$B/members"
(cd "$K"; sha256sum * >"$B/kit.sha256"; cp "$B/kit.sha256" .)
printf 'package dev.onemacos.fe; final class Pins { static final String SWITCH="%s", LIST="%s"; }\n' \
  "$(sha256sum "$R/scripts/oneios_switch.sh" | cut -d' ' -f1)" \
  "$(sha256sum "$K/runtime.sha256" | cut -d' ' -f1)" >"$A/Pins.java"
"$T" package archive "$R" "$B/members" 1798558705 "$B/runtime.tar"
zstd -T2 -6 "$B/runtime.tar" -o "$O/OneMacOS-FE-runtime-arm64.tar.zst"
tar -C "$B" -cf - kit | zstd -T2 -6 -o "$O/OneMacOS-FE-tools-linux-x86_64.tar.zst"

kotlinc -J-Xmx2g app/app-android/core/model/src/main/kotlin -d "$B/model.jar"
stdlib=$KOTLIN_HOME/lib/kotlin-stdlib.jar
d8 --min-api 33 --lib "$J" --output "$A/model.zip" "$B/model.jar" "$stdlib"
cp app/{NOTICE,CREDITS.md,LICENSE} "$A/assets/licenses/"
cp "$KOTLIN_HOME/license/NOTICE.txt" "$A/assets/licenses/kotlin-NOTICE.txt"
cp LICENSE "$A/assets/licenses/FE-LICENSE"
(cd app && patch -p1 < ../fe/0002-fe-manual-switch.patch)
mkdir -p "$A/assets/fe"
cp -a "$R" "$A/assets/fe/runtime"
cp "$K"/{runtime.sha256,boot_status.sh,OneOSBootStatus.dex,oneos_boot_icon.png} "$A/assets/fe/"
cp app/app-android/app/src/full/assets/root/oneios_root.sh "$A/assets/fe/"
(
  cd "$A/assets/fe"
  sha256sum oneios_root.sh boot_status.sh OneOSBootStatus.dex oneos_boot_icon.png > setup.sha256
  jq -r '.files[] | select(.mode=="0755") | .path' runtime/runtime.json > executable
)
aapt2 compile --dir fe/android/res -o "$A/res.zip"
aapt2 link -I "$J" --manifest fe/android/AndroidManifest.xml -o "$A/base.apk" "$A/res.zip"
javac -proc:none --release 17 -cp "$J:$B/model.jar:$stdlib" -d "$A/classes" fe/android/*.java "$A/Pins.java"
keytool -genkeypair -alias androiddebugkey -keystore "$B/fe.keystore" -keyalg RSA -keysize 3072 -dname 'CN=OneMacOS-FE Local Test' -validity 3650
out=$O/OneMacOS-FE-7.apk
(
  cd "$A"
  jar cf ui.jar -C classes .
  d8 --min-api 33 --lib "$J" --output dex ui.jar model.zip
  cp base.apk unaligned.apk
  zip -qj unaligned.apk dex/*.dex
  zip -q -0 -r unaligned.apk assets/licenses
  zip -q -6 -r unaligned.apk assets/fe
  zipalign -f -p 4 unaligned.apk aligned.apk
  apksigner sign --ks "$B/fe.keystore" --v4-signing-enabled false --out "$out" aligned.apk
)
apksigner verify --verbose --print-certs "$out"
zipalign -c 4 "$out"
unzip -tq "$out"
(cd "$O"; zstd -t *.zst; sha256sum *.apk *.zst > SHA256SUMS; sha256sum -c SHA256SUMS)
```

Rebuild hashes can differ with signing keys, paths, compiler versions and archive metadata. The delivered key is a local test identity. Its private key is excluded. A new signing identity requires uninstalling the old controller first.

## Host regression checks

For the disk discovery regressions and host memory-copy limitations, see [DISK-DISCOVERY.md](DISK-DISCOVERY.md).

Run as a regular user with local sockets enabled. Run the longer audio and camera tests without competing builds. The Kotlin test requires JUnit 4.13.2 and Hamcrest Core 1.3 at the indicated paths.

```bash
sh fe/test.sh
(cd runtime && cargo test --locked -p xnuhost --lib -- ikernel_host::options ikernel_host::scanout_link ikernel_host::touch ikernel_host::pen_link ikernel_host::hid pen::tests x520 pitch --test-threads=1)
(cd runtime/ikernel && cargo test --locked -- macos_disk macos_session_daemons protected_and_meminfo pressure_tier log_categories_enable)
(cd tools/oneios-tool && cargo test --locked -p oneios-sym)
sh runtime/scripts/test-cpu-cap.sh
sh runtime/scripts/test-return-failsafes.sh
(cd runtime && cargo fmt --all --check && cargo test --locked -p onebridges -p xnuhost --lib -- --test-threads=1)
(cd runtime/ikernel-gpuhost && cargo test --locked)
(cd tools/oneios-tool && cargo test --locked -p oneios-package && cargo test --locked -p oneios-phone --lib prepare_macos)
tests=app/app-android/core/model/src/test/kotlin/com/fahadali/oneos/core/model
cp_test="$B/model.jar:$B/junit.jar:$B/hamcrest.jar"
kotlinc -cp "$cp_test" -Xfriend-paths="$B/model.jar" "$tests"/{Fixtures,OneiosGpuSupportTest}.kt -d "$B/tests.jar"
java -cp "$cp_test:$stdlib:$B/tests.jar" org.junit.runner.JUnitCore com.fahadali.oneos.core.model.OneiosGpuSupportTest
```

For the independent wire check, prepare a clean checkout of steelbrain/reims-vgpu at 3b899cbdf39314775630789ea9969b660c89e82a using the pinned iDroid Android preparation step, then apply the 55 series entries, 28 runtime patches and 3 userland patches in that order. Check the indexed tree against REPORT.md. Run `REIMS_VGPU_SRC=/absolute/path/to/reims-vgpu cargo test --locked --test wire -- --ignored` from runtime/ikernel-gpuhost. Never apply the cache patch again.

See HARDWARE.md for the separate Apple preparation and manual device tests. Do not package the Apple inputs or the prepared macOS root.
