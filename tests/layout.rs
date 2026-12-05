use dioxus::prelude::*;
use rumia::layout::{Bound, Layout, LayoutActivityRecord, Style, progress, text, values, vstack};
use rumia::liveactivity::{
    ActivityRecord, ActivityState, Backend, BackendFuture, Capabilities, EndInput, Error,
    LayoutEndInput, LayoutReplaceInput, LayoutSnapshot, LayoutStartInput, LayoutUpdateInput,
    LiveActivity, LiveActivityBackend, Permissions, PromotionState, StartInput, UpdateInput,
    Visibility, block_on, testkit,
};
use rumia::{provide_live_activity, use_layout_activity};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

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
                // Another layout for the running activity, with the values of that layout: nothing runs here.
                let receipt = || Layout::new(vstack([text(Bound::key("signed")).style("title")]));
                assert_eq!(
                    card.replace(receipt(), values! { "signed" => "Signed 14:31" })
                        .await
                        .unwrap_err()
                        .code,
                    "NOT_FOUND"
                );
                assert_eq!(
                    card.replace_with_styles(
                        receipt(),
                        values! { "signed" => "Signed 14:31" },
                        [("title".to_owned(), Style::new().size(30.0))].into(),
                    )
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

/// The card a backend runs, and the replaces it was sent.
#[derive(Default)]
struct Shown {
    card: Option<LayoutActivityRecord>,
    replaces: Vec<LayoutReplaceInput>,
}

/// The memory backend with one layout activity beside its templates.
struct Cards {
    templates: testkit::MemoryBackend,
    shown: Arc<Mutex<Shown>>,
}

impl Cards {
    /// The running card with another snapshot, as a backend answers a change of it.
    fn show(&self, snapshot: LayoutSnapshot) -> BackendFuture<'_, LayoutActivityRecord> {
        let mut shown = self.shown.lock().unwrap();
        let card = shown.card.take();
        shown.card = card.map(|card| LayoutActivityRecord { snapshot, ..card });
        let answer = shown.card.clone();
        Box::pin(async move { answer.ok_or_else(|| Error::new("NOT_FOUND", "No card runs.")) })
    }
}

impl LiveActivityBackend for Cards {
    fn capabilities(&self) -> BackendFuture<'_, Capabilities> {
        self.templates.capabilities()
    }

    fn permissions(&self) -> BackendFuture<'_, Permissions> {
        self.templates.permissions()
    }

    fn start(&self, input: StartInput) -> BackendFuture<'_, ActivityRecord> {
        self.templates.start(input)
    }

    fn update(&self, input: UpdateInput) -> BackendFuture<'_, ActivityRecord> {
        self.templates.update(input)
    }

    fn end(&self, input: EndInput) -> BackendFuture<'_, ActivityRecord> {
        self.templates.end(input)
    }

    fn list(&self) -> BackendFuture<'_, Vec<ActivityRecord>> {
        self.templates.list()
    }

    fn start_layout(&self, input: LayoutStartInput) -> BackendFuture<'_, LayoutActivityRecord> {
        let card = LayoutActivityRecord {
            id: "card-1".into(),
            activity_key: input.activity_key,
            schema_version: 2,
            snapshot: input.snapshot,
            backend: Backend::ActivityKit,
            state: ActivityState::Active,
            visibility: Visibility::Unknown,
            degraded_features: Vec::new(),
            promotion_requested: false,
            promotion_state: PromotionState::NotApplicable,
        };
        self.shown.lock().unwrap().card = Some(card.clone());
        Box::pin(async move { Ok(card) })
    }

    fn update_layout(&self, input: LayoutUpdateInput) -> BackendFuture<'_, LayoutActivityRecord> {
        self.show(input.snapshot)
    }

    fn replace_layout(&self, input: LayoutReplaceInput) -> BackendFuture<'_, LayoutActivityRecord> {
        self.shown.lock().unwrap().replaces.push(input.clone());
        self.show(input.snapshot)
    }

    fn end_layout(&self, _: LayoutEndInput) -> BackendFuture<'_, LayoutActivityRecord> {
        let ended = self.shown.lock().unwrap().card.take();
        Box::pin(async move { ended.ok_or_else(|| Error::new("NOT_FOUND", "No card runs.")) })
    }

    fn list_layout(&self) -> BackendFuture<'_, Vec<LayoutActivityRecord>> {
        let cards = self.shown.lock().unwrap().card.iter().cloned().collect();
        Box::pin(async move { Ok(cards) })
    }
}

