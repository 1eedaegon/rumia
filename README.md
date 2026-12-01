# Rumia

Start a Live Activity, update its progress and dismiss it from a Tauri or Dioxus app. Rumia keeps the activity handle and increments the revision for you. Use the progress template or build a native card with bound text and progress values.

[Introduction](https://1eedaegon.github.io/rumia/docs/introduction.html) · [Features &amp; settings](https://1eedaegon.github.io/rumia/docs/features.html) · [Components](https://1eedaegon.github.io/rumia/docs/components/) · [Installation](https://1eedaegon.github.io/rumia/docs/installation.html) · [First activity](https://1eedaegon.github.io/rumia/docs/first-activity.html) · [한국어](README.ko.md)

## Tauri

Install Rumia in your Tauri mobile app and configure the generated native project.

```sh
npm install @1eedaegon/rumia
npx rumia setup
```

Register the host adapter shown by setup. In your frontend, create a handle and start it from a user action.

```js
import { progressActivity } from '@1eedaegon/rumia';

const parcel = progressActivity({ key: 'rumia:parcel', title: 'Parcel' });
export const dispatch = () => parcel.start('On the way', 0.2);
export const deliver = () => parcel.update('Delivered', 1);
export const dismiss = () => parcel.end();
```

[Tauri guide](https://1eedaegon.github.io/rumia/docs/tauri.html) · [Custom layout in TSX](examples/tauri/parcel-card.tsx)

## Dioxus

```sh
cargo add --git https://github.com/1eedaegon/rumia rumia
```

Mount `provide_rumia()` in the app root. In a descendant component, call `use_progress_activity("rumia:parcel", "Parcel")?` and clone the handle into an async RSX event handler. Use `use_layout_activity` for a native card of your own. The mobile example includes the widget extension and Android host configuration.

[Dioxus guide](https://1eedaegon.github.io/rumia/docs/dioxus.html) · [Runnable mobile app](examples/mobile) · [API reference](https://1eedaegon.github.io/rumia/docs/api.html)

## Verification

| Check | Scope |
| --- | --- |
| Dioxus component tests | Provider reuse on rerender, missing provider, startup errors and a full in-memory start/update/end lifecycle |
| Tauri guest client | Rumia progress and TSX sessions, sequencing and permission errors with mocked IPC. Both sessions also exercised in an Android API 36 Tauri webview. |
| iPhone simulator | iPhone 16, iOS 18.0, Xcode 26.3. The installed Dioxus app included its WidgetKit extension. XCTest drove start, update and end for both progress and custom layout handles |
| Android emulator | API 36, x86_64. The Dioxus UI test accepted the notification permission dialog and drove start, update and end. The device test checked posting and dismissal for both the template and the custom card |
| Server side | Dioxus renders components that use the hooks on a server, and Node imports the Tauri module without a webview. The pushes a server sends to start, change and end the widget are built and checked against both push services; none is sent |
| Native examples | See the [mobile build and test instructions](examples/mobile) for the platforms exercised |
| Pages | Verbatim source snippets, local assets, native screenshots, keyboard navigation and four browser widths. CI deploys after the checks pass on main |

The default engine supports iPhone from iOS 16.1 and Android from API 26. The Dioxus iOS example targets 16.2. Dynamic Island requires compatible hardware. Android promotion requires API 36+, a supporting device and user settings. Desktop applications can query capabilities or use the in-memory backend in tests. See the [engine contract](https://github.com/1eedaegon/liveactivity-rs/blob/v1.1.0/docs/contract.md) for limits and platform-specific behavior.

## Versions

From 1.0, a change that breaks an app comes only in a new major version. That covers the JavaScript API of `@1eedaegon/rumia` (the progress and layout handles and the JSX entry points), the arguments of `rumia setup`, and the Rust hooks and handles. Rumia 1 is built on Tauri 2 with `tauri-plugin-live-activity` 1, on Dioxus 0.7, and on `liveactivity` 1, which it re-exports. Moving to a release of one of them that an app has to move to as well is a new major of Rumia.

## License

MIT OR Apache-2.0.
