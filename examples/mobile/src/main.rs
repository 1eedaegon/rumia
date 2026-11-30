use dioxus::prelude::*;
use rumia::liveactivity::{EndInput, LiveActivity, StartInput, UpdateInput};
use rumia::{provide_live_activity, use_live_activity};

#[cfg(target_os = "android")]
mod android;

#[cfg(target_os = "android")]
use android::connect;

#[cfg(not(target_os = "android"))]
fn connect() -> rumia::liveactivity::Result<LiveActivity> {
    LiveActivity::builder().build()
}

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    let connection = provide_live_activity(connect);
    if let Err(error) = connection {
        return rsx! { p { "{error}" } };
    }
    rsx! { Delivery {} }
}

#[derive(Clone, PartialEq)]
enum DeliveryStage {
    Ready,
    OnTheWay(String),
    Delivered(String),
}

impl DeliveryStage {
    fn button(&self) -> &'static str {
        match self {
            Self::Ready => "Start delivery",
            Self::OnTheWay(_) => "Mark delivered",
            Self::Delivered(_) => "End activity",
        }
    }

    async fn advance(
        &self,
        live: &LiveActivity,
    ) -> rumia::liveactivity::Result<(Self, &'static str)> {
        match self {
            Self::Ready => {
                let input = StartInput::progress("rumia:parcel", "Parcel", "On the way", 0.2);
                let record = live.start(input).await?;
                Ok((Self::OnTheWay(record.id), "On the way"))
            }
            Self::OnTheWay(id) => {
                live.update(UpdateInput::progress(id, 1, "Parcel", "Delivered", 1.0))
                    .await?;
                Ok((Self::Delivered(id.clone()), "Delivered"))
            }
            Self::Delivered(id) => {
                live.end(EndInput::immediate(id)).await?;
                Ok((Self::Ready, "Ended"))
            }
        }
    }
}

#[component]
fn Delivery() -> Element {
    let live = use_live_activity()?;
    let mut stage = use_signal(|| DeliveryStage::Ready);
    let mut busy = use_signal(|| false);
    let mut status = use_signal(|| "Ready".to_string());
    rsx! {
        main {
            h1 { "Rumia delivery" }
            p { "{status}" }
            button {
                disabled: busy(),
                onclick: move |_| {
                    let live = live.clone();
                    async move {
                        if busy() { return; }
                        busy.set(true);
                        match stage().advance(&live).await {
                            Ok((next, message)) => {
                                stage.set(next);
                                status.set(message.into());
                            }
                            Err(error) => status.set(error.to_string()),
                        }
                        busy.set(false);
                    }
                },
                {stage().button()}
            }
        }
    }
}
