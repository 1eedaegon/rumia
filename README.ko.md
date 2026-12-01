# Rumia

Tauri와 Dioxus 앱에서 배송 같은 작업을 iPhone 잠금 화면과 Android 알림에 표시합니다. 앱은 작업의 키와 내용을 정하고, Rumia는 네이티브 활동 ID와 갱신 번호를 관리합니다.

[컴포넌트 예제](https://1eedaegon.github.io/rumia/docs/components/) · [전체 기능과 세부 설정](https://1eedaegon.github.io/rumia/docs/features.html)

- **Tauri** — 앱에 `npm install @1eedaegon/rumia`로 설치합니다. 네이티브 프로젝트를 초기화한 뒤 `npx rumia setup`을 실행하고 안내된 어댑터를 등록합니다. 프런트엔드에서는 `@1eedaegon/rumia`에서 `progressActivity` 또는 `layoutActivity`를 가져옵니다. [설치](https://1eedaegon.github.io/rumia/docs/installation.html#tauri) · [TSX 카드 예제](examples/tauri/parcel-card.tsx)
- **Dioxus** — `cargo add --git https://github.com/1eedaegon/rumia rumia`로 설치합니다. 루트에서 `provide_rumia()`를 호출하고 자식 컴포넌트에서 `use_progress_activity` 또는 `use_layout_activity`로 핸들을 얻습니다. RSX 이벤트에서 비동기 작업이 성공하면 Signal을 갱신합니다. [Dioxus 가이드](https://1eedaegon.github.io/rumia/docs/dioxus.html) · [모바일 앱](examples/mobile)
- **첫 실행** — 핸들의 `start`, `update`, `end`로 배송 시작부터 완료까지 진행합니다. [첫 액티비티](https://1eedaegon.github.io/rumia/docs/first-activity.html) · [검증 범위](README.md#verification) · [기여 안내](CONTRIBUTING.md)
- **버전** — 1.0부터 앱을 깨는 변경은 새 major 버전에서만 나옵니다. `@1eedaegon/rumia`의 JavaScript API(진행률·레이아웃 핸들, JSX 진입점), `rumia setup`의 인자, Rust 훅과 핸들이 대상입니다. Rumia 1은 Tauri 2와 `tauri-plugin-live-activity` 1, Dioxus 0.7, `liveactivity` 1 위에서 만들어집니다. 앱도 함께 옮겨야 하는 상위 버전으로 올리는 일은 Rumia의 새 major입니다. [Versions](README.md#versions)
