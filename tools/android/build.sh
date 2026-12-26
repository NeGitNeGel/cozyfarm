#!/usr/bin/env bash
# Builds a debug-signed test package (APK) without Gradle: the game as a library for each CPU, miniquad's own Java
# activity, target API 36, everything lined up for 16 KB memory pages. Needs ANDROID_HOME with
# platforms;android-36, build-tools;36.0.0 and an NDK in ANDROID_NDK_HOME (r28 or later).
# Usage: tools/android/build.sh [out.apk]
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
out=$(realpath -m "${1:-$here/../../target/android/cozyfarm-test.apk}")
work=$(dirname "$out")/work
bt=$ANDROID_HOME/build-tools/36.0.0
jar=$ANDROID_HOME/platforms/android-36/android.jar
llvm=$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/linux-x86_64/bin
rm -rf "$work"
mkdir -p "$work/java/quad_native" "$work/classes" "$work/pkg"

# the same versions of everything as the desktop and web builds
cp "$here/../../Cargo.lock" "$here/Cargo.lock"
export CARGO_TARGET_DIR=$here/../../target/android/cargo
for pair in aarch64-linux-android:arm64-v8a x86_64-linux-android:x86_64; do
  triple=${pair%%:*} abi=${pair##*:}
  var=CARGO_TARGET_$(echo "$triple" | tr 'a-z-' 'A-Z_')
  export "${var}_LINKER=$llvm/${triple}24-clang" "${var}_RUSTFLAGS=-Clink-arg=-Wl,-z,max-page-size=16384"
  cargo build --release --manifest-path "$here/Cargo.toml" --target "$triple"
  mkdir -p "$work/pkg/lib/$abi"
  cp "$CARGO_TARGET_DIR/$triple/release/libcozyfarm.so" "$work/pkg/lib/$abi/"
done

# miniquad's Java side, from the exact version the game is built with
mq=$(cargo metadata --format-version 1 --manifest-path "$here/Cargo.toml" | python3 -c '
import json, sys, os
print(next(os.path.dirname(p["manifest_path"]) for p in json.load(sys.stdin)["packages"] if p["name"] == "miniquad"))')
# (Android may close the activity and make a new one in the same process; miniquad would then start a second game thread
# beside the first and stop with "THREAD_ID": so the process ends with its activity, and the next one starts clean)
sed -e 's/TARGET_PACKAGE_NAME/com.cozyfarm.test/' -e 's/LIBRARY_NAME/cozyfarm/' \
  -e 's/QuadNative.activityOnDestroy();/& android.os.Process.killProcess(android.os.Process.myPid());/' "$mq/java/MainActivity.java" > "$work/java/MainActivity.java"
grep -q killProcess "$work/java/MainActivity.java"
cp "$mq/java/QuadNative.java" "$work/java/quad_native/"
javac -nowarn --release 11 -cp "$jar" -d "$work/classes" "$work/java/MainActivity.java" "$work/java/quad_native/QuadNative.java"
"$bt/d8" --release --min-api 24 --lib "$jar" --output "$work/pkg" $(find "$work/classes" -name '*.class')

"$bt/aapt2" link -I "$jar" --manifest "$here/AndroidManifest.xml" -o "$work/base.apk"
(cd "$work/pkg" && zip -q -0 -r "$work/base.apk" classes.dex lib)
"$bt/zipalign" -f -P 16 4 "$work/base.apk" "$out"
[ -f "$work/../debug.keystore" ] || keytool -genkeypair -keystore "$work/../debug.keystore" -storepass android -keypass android \
  -alias debug -keyalg RSA -validity 10000 -dname "CN=Cozy Farm test" 2>/dev/null
"$bt/apksigner" sign --ks "$work/../debug.keystore" --ks-pass pass:android "$out"

echo "--- checks"
"$bt/apksigner" verify "$out" && echo "signature ok (debug key)"
"$bt/aapt2" dump badging "$out" | grep -E "^package|targetSdk|native-code"
"$bt/zipalign" -c -P 16 4 "$out" && echo "zip lined up for 16 KB pages"
for so in "$work"/pkg/lib/*/*.so; do
  "$llvm/llvm-readelf" -lW "$so" | awk -v f="${so#"$work"/pkg/}" '$1 == "LOAD" { n++; if ($NF != "0x4000") bad = 1 } END { print f ": " n " segments, " (bad || !n ? "NOT 16 KB aligned" : "all 16 KB aligned"); exit bad || !n }'
done
ls -l "$out"
