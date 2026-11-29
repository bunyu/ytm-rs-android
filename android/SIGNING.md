# APK signing and updates

This fork's **Android APK** workflow signs builds with one permanent private key,
restored from repository Actions secrets:

- `ANDROID_KEYSTORE_BASE64`: base64-encoded PKCS12 keystore.
- `ANDROID_KEYSTORE_PASSWORD`: the store/key password (ASCII alphanumeric).
- Key alias: `ytm-rs`.

The private key and password must never be committed, printed in logs or uploaded
as build artifacts. The workflow deletes its temporary signing files when it ends.
The public certificate fingerprint is committed in `signing-certificate.sha256`;
CI verifies the APK signature and refuses an unexpected certificate. Without the
secrets, CI fails rather than silently producing a disposable debug-signed APK.

Each new workflow run sets `versionCode` to `100000 + GITHUB_RUN_NUMBER` and adds
`+build.<run number>` to the base version in `version.properties`. A higher version
code, the same app ID and the same signing certificate allow Android to update the
app in place while preserving its private data. Rerunning a particular run keeps
that run's version code. Do not reset the version counter or replace the key.

## One-time migration from the first test APK

The first cloud test APK was signed with a temporary debug key that was not retained.
It cannot be upgraded in place with the permanent key. Uninstall that first APK and
install the new permanently signed build once. **Uninstalling deletes its downloads,
saved sign-in and settings.** Subsequent signed builds from this repository can be
installed as normal updates; do not uninstall between those updates.

Local builds without `keystore.properties` still use a debug key for development;
they are not update-compatible with the permanently signed app.

## Backup

A private local backup was created outside the repository at
`~/.local/share/ytm-rs-signing/` (`release-keystore.p12`, `password.txt`,
`certificate.der`). Keep an encrypted backup of this directory in a safe location.
GitHub repository secrets cannot be downloaded later. Losing every copy of the
private key prevents signing compatible future updates.

Another fork's Actions run numbers are independent; its builds should not be
treated as updates to this fork without a deliberate version/signing plan.
