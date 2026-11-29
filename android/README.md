# The Android project

The same egui app, built as `libytm_rs.so` and run by a `NativeActivity`. The Java side
(`app/src/main/java/...`) is small and uses platform APIs only (minSdk 33, no AndroidX):

| Class | Does |
|---|---|
| `MainActivity` | Runs the Rust app; Back sends it to the background (the player keeps going) |
| `Bridge` | JNI calls both ways (Rust side: `src/android/`) |
| `LoginActivity` | Google sign-in in a WebView; hands the youtube.com cookies to Rust |
| `Turnstile` | The lyrics API's Cloudflare check, in a hidden WebView (shown only if it asks for a tap) |
| `TextInput` | The on-screen keyboard for egui's text fields |
| `Player` | MediaSession (lock screen, headset), audio focus, unplugged headphones, wake/Wi-Fi locks |
| `PlaybackService` | Foreground service while music plays, and the media notification |
| `DownloadService` | Separate data-sync foreground service and progress notification for downloads |

On the Rust side `src/lib.rs` (Android only; empty on desktop) declares the same modules
as `main.rs`, with Android versions of the desktop-only ones in `src/android/`. The phone
layout is `src/ui/mobile.rs`. While the app has no window (screen off), a thread runs
`App::tick` so the queue keeps moving.

## Build

Needs the NDK, `cargo-ndk`, JDK 17 and `LIBCLANG_PATH` pointing at the NDK's
`toolchains/llvm/prebuilt/linux-x86_64/lib` (rquickjs generates its bindings for Android).

```sh
android/build.sh                   # debug APK (arm64 phone + x86_64 emulator)
android/build.sh release           # optimized; slow to build (fat LTO)
android/build.sh debug --install   # and adb install it
```

The APK lands in `android/app/build/outputs/apk/<profile>/`. With more than one device
connected, set `ANDROID_SERIAL` for `--install`.

## Releases

The app's version is `version.properties`; releases are tagged `android-v<versionName>`.
Local release builds use the key `keystore.properties` names (`storeFile`,
`storePassword`, `keyAlias`, `keyPassword`, optional `storeType`; not in git), or the
debug key without it. CI requires the permanent key, verifies its public certificate
and automatically increases the update version. See [SIGNING.md](SIGNING.md).

## Limits

- Swiping the app away from Recents ends it, music included: winit can make only one
  event loop per process, so the Rust side can't start over without a new process.
- No Spotify/jam/Last.fm/Discord/translation/SponsorBlock, video or uploads.
- Downloads use private storage, not the public Music folder; uninstalling removes
  them. Run an interrupted batch again to skip finished songs. There is no durable
  queue or automatic process-death recovery.
- Full desktop visual effects need real-device performance testing. Reduce lyric
  effects and disable background animation/pulse if needed.
