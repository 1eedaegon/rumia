//! A server renders components that use Rumia. The hooks give handles there, and no activity starts.
use dioxus::prelude::*;
use rumia::liveactivity::block_on;
use rumia::{provide_rumia, use_progress_activity};
use std::cell::RefCell;

#[allow(non_snake_case)]
fn App() -> Element {
    let _ = provide_rumia();
    rsx! { Parcel {} }
}

#[component]
fn Parcel() -> Element {
    let parcel = use_progress_activity("delivery:9", "Parcel")?;
    let mut status = use_signal(|| "waiting".to_owned());
    rsx! {
        button {
            onclick: move |_| {
                let parcel = parcel.clone();
                async move {
                    match parcel.start("On the way", 0.2).await {
                        Ok(_) => status.set("started".into()),
                        // On a server: UNSUPPORTED_PLATFORM. An activity starts only on a phone.
                        Err(error) => status.set(error.code),
                    }
                }
            },
            "Dispatch"
        }
        p { "{status}" }
    }
}

#[test]
fn a_server_renders_components_that_use_rumia() {
    let mut dom = VirtualDom::new(App);
    dom.rebuild_in_place();
    let html = dioxus::ssr::render(&dom);
    assert_eq!(html, "<button>Dispatch</button><p>waiting</p>");
}

#[test]
fn a_start_on_a_server_is_refused_with_a_code() {
    thread_local! { static ANSWER: RefCell<Option<String>> = const { RefCell::new(None) }; }
    fn app() -> Element {
        let _ = provide_rumia();
        rsx! { Eager {} }
    }
    #[component]
    fn Eager() -> Element {
        let parcel = use_progress_activity("delivery:9", "Parcel")?;
        use_hook(|| {
            let answer = block_on(parcel.start("On the way", 0.2));
            ANSWER.set(answer.err().map(|error| error.code));
        });
        rsx! {}
    }
    VirtualDom::new(app).rebuild_in_place();
    assert_eq!(ANSWER.take().as_deref(), Some("UNSUPPORTED_PLATFORM"));
}
