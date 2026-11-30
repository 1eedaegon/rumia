//! Build native activity layouts and bind new values to their content.
use crate::{LiveActivity, Result, session::Session, use_live_activity};
use dioxus_core::use_hook;
use liveactivity::{LayoutEndInput, LayoutSnapshot, LayoutStartInput, LayoutUpdateInput};
use std::{collections::BTreeMap, rc::Rc};

pub use liveactivity::activitykit::{Values, layout::*, values};
pub use liveactivity::{Bound, Layout, LayoutActivityRecord};

/// A component-owned native layout. Each update replaces its complete set of bound values.
#[derive(Clone)]
pub struct LayoutActivity(Rc<Card>);

struct Card {
    live: LiveActivity,
    key: String,
    layout: Layout,
    session: Session,
}

impl LayoutActivity {
    pub async fn start(&self, values: Values) -> Result<LayoutActivityRecord> {
        self.start_with_styles(values, BTreeMap::new()).await
    }

    /// Start a generation with native styles referenced by name in its layout.
    pub async fn start_with_styles(
        &self,
        values: Values,
        styles: BTreeMap<String, Style>,
    ) -> Result<LayoutActivityRecord> {
        let p = &self.0;
        let snapshot = LayoutSnapshot::new(0, values.into_inner());
        let mut input = LayoutStartInput::new(p.key.as_str(), p.layout.clone(), snapshot);
        input.styles = (!styles.is_empty()).then_some(styles);
        p.session.start(p.live.start_layout(input)).await
    }

    pub async fn update(&self, values: Values) -> Result<LayoutActivityRecord> {
        let p = &self.0;
        p.session
            .update(|id, revision| {
                let snapshot = LayoutSnapshot::new(revision, values.into_inner());
                p.live.update_layout(LayoutUpdateInput::new(id, snapshot))
            })
            .await
    }

    pub async fn end(&self) -> Result<LayoutActivityRecord> {
        let p = &self.0;
        p.session
            .end(|id| p.live.end_layout(LayoutEndInput::immediate(id)))
            .await
    }
}

/// Construct the native layout once on mount. Cloning the handle shares its active generation.
pub fn use_layout_activity(key: &str, layout: impl FnOnce() -> Layout) -> Result<LayoutActivity> {
    let live = use_live_activity()?;
    Ok(use_hook(|| {
        LayoutActivity(Rc::new(Card {
            live,
            key: key.to_owned(),
            layout: layout(),
            session: Session::default(),
        }))
    }))
}
