use dioxus::prelude::*;
use rumia::layout::{Bound, Layout, Style, progress, text, values, vstack};
use rumia::liveactivity::{LiveActivity, block_on, testkit};
use rumia::{provide_live_activity, use_layout_activity};

#[test]
fn a_dioxus_layout_surfaces_unsupported_backends_and_stays_idle() {
    fn app() -> Element {
        provide_live_activity(|| {
            LiveActivity::builder()
                .backend(testkit::MemoryBackend::new())
                .build()
        })
        .unwrap();
        rsx! { Card {} }
    }
    #[component]
    fn Card() -> Element {
        let card = use_layout_activity("parcel:card", || {
            Layout::new(vstack([
                text("Parcel").style("title"),
                text(Bound::key("status")),
                progress("done"),
            ]))
        })
        .unwrap();
        use_hook(|| {
            block_on(async {
                assert!(card.end().await.is_err());
                let missing_style = card
                    .start(values! { "status" => "On the way", "done" => 0.2 })
                    .await
                    .unwrap_err();
                assert_eq!(missing_style.code, "INVALID_INPUT");
                let error = card
                    .start_with_styles(
                        values! { "status" => "On the way", "done" => 0.2 },
                        [("title".to_owned(), Style::new().size(30.0))].into(),
                    )
                    .await
                    .unwrap_err();
                assert_eq!(error.code, "UNSUPPORTED_FEATURE");
                assert_eq!(
                    card.update(values! { "status" => "Delivered", "done" => 1.0 })
                        .await
                        .unwrap_err()
                        .code,
                    "NOT_FOUND"
                );
                CHECKED.set(true);
            })
        });
        rsx! {}
    }
    thread_local! {static CHECKED: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};}
    VirtualDom::new(app).rebuild_in_place();
    assert!(CHECKED.get());
}
