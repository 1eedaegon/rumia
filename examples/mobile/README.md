# Delivery in Dioxus

On iPhone the example opens with a styled courier Lock Screen card. Android starts with the progress template and offers **Use custom layout**. Select **Use progress template** before starting to try the basic activity instead. Start the parcel, mark it delivered, then end the activity. The engine keeps the activity key and revisions consistent with the [Tauri example](../tauri/delivery.js).

Use Dioxus CLI 0.7.10 and Rust 1.96. Run platform build commands in this directory. Rumia's provider also accepts a builder with an event sink for custom layouts. Android actions stored while the app is away must be drained with `live.sync_events().await` on return. To support iOS button intents in a shipping app, link ActivityKitIntent and its metadata into the app target. Both modes use the same app root provider.

## iPhone simulator

Install Xcode, XcodeGen, jq and the Rust target for your Mac. Use `aarch64-apple-ios-sim` on Apple Silicon and `x86_64-apple-ios` on Intel. Boot an iPhone simulator in Xcode, then run from the repository root:

```sh
xcrun simctl list devices booted
tests/ios/run.sh <simulator-udid>
```

The script builds the Dioxus app, compiles the WidgetKit extension from the exact activitykit Swift package resolved by Cargo, embeds it, and runs the delivery UI test. The bundle includes the integer `ActivityKitLayout = 2` in the extension and `NSSupportsLiveActivities = true` in the app. Inspect the Lock Screen after starting a delivery manually.

The embed script signs for the simulator. A device build also requires a development team, an app identifier and provisioning for both the host and extension. [Upstream iOS guide](https://github.com/1eedaegon/liveactivity-rs/blob/v0.16.3/docs/ios-setup.md)

## Android emulator

Install the Android SDK with API 36 and NDK tooling, a current JDK, and the Rust target matching the device. The example below uses an x86_64 emulator. For a physical arm64 device, use `aarch64-linux-android`.

```sh
rustup target add x86_64-linux-android
./android/build.sh x86_64-linux-android
adb -s emulator-5554 install -r target/dx/x86_64-linux-android/debug/android/app/app/build/outputs/apk/debug/app-debug.apk
```

The build helper configures Kotlin 2.2.10 inside a project-local Gradle home. Dioxus CLI 0.7.10 generates Kotlin 2.0.20, which cannot read the AAR’s Kotlin metadata. Install the generated debug APK on the emulator. Open the app and allow notifications when prompted. Rumia’s provider uses the host Activity’s private files directory and the released liveupdate 0.12.2 AAR. The fetch script verifies its SHA-256 digest. If you change the engine version, check the compatible AAR and digest together.

To repeat the device test, use an English-language emulator and run from the repository root after installation:

```sh
ANDROID_SERIAL=emulator-5554 cargo run --locked --manifest-path tests/checks/Cargo.toml --bin android-delivery
```

The test operates the delivery buttons, checks Android's posted notifications and verifies dismissal. Device settings determine whether Android promotes an ongoing notification to a Live Update. [Upstream Android guide](https://github.com/1eedaegon/liveactivity-rs/blob/v0.16.3/docs/android-setup.md)
