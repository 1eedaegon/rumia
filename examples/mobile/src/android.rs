//! Dioxus collects this metadata and packages the released liveupdate AAR.
use rumia::liveactivity::{
    Error, LiveActivity, Result,
    android::{AndroidFiles, LiveUpdateBackend},
};

#[manganis::ffi("android/liveupdate-android-0.12.2.aar")]
extern "Kotlin" {}

pub fn connect() -> Result<LiveActivity> {
    let files = manganis::android::with_activity(|env, activity| {
        let directory = env
            .call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])
            .ok()?
            .l()
            .ok()?;
        let path = env
            .call_method(directory, "getAbsolutePath", "()Ljava/lang/String;", &[])
            .ok()?
            .l()
            .ok()?;
        let path: String = env.get_string(&path.into()).ok()?.into();
        Some(path)
    })
    .ok_or_else(|| {
        Error::new(
            "CONFIGURATION_REQUIRED",
            "Android files directory unavailable",
        )
    })?;
    let backend = LiveUpdateBackend::android()?.with_files(AndroidFiles::new("Rumia", files));
    LiveActivity::builder().backend(backend).build()
}