#[test]
fn a_dioxus_layout_replaces_its_tree_at_the_next_revision() {
    thread_local! {
        static SHOWN: Arc<Mutex<Shown>> = Arc::default();
        static CHECKED: std::cell::Cell<bool> = const {std::cell::Cell::new(false)};
    }
    fn app() -> Element {
        provide_live_activity(|| {
            LiveActivity::builder()
                .backend(Cards {
                    templates: testkit::MemoryBackend::new(),
                    shown: SHOWN.with(Arc::clone),
                })
                .build()
        })
        .unwrap();
        rsx! { Card {} }
    }
    #[component]
    fn Card() -> Element {
        let card = use_layout_activity("parcel:card", || {
            Layout::new(vstack([text(Bound::key("status")), progress("done")]))
        })
        .unwrap();
        use_hook(|| {
            block_on(async {
                let receipt = || Layout::new(vstack([text(Bound::key("signed")).style("title")]));
                let plain = || Layout::new(vstack([text(Bound::key("signed"))]));
                let title: BTreeMap<String, Style> =
                    [("title".to_owned(), Style::new().size(30.0))].into();
                let started = card
                    .start(values! { "status" => "On the way", "done" => 0.2 })
                    .await
                    .unwrap();

                // The other tree, its styles and its own values go at the revision after the start's.
                let styled = card
                    .replace_with_styles(
                        receipt(),
                        values! { "signed" => "Signed 14:31" },
                        title.clone(),
                    )
                    .await
                    .unwrap();
                assert_eq!(
                    (styled.id.as_str(), styled.snapshot.revision),
                    ("card-1", 1)
                );
                let bare = card
                    .replace(plain(), values! { "signed" => "Signed 14:32" })
                    .await
                    .unwrap();
                assert_eq!(bare.snapshot.revision, 2);
                // An update goes on from there with the values of the tree shown now.
                let updated = card
                    .update(values! { "signed" => "Signed 14:33" })
                    .await
                    .unwrap();
                assert_eq!(updated.snapshot.revision, 3);

                // A tree that names a style it does not bring reaches no backend.
                let unstyled = card.replace(receipt(), values! { "signed" => "Signed 14:34" });
                assert_eq!(unstyled.await.unwrap_err().code, "INVALID_INPUT");

                SHOWN.with(|shown| {
                    let shown = shown.lock().unwrap();
                    let [first, second] = shown.replaces.as_slice() else {
                        panic!("two replaces reach the backend");
                    };
                    assert_eq!(first.id, started.id);
                    assert_eq!(first.layout, receipt());
                    assert_eq!(first.styles, Some(title));
                    assert_eq!(
                        first.snapshot.values,
                        values! { "signed" => "Signed 14:31" }.into_inner()
                    );
                    assert_eq!((&second.layout, &second.styles), (&plain(), &None));
                    assert_eq!(second.snapshot.revision, 2);
                });

                card.end().await.unwrap();
                let ended = card.replace(plain(), values! { "signed" => "Signed 14:35" });
                assert_eq!(ended.await.unwrap_err().code, "NOT_FOUND");
                CHECKED.set(true);
            })
        });
        rsx! {}
    }
    VirtualDom::new(app).rebuild_in_place();
    assert!(CHECKED.get());
}
