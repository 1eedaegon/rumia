//! A Dioxus-owned handle to one native progress activity.
use crate::{ActivityRecord, Result, active, use_live_activity};
use dioxus_core::use_hook;
use liveactivity::{Activity, StartInput, UpdateInput};
use std::rc::Rc;

/// Clones share the active generation and serialize its mutations.
#[derive(Clone)]
pub struct ProgressActivity(Rc<Progress>);

struct Progress {
    activity: Activity,
    title: String,
}

impl ProgressActivity {
    pub async fn start(&self, status: &str, progress: f64) -> Result<ActivityRecord> {
        let p = &self.0;
        if p.activity.current().await?.is_some() {
            return Err(active());
        }
        p.activity
            .start(|key| StartInput::progress(key, &p.title, status, progress))
            .await
    }

    pub async fn update(&self, status: &str, progress: f64) -> Result<ActivityRecord> {
        let p = &self.0;
        p.activity
            .update(|id, revision| UpdateInput::progress(id, revision, &p.title, status, progress))
            .await
    }

    pub async fn end(&self) -> Result<ActivityRecord> {
        self.0.activity.end().await
    }
}

/// Create one handle per component mount. Key and title are read on mount.
pub fn use_progress_activity(key: &str, title: &str) -> Result<ProgressActivity> {
    let live = use_live_activity()?;
    Ok(use_hook(|| {
        ProgressActivity(Rc::new(Progress {
            activity: live.activity(key),
            title: title.to_owned(),
        }))
    }))
}
