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
fn the_engine_in_each_lock_runs_on_ios_16_and_17() {
    // activitykit 0.9.0 to 1.0.3 crashed the widget extension on iOS 17, and no activity was drawn there. And
    // from 0.5.0 to 1.0.4 an application built for iOS 16.1 or later with Xcode 26 did not launch on iOS 16 and
    // 17: its bridge named a type that only iOS 18 has. liveactivity 1.1.2 asks for 1.0.5, which has neither.
    // The example's library and its extension are built from the locked package. A replaced layout travels in
    // the activity's content, which a widget extension draws from activitykit 1.1.0 (liveactivity 1.2.0). And
    // on liveactivity 1.2.0 an unoptimized Android application ran out of stack at a layout's update, on the
    // web view's thread that hands the tap over: 1.2.1 reads its store on a thread of its own.
    for lock in ["Cargo.lock", "examples/mobile/Cargo.lock"] {
        assert!(locked(lock, "activitykit") >= vec![1, 1, 0], "{lock}");
        assert!(locked(lock, "liveactivity") >= vec![1, 2, 2], "{lock}");
    }
    // An application that adds the crate cannot resolve to an engine that fails there.
    let manifest =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml")).unwrap();
    assert!(
        manifest.contains("\nliveactivity = \"1.2.2\"\n"),
        "the dependency's floor"
    );
}

#[test]
fn no_lock_has_a_json_reader_with_a_known_advisory() {
    // serde_json before 1.0.157 could overflow the stack on a `Value` read from JSON that is not trusted
    // (RUSTSEC-2026-0650), with two lesser faults beside it (RUSTSEC-2026-0649, -0659). liveactivity 1.2.2 asks
    // for 1.0.157, so an application that adds this crate cannot resolve below it; the three locks here are
    // what the example and the checks are built from.
    for lock in [
        "Cargo.lock",
        "examples/mobile/Cargo.lock",
        "tests/checks/Cargo.lock",
    ] {
        assert!(locked(lock, "serde_json") >= vec![1, 0, 157], "{lock}");
    }
}

#[test]
fn the_example_bundles_the_aar_of_the_engine_in_its_lock() {
    // The Android example is built with the crate of its lock and with the AAR that its script fetches and its
    // binding names. They are one version: an AAR of another one may not know what the crate sends.
    let lock = fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/mobile/Cargo.lock"),
    )
    .unwrap();
    // The AARs of liveupdate 1.0.1 to 1.1.2 asked an application to compile against API 37. The project that the
    // Dioxus CLI 0.7.10 makes compiles against API 36, and its build stopped at the check of the AAR's metadata.
    assert!(
        locked("examples/mobile/Cargo.lock", "liveupdate") >= vec![1, 1, 3],
        "an AAR that an application on API 36 builds with"
    );
    let entry = "name = \"liveupdate\"\nversion = \"";
    let at = lock.find(entry).expect("the example's lock has liveupdate");
    let version = lock[at + entry.len()..].split('"').next().unwrap();
    let read =
        |file: &str| fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap();
    let script = read("examples/mobile/android/fetch-aar.sh");
    assert!(
        script.contains(&format!("asset=liveupdate-android-{version}.aar\n")),
        "the script fetches the AAR of liveupdate {version}"
    );
    assert!(
        script.contains(&format!("/releases/download/v{version}/")),
        "from the release of {version}"
    );
    assert!(
        read("examples/mobile/src/android.rs")
            .contains(&format!("\"android/liveupdate-android-{version}.aar\"")),
        "the binding names the AAR of liveupdate {version}"
    );
}
