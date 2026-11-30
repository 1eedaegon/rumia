use crate::DeliveryStage;
use rumia::LayoutActivity;
use rumia::layout::{
    Accessibility, Bound, ColorName, Font, FontDesign, FontWeight, Frame, HorizontalAlignment,
    IndicatorKind, Island, IslandExpanded, Layout, Node, Style, hstack, path, progress, spacer,
    symbol, text, values, vstack, zstack,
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
        ("blocks", Style::new().color("#464646")),
        ("ink", Style::new().color(ColorName::White)),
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
    let bounds = [64.0, 46.0];
    zstack([
        path("M2 3h13v8H2z M20 3h16v8H20z M41 3h20v8H41z M2 16h9v12H2z M16 16h14v7H16z M35 16h12v7H35z M52 16h9v13H52z M2 33h14v11H2z M21 29h10v15H21z M36 29h11v15H36z M52 34h9v10H52z", bounds).style("blocks"),
        path("M5 30H14L19 25H32L39 14H54 M50 10L55 14L50 18", bounds).stroke(2.5).style("ink").unless("received"),
        path("M19 23L28 32L47 13", bounds).stroke(4.0).style("ink").when("received"),
    ]).style("map").accessibility(Accessibility::new().hidden())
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
                card.end().await?;
                Ok((Self::Ready, "Ended"))
            }
        }
    }
}
