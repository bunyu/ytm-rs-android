# Downloads and desktop effects: device acceptance checks

The shared Rust code can be checked on Linux:

```sh
cargo check --locked --bin ytm-rs
cargo test --locked --bin ytm-rs downloads::tests
```

The download tests use fixture bytes, not playable audio: they check file/index
persistence, saved word timing and artwork, playlist deduplication and job state.
They do not validate YouTube streaming, Android services or rendering.

## Build and install

Use JDK 17, SDK platform 36, NDK `29.0.14206865`, Rust's
`aarch64-linux-android` target and `cargo-ndk`. Set `ANDROID_HOME` and
`LIBCLANG_PATH` (the NDK's `toolchains/llvm/prebuilt/linux-x86_64/lib`).

```sh
ABIS=arm64-v8a android/build.sh release
adb install -r android/app/build/outputs/apk/release/app-release.apk
```

Alternatively, push this branch to your own fork and manually run the **Android APK**
GitHub Actions workflow. It uploads the APK as an artifact; it does not publish a release.
The workflow requires the permanent signing secrets documented in [SIGNING.md](SIGNING.md).
Local builds without a configured keystore use a debug key instead. Do not uninstall
an existing app without first accounting for data loss.

## On an Android 13+ ARM64 phone

- Allow notifications. Download one song with playback paused. Confirm the separate
  download notification appears, finishes and goes away.
- Download a playlist with more than 100 songs. Check the complete playlist is handled,
  duplicate IDs are downloaded once and completed songs are skipped on a second run.
  Saved tracks currently appear in the shared Downloads list, not a separate offline
  playlist with its own order. Automatic playlist syncing is not implemented.
- Watch Library → Downloads for current title, completed count and failures. Stop
  after the current song, then restart the batch.
- Turn the screen off during downloading without playing music. Check that it continues
  and that the download service/wake lock stops on completion or failure.
- Disconnect the network mid-batch: check failures are reported, not silently marked
  saved. Reconnect and rerun to retry missing songs.
- Download a song with word-timed lyrics. Enable airplane mode, force-stop, reopen,
  and play it from Downloads. Check audio, word timing, blur/glow and backdrop work.
  Empty lyrics are expected when no provider has that song.
- Try several themes in portrait and landscape. Check lyric scrolling, active-word
  highlighting, animated backdrop and audio-reactive pulse. Check paused playback and
  screen-off states do not continuously render.
- Toggle Reduce lyric effects and the two background switches; restart and verify the
  preferences persist. Compare heat, frame pacing and battery consumption.
- Swipe out of Recents during a batch. Reopen and rerun: completed songs must remain,
  but automatic recovery of pending songs is not implemented.

Android 15+ limits background `dataSync` services to six hours. The timeout handler
stops the service and asks the batch to stop after the current song. This is not
durable scheduling; a later WorkManager/job-queue implementation is needed for
automatic recovery from process death or OS time limits.

## Follow-up UI and update checks

- A playlist page has a visible **Download playlist** button; a playlist card's ⋯
  menu also offers it. Confirm both fetch every page, not just the visible tracks.
- In airplane mode, cold-launch the app. Expect an Offline banner and an Open
  Downloads action instead of remote-page skeletons or network error toasts.
  Saved lyrics/artwork/audio should still work. Missing saved songs get a short,
  useful explanation without skipping through the whole queue.
- Reconnect without restarting: confirm the current page refreshes and the banner
  disappears. Real disk/authentication errors should not be hidden as offline errors.
- On Android 13 and 15+, test pages and Now playing in portrait and landscape.
  The original reserved status/navigation bar margins are restored: the app must
  not paint behind system bars or place controls beneath them. Black bars are intentional.
- Trigger a failed page load while Android still thinks it is connected (e.g. an
  unavailable DNS/VPN endpoint). Expect an inline connection panel, not a technical
  error toast. Repeat for audio interruption and missing offline songs, including
  while Now playing is open. Check Downloads, Try again and Dismiss actions.
- Confirm real storage and account failures have their own helpful panels and are
  not disguised as connectivity problems. Check the log retains technical details.
- After migrating once from the temporary-key APK, install a later permanently
  signed workflow build over this one. Confirm it offers Update and keeps downloads,
  settings and sign-in. Never uninstall as part of this update test.
