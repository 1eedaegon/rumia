# Rumia integration design

## Product scope

An app author can keep one delivery visible while the app moves between screens. Both examples send the same activity key, progress values, revisions and dismissal policy. The native system controls the surface and the lifetime. The guides pair literal excerpts from the example modules with cropped captures of the iOS Live Activity and Android notification. The Rumia Tauri bindings accept TSX layouts. The Dioxus hook constructs a native tree on mount. Both handles bind progress and text values, serialize operations and advance their revision after a successful native update.

## Architecture

| Layer | Responsibility |
| --- | --- |
| Tauri 2 host | Expose Rumia sessions to the webview and configure the native adapter during setup |
| Dioxus host | Provide one connection per mounted root and resolve it from descendant components |
| liveactivity | Validate requests, dispatch to the backend, enforce lifecycle rules, deliver native events |
| iOS extension | Render the ActivityKit schema with the matching activitykit Swift package |
| Android AAR | Post notifications and record native actions for the Rust backend |

The default Dioxus provider connects to the platform and configures Android app-private storage. Advanced callers can supply a connection factory. This keeps OS-specific setup, event handling and error recovery in the host while preserving typed Rust access to the engine. Context stores the result, including initialization failures, so every consumer sees the same outcome on each render. A fresh provider mount can retry.

## Verification and release

Host CI checks the provider lifecycle, errors, the Tauri guest calls, and the static Pages artifact. Native tests drive a separate delivery app so a host-only pass cannot be mistaken for an on-device result. Device reports should distinguish a signed app on hardware from a simulator build, and a promoted Android Live Update from an ordinary notification.

Future extensions include custom layout action round trips and distribution-signed Dioxus builds. Each needs a reproducible app, an OS/version entry and a device-level assertion before it appears as verified in the support table.
