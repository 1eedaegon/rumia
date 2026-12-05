use dioxus::prelude::*;
use rumia::{ProgressActivity, provide_rumia, use_layout_activity, use_progress_activity};

mod card;

#[cfg(target_os = "android")]
mod android;

fn main() {
    dioxus::launch(app);
}

fn app() -> Element {
    let connection = provide_rumia();
    if let Err(error) = connection {
        return rsx! { p { "{error}" } };
    }
    rsx! { Delivery {} }
}

#[derive(Clone, PartialEq)]
enum DeliveryStage {
    Ready,
    OnTheWay,
    Delivered,
    Signed,
}

impl DeliveryStage {
    fn button(&self, custom: bool) -> &'static str {
        match self {
            Self::Ready => "Start delivery",
            Self::OnTheWay => "Mark delivered",
            Self::Delivered if custom => "Show receipt",
            Self::Delivered | Self::Signed => "End activity",
        }
    }

    async fn advance(&self, parcel: &ProgressActivity) -> rumia::Result<(Self, &'static str)> {
        match self {
            Self::Ready => {
                parcel.start("On the way", 0.2).await?;
                Ok((Self::OnTheWay, "On the way"))
            }
            Self::OnTheWay => {
                parcel.update("Delivered", 1.0).await?;
                Ok((Self::Delivered, "Delivered"))
            }
            Self::Delivered | Self::Signed => {
                parcel.end().await?;
                Ok((Self::Ready, "Ended"))
            }
        }
    }
}

#[component]
fn Delivery() -> Element {
    let parcel = use_progress_activity("rumia:parcel", "Parcel")?;
    let card = use_layout_activity("rumia:parcel-card", card::parcel_layout)?;
    let mut custom = use_signal(|| cfg!(target_os = "ios"));
    let mut stage = use_signal(|| DeliveryStage::Ready);
    let mut busy = use_signal(|| false);
    let mut status = use_signal(|| "Ready".to_string());
    rsx! {
        main {
            h1 { "Rumia delivery" }
            p { "{status}" }
            button {
                disabled: busy() || stage() != DeliveryStage::Ready,
                onclick: move |_| custom.toggle(),
                if custom() { "Use progress template" } else { "Use custom layout" }
            }
            button {
                disabled: busy(),
                onclick: move |_| {
                    let parcel = parcel.clone();
                    let card = card.clone();
                    async move {
                        if busy() { return; }
                        busy.set(true);
                        let current = stage();
                        let result = if custom() {
                            current.advance_card(&card).await
                        } else {
                            current.advance(&parcel).await
                        };
                        match result {
                            Ok((next, message)) => {
                                stage.set(next);
                                status.set(message.into());
                            }
                            Err(error) => status.set(error.to_string()),
                        }
                        busy.set(false);
                    }
                },
                {stage().button(custom())}
            }
        }
    }
}
