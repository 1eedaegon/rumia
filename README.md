# Rumia

Native progress, timers and status updates for Tauri 2 and Dioxus 0.7 apps. Rumia shares the Rust [liveactivity](https://github.com/1eedaegon/liveactivity-rs) engine across the two frameworks. The engine draws iOS Live Activities through ActivityKit and projects Android Live Updates onto ongoing notifications.

[Documentation](https://1eedaegon.github.io/rumia/) · [한국어](README.ko.md) · [Contributing](CONTRIBUTING.md)

## Pick your framework

| Framework | Install | First example |
| --- | --- | --- |
| Tauri 2 | The published Rust and npm packages named `tauri-plugin-live-activity` | [Delivery commands](examples/tauri/delivery.js) and the [full mobile demo](https://github.com/1eedaegon/tauri-plugin-live-activity/tree/v0.16.1/examples/demo) |
| Dioxus 0.7 | `cargo add --git https://github.com/1eedaegon/rumia rumia` | [Mobile delivery app](examples/mobile) |

### Tauri

Run the plugin setup after generating the iOS or Android project. Add `.plugin(tauri_plugin_live_activity::init())` to the Tauri builder. On Android 13+, request notification permission from a user action before starting the activity.

```sh
cargo add tauri-plugin-live-activity@0.16.1 --manifest-path src-tauri/Cargo.toml
npm install tauri-plugin-live-activity@0.16.1
npx tauri-plugin-live-activity setup
```

### Dioxus

The root calls `provide_live_activity(connect)` once per mount. Pass a closure that returns a configured `LiveActivity`. In a child, call `use_live_activity()?` and clone the handle into async UI actions. Initialization failures propagate to children with their original error codes. Rerenders reuse the connection. End activities explicitly so leaving a page does not interrupt delivery tracking.

The provider accepts the engine’s own builder, including custom event sinks and backends. On Android the host must package the matching AAR, supply the app files directory for layouts and request notification permission. On iOS the host must embed a WidgetKit extension containing the engine’s renderer. The example includes platform build instructions. [Dioxus integration](examples/mobile) · [Engine integration guide](https://github.com/1eedaegon/liveactivity-rs/blob/v0.16.3/docs/framework-integration.md)

[Architecture and scope](docs/design.md)

## Verification

| Check | Scope |
| --- | --- |
| Dioxus component tests | Provider reuse on rerender, missing provider, startup errors and a full in-memory start/update/end lifecycle |
| Tauri guest client | Delivery commands against the published npm client and mocked Tauri IPC |
| iPhone simulator | iPhone 16, iOS 18.0, Xcode 26.3. The installed Dioxus app included its WidgetKit extension. XCTest passed start, update and end |
| Android emulator | API 36, x86_64. The Dioxus UI test accepted the notification permission dialog and drove start, update and end. The device test found the posted notification and checked its removal |
| Native examples | See the [mobile build and test instructions](examples/mobile) for the platforms exercised |
| Pages | Local assets, section links and screenshot descriptions. CI deploys after the checks pass on main |

The default engine supports iPhone from iOS 16.1 and Android from API 26. The Dioxus iOS example targets 16.2. Dynamic Island requires compatible hardware. Android promotion requires API 36+, a supporting device and user settings. Desktop applications can query capabilities or use the in-memory backend in tests. See the [engine contract](https://github.com/1eedaegon/liveactivity-rs/blob/v0.16.3/docs/contract.md) for limits and platform-specific behavior.

## License

MIT OR Apache-2.0. The two screenshots on the documentation site come from the [Tauri plugin demo](https://github.com/1eedaegon/tauri-plugin-live-activity/tree/v0.16.1/docs/images).
