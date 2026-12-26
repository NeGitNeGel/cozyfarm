# Android test package

`tools/android/build.sh` builds an APK without Gradle: the game as a library (arm64 phones, x86_64 emulator), miniquad's
own Java activity from the exact version we build with, `aapt2`, `d8`, `zipalign -P 16` and a throwaway debug key.
`tools/android/try.sh` runs it on an emulator or a phone: start, tap, home and back, turn, look for crashes.
Both run in the "Android test package" workflow; the package and the screenshots are its artifacts.
There is no store account, no release key and nothing is published.
