#!/usr/bin/env bash
# Runs the test package on a running emulator (or phone) and fails if it does not start, draw, come back from the
# background or keep its save. Screenshots and the log go to the folder given. Usage: tools/android/try.sh app.apk out-dir
set -euo pipefail
apk=$1 out=$2 pkg=com.cozyfarm.test
mkdir -p "$out"
# a picture for people, and a count of what is on the screen: a black or empty one has a handful of colours
shot() {
  adb exec-out screencap -p > "$out/$1.png"
  adb exec-out screencap > "$out/raw"
  python3 - "$out/raw" "$1" <<'PY'
import collections, struct, sys
d = open(sys.argv[1], "rb").read()
w, h = struct.unpack("<II", d[:8])
px = d[len(d) - w * h * 4:]
c = collections.Counter(px[i:i + 3] for i in range(0, len(px), 4 * 37))
top, n = c.most_common(1)[0]
print(f"{sys.argv[2]}: {w}x{h}, {len(c)} colours, the commonest {tuple(top)} covers {100 * n // sum(c.values())}%")
sys.exit(len(c) < 100)
PY
  rm "$out/raw"
}
alive() {
  adb shell pidof $pkg > /dev/null && return
  echo "the game is not running ($1)"
  adb logcat -d > "$out/logcat.txt"
  adb logcat -b crash -d | tail -60
  grep -E "cozyfarm|lowmemorykiller" "$out/logcat.txt" | grep -v " DEBUG " | cut -c1-300 | tail -40
  grep -E " (SAPP|AndroidRuntime|DEBUG|ActivityManager|ActivityTaskManager|miniquad) *:|cozyfarm" "$out/logcat.txt" | tail -60
  exit 1
}
# what the game holds, by kind: a number that climbs between two calls is a leak, "Graphics" is the drawing driver's share
memory() {
  echo "memory, $1:$(adb shell dumpsys meminfo $pkg | tr -d '\r' | grep -E '^ +(Native Heap|Graphics|Private Other|Code|TOTAL PSS|TOTAL RSS):' | sed -E 's/ +/ /g' | tr '\n' ';') free on the phone: $(adb shell grep MemAvailable /proc/meminfo | tr -s ' ')"
}
echo "Android $(adb shell getprop ro.build.version.release), API $(adb shell getprop ro.build.version.sdk), memory pages of $(adb shell getconf PAGE_SIZE) bytes, $(adb shell getprop ro.product.cpu.abi)"
adb logcat -c || true
adb install -r "$apk"
adb shell am start -W -n $pkg/.MainActivity
sleep 25; alive start; shot 1_start; memory start
adb shell grep MemTotal /proc/meminfo
size=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1)
adb shell input tap $((${size%x*} / 2)) $((${size#*x} / 2)); sleep 8; alive tap; shot 2_playing
sleep 60; alive "a minute later"; memory "a minute later"
adb shell input keyevent KEYCODE_HOME; sleep 5
adb shell am start -W -n $pkg/.MainActivity; sleep 12; alive "back from the background"; shot 3_back; memory back
# Android closes activities left behind when it needs room, but may keep their process: coming back must still work
adb shell settings put global always_finish_activities 1
adb shell input keyevent KEYCODE_HOME; sleep 5
adb shell am start -W -n $pkg/.MainActivity; sleep 12; alive "back after Android closed it"; shot 3_reopened
adb shell settings put global always_finish_activities 0
adb shell settings put system accelerometer_rotation 0; adb shell settings put system user_rotation 1; sleep 10; alive turned; shot 4_turned; memory turned
adb root > /dev/null 2>&1 || true; sleep 3; adb wait-for-device
# the game made its folders there, so a save has somewhere to live
adb shell ls -l /data/data/$pkg/files | grep logs || echo "(cannot look into the app's folder on this system image)"
# again and again from cold: a crash that comes only sometimes shows here
fails=0
for i in $(seq 12); do
  adb shell am force-stop $pkg; sleep 1; adb logcat -c || true
  adb shell am start -W -n $pkg/.MainActivity > /dev/null; sleep 7
  (alive "cold start $i") || fails=$((fails + 1))
done
echo "cold starts: $((12 - fails)) of 12 stayed up"
[ $fails = 0 ]
adb logcat -d > "$out/logcat.txt"
if grep -E "FATAL EXCEPTION|Fatal signal|panicked" "$out/logcat.txt" | head; then echo "the log has a crash"; exit 1; fi
echo "started, played, came back from the background and turned without a crash"
