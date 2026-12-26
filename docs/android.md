# Android test package

`tools/android/build.sh` builds an APK without Gradle: the game as a library (arm64 phones, x86_64 emulator), miniquad's
own Java activity from the exact version we build with, `aapt2`, `d8`, `zipalign -P 16` and a throwaway debug key.
`tools/android/try.sh` runs it on an emulator or a phone: start, tap, home and back, turn, look for crashes.
Both run in the "Android test package" workflow; the package and the screenshots are its artifacts.
There is no store account, no release key and nothing is published.

## Result (2026-12-26)

**It works on the emulator. It has not been tried on a real phone.**
- The test package builds in CI: target API 36, 16 KB memory pages, about 2.8 MB, arm64 and x86_64, engine unchanged.
- On an Android 16 emulator with 16 KB pages it starts, draws, takes a tap, comes back from the background and survives turning the phone. 12 of 12 cold starts stayed up, in each of the last two runs.
- Two earlier runs failed: the game was gone. In one the log shows the emulator ran out of memory and Android closed it; the other left no cause in the log.
- The game did use too much memory: 640 MB after turning the phone. Smaller draw batches bring that to 244 MB, with the same picture and speed. The emulator now also has 4 GB instead of its default.
- Not checked: speed, touch feel and battery on a real phone, and that a save survives a restart there.
- A store release would still need a release key and Google's bundle format. Neither is part of this PR.
