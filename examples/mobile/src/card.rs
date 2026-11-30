use crate::DeliveryStage;
use rumia::LayoutActivity;
use rumia::layout::{Bound, Layout, progress, text, values, vstack};

pub fn parcel_layout() -> Layout {
    Layout::new(vstack([
        text("Parcel"),
        text(Bound::key("status")),
        progress("done"),
    ]))
}

impl DeliveryStage {
    pub async fn advance_card(&self, card: &LayoutActivity) -> rumia::Result<(Self, &'static str)> {
        match self {
            Self::Ready => {
                card.start(values! { "status" => "On the way", "done" => 0.2 })
                    .await?;
                Ok((Self::OnTheWay, "On the way"))
            }
            Self::OnTheWay => {
                card.update(values! { "status" => "Delivered", "done" => 1.0 })
                    .await?;
                Ok((Self::Delivered, "Delivered"))
            }
            Self::Delivered => {
                card.end().await?;
                Ok((Self::Ready, "Ended"))
            }
        }
    }
}
