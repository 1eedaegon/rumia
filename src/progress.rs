//! A Dioxus-owned handle to one native progress activity.
use crate::{ActivityRecord, LiveActivity, Result, session::Session, use_live_activity};
use dioxus_core::use_hook;
use liveactivity::{EndInput, StartInput, UpdateInput};
use std::rc::Rc;

/// Clones share the active generation and serialize its mutations.
#[derive(Clone)]
pub struct ProgressActivity(Rc<Progress>);

struct Progress {
    live: LiveActivity,
    key: String,
    title: String,
    session: Session,
}

impl ProgressActivity {
    pub async fn start(&self, status: &str, progress: f64) -> Result<ActivityRecord> {
        let p = &self.0;
        let input = StartInput::progress(&p.key, &p.title, status, progress);
        p.session.start(p.live.start(input)).await
    }

    pub async fn update(&self, status: &str, progress: f64) -> Result<ActivityRecord> {
        let p = &self.0;
        p.session
            .update(|id, revision| {
                p.live.update(UpdateInput::progress(
                    &id, revision, &p.title, status, progress,
                ))
            })
            .await
    }

    pub async fn end(&self) -> Result<ActivityRecord> {
        let p = &self.0;
        p.session
            .end(|id| p.live.end(EndInput::immediate(&id)))
            .await
    }
}

/// Create one handle per component mount. Key and title are read on mount.
pub fn use_progress_activity(key: &str, title: &str) -> Result<ProgressActivity> {
    let live = use_live_activity()?;
    Ok(use_hook(|| {
        ProgressActivity(Rc::new(Progress {
            live,
            key: key.to_owned(),
            title: title.to_owned(),
            session: Session::default(),
        }))
    }))
}
