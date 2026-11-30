//! Share a native Live Activity connection across a Dioxus component tree.
#![forbid(unsafe_code)]

use dioxus_core::{provide_context, try_consume_context, use_hook};
use liveactivity::{Error, LiveActivity, Result};

/// The engine and request types shared with the Tauri plugin.
pub use liveactivity;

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
