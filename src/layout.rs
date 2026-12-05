//! Build native activity layouts and bind new values to their content.
use crate::{Result, active, use_live_activity};
use dioxus_core::use_hook;
use liveactivity::{LayoutReplaceInput, LayoutSnapshot, LayoutStartInput, LayoutUpdateInput};
use std::{collections::BTreeMap, rc::Rc};

pub use liveactivity::activitykit::{Values, layout::*, values};
pub use liveactivity::{Bound, Layout, LayoutActivityRecord};

/// A component-owned native layout. Each update replaces its complete set of bound values.
#[derive(Clone)]
pub struct LayoutActivity(Rc<Card>);

struct Card {
    activity: liveactivity::LayoutActivity,
    layout: Layout,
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
        if p.activity.current().await?.is_some() {
            return Err(active());
        }
        p.activity
            .start(|key| {
                let snapshot = LayoutSnapshot::new(0, values.into_inner());
                let mut input = LayoutStartInput::new(key, p.layout.clone(), snapshot);
                input.styles = (!styles.is_empty()).then_some(styles);
                input
            })
            .await
    }

    pub async fn update(&self, values: Values) -> Result<LayoutActivityRecord> {
        self.0
            .activity
            .update(|id, revision| {
                LayoutUpdateInput::new(id, LayoutSnapshot::new(revision, values.into_inner()))
            })
            .await
    }

    /// Show another layout in the running generation, with the complete values of that layout.
    pub async fn replace(&self, layout: Layout, values: Values) -> Result<LayoutActivityRecord> {
        self.replace_with_styles(layout, values, BTreeMap::new())
            .await
    }

    /// Replace the layout together with the native styles it references by name.
    pub async fn replace_with_styles(
        &self,
        layout: Layout,
        values: Values,
        styles: BTreeMap<String, Style>,
    ) -> Result<LayoutActivityRecord> {
        self.0
            .activity
            .replace(|id, revision| {
                let snapshot = LayoutSnapshot::new(revision, values.into_inner());
                let mut input = LayoutReplaceInput::new(id, layout, snapshot);
                input.styles = (!styles.is_empty()).then_some(styles);
                input
            })
            .await
    }

    pub async fn end(&self) -> Result<LayoutActivityRecord> {
        self.0.activity.end().await
    }
}

/// Construct the native layout once on mount. Cloning the handle shares its active generation.
pub fn use_layout_activity(key: &str, layout: impl FnOnce() -> Layout) -> Result<LayoutActivity> {
    let live = use_live_activity()?;
    Ok(use_hook(|| {
        LayoutActivity(Rc::new(Card {
            activity: live.layout_activity(key),
            layout: layout(),
        }))
    }))
}
