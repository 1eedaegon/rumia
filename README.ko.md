# Rumia

Tauri 2와 Dioxus 0.7 앱에서 배송 진행률이나 타이머를 iOS 잠금 화면과 Android 알림에 표시하는 Rust 라이브러리입니다. 두 프레임워크가 같은 `liveactivity` 엔진을 사용합니다.

- **Tauri**는 배포된 `tauri-plugin-live-activity`를 그대로 설치합니다. Tauri 프로젝트를 생성한 뒤 플러그인의 setup을 실행하고 Rust 빌더에 플러그인을 등록합니다. [설치 및 예제](https://1eedaegon.github.io/rumia/#tauri)
- **Dioxus**는 `cargo add --git https://github.com/1eedaegon/rumia rumia`로 설치합니다. 루트에서 연결을 한 번 만들면 자식 컴포넌트가 같은 연결을 사용합니다. iOS 위젯 확장과 Android 알림 권한·AAR 설정은 모바일 예제에서 확인할 수 있습니다. [모바일 예제](examples/mobile)
- **호환성**은 실행 환경에 따라 달라집니다. Android 8 이상에서 지속 알림을 제공하며, Android 16 이상에서도 Live Update 승격 여부는 기기와 설정에 따라 달라집니다. Dioxus 예제의 iOS 최소 버전은 16.2입니다. [검증 범위](README.md#verification)
- **기여**는 문서 수정, 재현 가능한 버그, 기기별 실행 결과부터 받습니다. 사용한 OS와 모델, 라이브러리 버전, 기대한 화면과 실제 화면을 함께 남겨 주세요. [기여 가이드](CONTRIBUTING.md)
