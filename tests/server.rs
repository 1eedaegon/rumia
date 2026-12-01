//! What a server sends so that the widget starts, changes and ends on a phone while the app is closed: the
//! layout and the values an app would give its handle, as push messages. Sending them is liveactivity's
//! `server` feature; this builds and checks them.
use rumia::layout::{Bound, Layout, progress, text, values, vstack};
use rumia::liveactivity::{
    Alert, LayoutSnapshot, LayoutStartInput,
    push::{Application, Message, Platform, Target},
};

#[test]
fn a_server_builds_the_pushes_that_start_change_and_end_the_widget() {
    // The layout is data, drawn by the widget the app already has: a server may send one the app never saw.
    let layout = Layout::new(vstack([text(Bound::key("status")), progress("done")]));
    let first = values! { "status" => "On the way", "done" => 0.2 };
    // A new id for every start, and an alert, which a start on iOS needs.
    let start = Message::start(
        "5c0d6c1e-9a41-4b0f-8f0e-2d6f3a1b7c90",
        LayoutStartInput::new(
            "delivery:9",
            layout,
            LayoutSnapshot::new(0, first.into_inner()),
        ),
    )
    .alert(Alert::new("Parcel", "On the way"));
    // The server counts the revisions of an activity it pushes to.
    let last = values! { "status" => "Delivered", "done" => 1.0 };
    let update = Message::update("delivery:9", LayoutSnapshot::new(1, last.into_inner()));
    let end = Message::end("delivery:9");

    // What the phones told the server: iOS's token for starts, and the app's FCM token on Android.
    let iphone = Target::ApnsPushToStart {
        token: "0a1b2c3d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8f9".into(),
    };
    let android = Target::Fcm {
        token: "dK3x:APA91bExampleRegistrationToken".into(),
    };
    let app = Application::new()
        .bundle_id("dev.example.app")
        .fcm_project("example-project");

    // One request for each push service, at most 4096 bytes: liveactivity's `Sender` signs and posts it.
    let to_iphone = start.request(&iphone, &app).unwrap();
    assert_eq!(to_iphone.platform, Platform::Apns);
    assert!(to_iphone.body.contains("delivery:9"));
    for message in [&start, &update, &end] {
        let to_android = message.request(&android, &app).unwrap();
        assert_eq!(to_android.platform, Platform::Fcm);
        assert!(to_android.body.len() <= 4096);
    }
    // An update goes to the activity's own token on iOS, not to the token for starts.
    assert_eq!(
        update.request(&iphone, &app).unwrap_err().code,
        "INVALID_INPUT"
    );
}
