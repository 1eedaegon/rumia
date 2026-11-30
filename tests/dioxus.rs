use dioxus::prelude::*;
use rumia::{
    liveactivity::{
        ActivityState, EndInput, Error, LiveActivity, StartInput, UpdateInput, block_on, testkit,
    },
    provide_live_activity, use_live_activity,
};
use std::cell::Cell;

thread_local! { static STARTS: Cell<u32> = const { Cell::new(0) }; }

#[test]
fn children_share_one_connection_across_renders_and_drive_the_lifecycle() {
    fn app() -> Element {
        provide_live_activity(|| {
            STARTS.set(STARTS.get() + 1);
            LiveActivity::builder()
                .backend(testkit::MemoryBackend::new())
                .build()
        })
        .unwrap();
        rsx! { Child {} }
    }

    #[component]
    fn Child() -> Element {
        let live = use_live_activity().unwrap();
        use_hook(|| {
            block_on(async {
                let record = live
                    .start(StartInput::progress("parcel", "Parcel", "Packed", 0.0))
                    .await
                    .unwrap();
                let updated = live
                    .update(UpdateInput::progress(
                        &record.id,
                        1,
                        "Parcel",
                        "Delivered",
                        1.0,
                    ))
                    .await
                    .unwrap();
                assert_eq!(updated.snapshot.revision, 1);
                let ended = live.end(EndInput::immediate(&record.id)).await.unwrap();
                assert_eq!(ended.state, ActivityState::Ended);
            });
        });
        rsx! {}
    }

    STARTS.set(0);
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dom.mark_dirty(ScopeId::APP);
    dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
    assert_eq!(STARTS.get(), 1);
}

#[test]
fn missing_provider_returns_a_configuration_error() {
    fn app() -> Element {
        assert_eq!(
            use_live_activity().err().unwrap().code,
            "CONFIGURATION_REQUIRED"
        );
        rsx! {}
    }
    VirtualDom::new(app).rebuild_in_place();
}

#[test]
fn descendants_receive_the_original_connection_error() {
    fn app() -> Element {
        let _ = provide_live_activity(|| Err(Error::new("NATIVE_ERROR", "setup failed")));
        rsx! { Child {} }
    }
    #[component]
    fn Child() -> Element {
        assert_eq!(use_live_activity().err().unwrap().code, "NATIVE_ERROR");
        rsx! {}
    }
    VirtualDom::new(app).rebuild_in_place();
}

#[test]
fn a_progress_hook_keeps_the_activity_across_component_renders() {
    use rumia::use_progress_activity;
    fn app() -> Element {
        provide_live_activity(|| {
            LiveActivity::builder()
                .backend(testkit::MemoryBackend::new())
                .build()
        })
        .unwrap();
        rsx! { Consumer {} }
    }
    #[component]
    fn Consumer() -> Element {
        let parcel = use_progress_activity("parcel", "Parcel").unwrap();
        let mut started = use_signal(|| false);
        block_on(async {
            if !started() {
                assert!(parcel.end().await.is_err());
                parcel.start("Packed", 0.0).await.unwrap();
                assert!(parcel.start("Packed", 0.0).await.is_err());
                started.set(true);
            } else {
                assert!(parcel.update("Bad", 2.0).await.is_err());
                assert_eq!(
                    parcel
                        .update("Delivered", 1.0)
                        .await
                        .unwrap()
                        .snapshot
                        .revision,
                    1
                );
                parcel.end().await.unwrap();
                assert!(parcel.update("Late", 0.5).await.is_err());
                parcel.start("Second delivery", 0.0).await.unwrap();
                parcel.end().await.unwrap();
                STARTS.set(STARTS.get() + 1);
            }
        });
        rsx! {}
    }
    STARTS.set(0);
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dom.render_immediate(&mut dioxus::dioxus_core::NoOpMutations);
    assert_eq!(STARTS.get(), 1);
}
