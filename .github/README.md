<div align="center">
  <img src="../assets/icon/icon.png" alt="ytm-rs icon" width="96">
  <h1>ytm-rs for Android</h1>
  <p><strong>An experimental Android port of <a href="https://github.com/grapedjuice/ytm-rs">ytm-rs</a>, the fast native YouTube Music client.</strong></p>
  <p>The same Rust app and egui interface, adapted to a phone held upright.</p>

  <p>
    <a href="https://github.com/gabialonso/ytm-rs-android/releases"><img src="https://img.shields.io/github/v/release/gabialonso/ytm-rs-android?include_prereleases&style=flat-square&color=ff4e45&label=release" alt="Latest release"></a>
    <img src="https://img.shields.io/badge/Android-13%2B%20%C2%B7%20arm64-333?style=flat-square" alt="Android 13+, arm64">
    <a href="../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-333?style=flat-square" alt="License: GPL-3.0"></a>
  </p>
</div>

> [!IMPORTANT]
> This is an unofficial fork, not affiliated with ytm-rs or with Google. It is an
> experimental pilot, written largely with an AI coding assistant, so expect rough
> edges. Please report problems here, not to ytm-rs. For the desktop app (Windows,
> macOS, Linux), go to **[grapedjuice/ytm-rs](https://github.com/grapedjuice/ytm-rs)**.

## Install

Download the `.apk` from the [latest release](https://github.com/gabialonso/ytm-rs-android/releases)
and open it on the phone (allow installing from your browser or file manager when
Android asks). It needs **Android 13 or newer** on a 64-bit ARM phone (arm64-v8a, which
is nearly every phone from the last several years).

Sign in with your Google account from the app; the session stays on the phone, in the
app's private storage.

## What works

- Home, Explore, search, library, playlists, artists and albums.
- Playback, also with the screen off, with controls on the lock screen, in the
  notification and on headphones.
- The queue, Now playing, and synced karaoke lyrics, with the desktop app's font and
  lyrics settings.
- A phone layout: tabs and a mini player at the bottom, Now playing full screen, swipe
  gestures, the system Back button.

### Local extension: downloads and desktop effects

This working branch adds features beyond the published v0.1.0 APK:

- Song menu → **Download**, and album/playlist menu → **Download all**. The full
  playlist is fetched, not just the rows currently visible. Duplicate and already
  downloaded songs are skipped, failed songs get one retry, and other songs continue.
- **Library → Downloads** shows saved songs, batch progress and **Stop after this song**.
  A separate foreground download notification means playback need not be running.
- Audio, metadata and available timed lyrics are kept in the app's private storage.
  Saved songs and lyrics work offline without signing in. Uninstalling deletes them;
  exporting to shared Music storage is not implemented.
- Desktop themes, animated album-art backgrounds, audio-reactive pulse, lyric blur
  and word glow are enabled. Settings → Lyrics → **Reduce lyric effects** disables
  expensive blur/glow on slower phones. Background animation and pulse have their
  own switches under Appearance.

These changes still need an Android build and real-device testing. The published APK
linked above **does not include them**. Use `android/build.sh release` after installing
the build dependencies, or run the **Android APK** workflow in your own GitHub fork
and download its artifact. This fork's workflow now requires its permanent signing
secrets and verifies the signing identity. See [Signing and updates](../android/SIGNING.md).
Migrating from the first temporary-key test APK requires a one-time reinstall, which
deletes local data. Later builds signed with the permanent key update normally.

Downloads are not resumed automatically after process death or swiping the app out of
Recents. Re-running **Download all** skips completed songs. Android 15+ imposes a
six-hour background data-sync limit; when reached, the service stops and the batch is
asked to stop after the current song. Lyrics depend on provider availability, and
desktop effects have not yet been profiled on a phone.

For now, playlist downloads save the tracks into the shared Downloads list. Offline
playlist grouping/order and automatic syncing of newly added playlist songs are not
implemented.

Still omitted: music videos, uploads, Spotify import, Discord, Last.fm, jams,
auto-update (check the releases page) and choosing the output device.

## Versions

The Android app has its own version, `android/version.properties`, released as tags
`android-vX.Y.Z`. Each release names the ytm-rs version it's built on, which is also
shown in Settings › About.

## Building from source

You need Rust with the `aarch64-linux-android` target, [cargo-ndk](https://github.com/bbqsrc/cargo-ndk),
JDK 17 and the Android SDK with NDK 29 (`ANDROID_HOME` set). Then:

```sh
ABIS=arm64-v8a android/build.sh release    # optimized, a few minutes (fat LTO)
adb install -r android/app/build/outputs/apk/release/app-release.apk
```

`android/build.sh debug --install` builds faster and installs on the connected device; it
also builds x86_64, for the emulator. Release builds are signed with the key named in
`android/keystore.properties` if there is one, and with the debug key otherwise.

## How the fork is organized

- `android`: the port, and the default branch. `main` mirrors upstream's `main`, so
  new versions of ytm-rs come in with a merge.
- The Android code is in `src/android/` (JNI, the playback service bridge, the app's
  lifecycle), `src/ui/mobile.rs` (the phone layout) and `android/` (the Gradle project
  and its Java side). Shared files only get small hooks, to keep those merges easy.

## Credits and license

ytm-rs is by [grapedjuice](https://github.com/grapedjuice) and contributors; everything
not Android-specific here is theirs. Like ytm-rs, this fork is under the
[GPL-3.0](../LICENSE).
