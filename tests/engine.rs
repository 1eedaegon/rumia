use std::{fs, path::Path};

/// The version of the package `name` in the lockfile `lock`.
fn locked(lock: &str, name: &str) -> Vec<u64> {
    let text = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(lock)).unwrap();
    let entry = format!("name = \"{name}\"\nversion = \"");
    let at = text
        .find(&entry)
        .unwrap_or_else(|| panic!("{lock} has {name}"));
    let version = text[at + entry.len()..].split('"').next().unwrap();
    version
        .split('.')
        .map(|part| part.parse().unwrap())
        .collect()
}

#[test]
fn the_engine_in_each_lock_draws_on_ios_17() {
    // activitykit 0.9.0 to 1.0.3 crashed the widget extension on iOS 17, and no activity was drawn there.
    // liveactivity 1.1.1 asks for 1.0.4, which draws. The example's extension is built from the locked package.
    for lock in ["Cargo.lock", "examples/mobile/Cargo.lock"] {
        assert!(locked(lock, "activitykit") >= vec![1, 0, 4], "{lock}");
        assert!(locked(lock, "liveactivity") >= vec![1, 1, 1], "{lock}");
    }
    // An application that adds the crate cannot resolve to an engine whose widget crashes.
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    assert!(
        manifest.contains("\nliveactivity = \"1.1.1\"\n"),
        "the dependency's floor"
    );
}
