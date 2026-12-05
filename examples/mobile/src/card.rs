use crate::DeliveryStage;
use rumia::LayoutActivity;
use rumia::layout::{
    Accessibility, Bound, ColorName, ContentMode, Font, FontDesign, FontWeight, Frame,
    HorizontalAlignment, ImageSource, IndicatorKind, Island, IslandExpanded, Layout, Node, Style,
    hstack, image, progress, spacer, symbol, text, values, vstack, zstack,
};
use std::collections::BTreeMap;

fn courier_styles() -> BTreeMap<String, Style> {
    [
        ("card", Style::new().padding(16.0)),
        (
            "headline",
            Style::new()
                .size(30.0)
                .weight(FontWeight::Semibold)
                .monospaced_digit()
                .color(ColorName::White)
                .line_limit(1)
                .minimum_scale_factor(0.65),
        ),
        (
            "detail",
            Style::new().font(Font::Subheadline).color("#D8D8D8"),
        ),
        (
            "metadata",
            Style::new()
                .font(Font::Caption)
                .design(FontDesign::Monospaced)
                .color("#BDBDBD"),
        ),
        (
            "map",
            Style::new().frame(Frame::new().width(64.0).height(46.0)),
        ),
        ("track", Style::new().tint(ColorName::White)),
    ]
    .into_iter()
    .map(|(name, style)| (name.to_owned(), style))
    .collect()
}

fn route_map() -> Node {
    let asset = |name| {
        image(ImageSource::asset(name))
            .resizable()
            .content_mode(ContentMode::Fit)
    };
    zstack([
        asset("RouteTransit").unless("received"),
        asset("RouteHandoff").when("received"),
    ])
    .style("map")
    .accessibility(Accessibility::new().hidden())
}

pub fn parcel_layout() -> Layout {
    let title = vstack([
        text(Bound::key("headline")).style("headline"),
        text(Bound::key("detail")).style("detail"),
    ])
    .alignment(HorizontalAlignment::Leading)
    .spacing(2.0);
    let lock_screen = vstack([
        hstack([title, spacer(), route_map()]).spacing(8.0),
        progress("done").style("track"),
        hstack([
            text("COURIER / R–0417").style("metadata"),
            spacer(),
            text(Bound::key("compact")).style("metadata"),
        ]),
    ])
    .alignment(HorizontalAlignment::Leading)
    .spacing(10.0)
    .style("card");
    let expanded = IslandExpanded::new()
        .leading(symbol("shippingbox.fill"))
        .trailing(text(Bound::key("headline")))
        .bottom(text(Bound::key("detail")));
    Layout::new(lock_screen).background("#181818").island(
        Island::new()
            .expanded(expanded)
            .compact_leading(symbol("shippingbox.fill"))
            .compact_trailing(text(Bound::key("compact")))
            .minimal(progress("done").kind(IndicatorKind::Circular)),
    )
}

fn receipt_layout() -> Layout {
    let lock_screen = vstack([
        text(Bound::key("signed")).style("headline"),
        text(Bound::key("by")).style("detail"),
        text("COURIER / R–0417").style("metadata"),
    ])
    .alignment(HorizontalAlignment::Leading)
    .spacing(6.0)
    .style("card");
    Layout::new(lock_screen).background("#181818").island(
        Island::new()
            .expanded(IslandExpanded::new().bottom(text(Bound::key("signed"))))
            .compact_leading(symbol("signature"))
            .compact_trailing(text("✓"))
            .minimal(symbol("signature")),
    )
}

impl DeliveryStage {
    pub async fn advance_card(&self, card: &LayoutActivity) -> rumia::Result<(Self, &'static str)> {
        match self {
            Self::Ready => {
                card.start_with_styles(
                    values! {
                        "headline" => "Arrives 14:32", "detail" => "Seongsu → Yeonnam",
                        "compact" => "12m", "done" => 0.6, "received" => false
                    },
                    courier_styles(),
                )
                .await?;
                Ok((Self::OnTheWay, "On the way"))
            }
            Self::OnTheWay => {
                card.update(values! {
                    "headline" => "Delivered 14:29", "detail" => "Left at reception",
                    "compact" => "✓", "done" => 1.0, "received" => true
                })
                .await?;
                Ok((Self::Delivered, "Delivered"))
            }
            Self::Delivered => {
                card.replace_with_styles(
                    receipt_layout(),
                    values! { "signed" => "Signed 14:31", "by" => "Reception desk" },
                    courier_styles(),
                )
                .await?;
                Ok((Self::Signed, "Signed"))
            }
            Self::Signed => {
                card.end().await?;
                Ok((Self::Ready, "Ended"))
            }
        }
    }
}
