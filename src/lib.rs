//! Share a native Live Activity connection across a Dioxus component tree.
#![forbid(unsafe_code)]

use dioxus_core::{provide_context, try_consume_context, use_hook};
pub use liveactivity::{ActivityRecord, Error, LiveActivity, Result};

pub mod layout;
mod progress;
pub use layout::{LayoutActivity, use_layout_activity};
pub use progress::{ProgressActivity, use_progress_activity};

#[cfg(target_os = "android")]
mod android;

/// The engine and request types shared with the Tauri plugin.
pub use liveactivity;

/// A second start while the activity of the handle runs.
fn active() -> Error {
    Error::new("CONFLICT", "This activity is already active.")
}

#[derive(Clone)]
struct Connection(Result<LiveActivity>);

/// Initialize once per mounted provider. Call unconditionally in the app root.
/// The closure can configure a native backend, an event sink, or a test backend.
/// Descendants receive the original initialization error if connection fails.
pub fn provide_live_activity(
    connect: impl FnOnce() -> Result<LiveActivity>,
) -> Result<LiveActivity> {
    use_hook(|| provide_context(Connection(connect()))).0
}

/// Access the closest provider from a component. Ending an activity is explicit.
pub fn use_live_activity() -> Result<LiveActivity> {
    try_consume_context::<Connection>()
        .ok_or_else(|| {
            Error::new(
                "CONFIGURATION_REQUIRED",
                "Mount a Rumia provider above this component.",
            )
        })?
        .0
}

/// Mount Rumia once in the app root, before rendering activity consumers.
pub fn provide_rumia() -> Result<LiveActivity> {
    #[cfg(target_os = "android")]
    return provide_live_activity(android::connect);
    #[cfg(not(target_os = "android"))]
    provide_live_activity(|| LiveActivity::builder().build())
}
