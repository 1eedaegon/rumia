//! Use the built site in Chrome at four viewport sizes.

mod chrome;

use std::io::Cursor;
use std::path::PathBuf;
use std::sync::{Mutex, PoisonError};
use std::{env, fs};

use chrome::Name::{Any, Has, Is, StartsWith};
use chrome::{Page, css, role};

/// One browser at a time, as before: side by side they push actions past their timeout.
static TURN: Mutex<()> = Mutex::new(());

fn repository() -> PathBuf {
    fs::canonicalize(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).expect("repository root")
}

fn setting(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

/// `SITE_URL`, or the built landing page as a file URL.
fn home() -> String {
    setting("SITE_URL").unwrap_or_else(|| {
        let index = repository().join("target/pages/index.html");
        let path = index.to_str().expect("UTF-8 path");
        assert!(
            index.is_file(),
            "{path} is missing: run python3 docs/build.py first"
        );
        let plain = |byte: u8| byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte);
        let encode = |byte: u8| {
            if plain(byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        };
        format!("file://{}", path.bytes().map(encode).collect::<String>())
    })
}

fn save(name: String, png: &[u8]) {
    let folder = setting("CAPTURE_DIR").map(PathBuf::from);
    let folder = folder.unwrap_or_else(|| repository().join("target/design-review"));
    fs::create_dir_all(&folder).expect("screenshot folder");
    fs::write(folder.join(name), png).expect("screenshot saved");
}

fn scroll_width(page: &mut Page) -> u64 {
    page.eval("document.documentElement.scrollWidth")
        .as_u64()
        .expect("a width")
}

fn check_dither(screenshot: &[u8]) {
    let mut decoder = png::Decoder::new(Cursor::new(screenshot));
    decoder.set_transformations(png::Transformations::normalize_to_color8());
    let mut reader = decoder.read_info().expect("PNG screenshot");
    let mut data = vec![0; reader.output_buffer_size().expect("screenshot size")];
    let frame = reader.next_frame(&mut data).expect("PNG pixels");
    let (width, height, samples) = (
        frame.width as usize,
        frame.height as usize,
        frame.color_type.samples(),
    );
    let colors = if samples < 3 { 1 } else { 3 };
    let share = |length: usize, part: f64| (length as f64 * part).ceil() as usize;
    let mut shades = Vec::new();
    for y in share(height, 0.49)..share(height, 0.68) {
        for x in share(width, 0.55)..share(width, 0.83) {
            let pixel = &data[(y * width + x) * samples..][..colors];
            let (dark, light) = (
                pixel.iter().min().expect("a pixel"),
                pixel.iter().max().expect("a pixel"),
            );
            assert!(
                light - dark <= 1,
                "parcel face is grey at {x},{y}: {pixel:?}"
            );
            shades.push(pixel[0]);
        }
    }
    let (dark, light) = (
        shades.iter().min().expect("parcel pixels"),
        shades.iter().max().expect("parcel pixels"),
    );
    assert!(light - dark >= 70, "parcel face retains its dither pattern");
}

fn check_guides(page: &mut Page, home: &str, width: u64) {
    page.press("Tab");
    assert_eq!(
        page.attribute(&css(":focus"), "href").as_deref(),
        Some("#main")
    );
    let header = role("navigation", Has("Main navigation"));
    page.follow(&header.role("link", Is("Features")));
    assert_eq!(
        page.attribute(&header.role("link", Has("Features")), "aria-current")
            .as_deref(),
        Some("page")
    );
    page.follow(&css("article").role("link", Has("Appearance")));
    assert_eq!(page.eval("location.hash"), "#styles");
    assert_eq!(scroll_width(page), width);
    page.goto(home);
    page.follow(&role("link", Is("Get started")));
    let contents = role("navigation", Has("Documentation"));
    let frameworks = header.role("group", Has("Framework"));
    let selected = frameworks.css(r#"[aria-current="page"]"#);
    let article = css("article");
    assert_eq!(page.inner_text(&selected), "Tauri");
    assert!(
        page.inner_text(&article)
            .contains("npm install @1eedaegon/rumia")
    );
    page.follow(&frameworks.role("link", Has("Dioxus")));
    assert!(page.inner_text(&article).contains("cargo add"));
    page.follow(&contents.role("link", Has("First activity")));
    assert!(page.inner_text(&article).contains("use_progress_activity"));
    page.follow(&header.role("link", Has("Components")));
    page.follow(&article.role("link", Is("Text")));
    assert!(
        page.inner_text(&css("article pre"))
            .contains("text(Bound::key")
    );
    page.reload();
    assert_eq!(page.inner_text(&selected), "Dioxus");
    page.focus(&frameworks.role("link", Has("Tauri")));
    page.navigate(|page| page.press("Enter"));
    assert_eq!(page.inner_text(&css("h1")), "Text");
    assert!(page.inner_text(&css("article pre")).contains("<Text bind="));
    assert_eq!(page.inner_text(&selected), "Tauri");
    assert_eq!(scroll_width(page), width);
    page.go_back();
    assert_eq!(page.inner_text(&selected), "Dioxus");
    page.goto(home);
}

fn check_delivery_preview(page: &mut Page, width: u64) {
    let preview = role("region", Has("Delivery preview"));
    let button = preview.role("button", Any);
    let stage = preview.css(r#"[aria-current="step"]"#);
    for (step, action, command) in [
        ("On the way", "Mark delivered", "startCard()"),
        ("Delivered", "End activity", "deliverCard()"),
        ("Dismissed", "Replay delivery", "dismissCard()"),
    ] {
        assert_eq!(page.inner_text(&stage), step);
        assert_eq!(page.inner_text(&button), action);
        assert!(page.is_visible(&preview.text(command)));
        let meter = preview.role("progressbar", Any);
        if step == "Dismissed" {
            assert_eq!(page.count(&meter), 0);
            assert!(page.is_visible(&preview.text("Activity ended")));
            assert!(!page.is_visible(&preview.css(".courier-card")));
            assert!(!page.is_visible(&preview.css(".compact-island")));
        } else {
            let delivered = step == "Delivered";
            let read = |page: &mut Page, selector: &str| page.inner_text(&preview.css(selector));
            assert_eq!(
                page.attribute(&meter, "value").as_deref(),
                Some(if delivered { "100" } else { "60" })
            );
            assert_eq!(
                read(page, ".courier-time"),
                if delivered { "14:29" } else { "14:32" }
            );
            assert_eq!(
                read(page, ".courier-detail"),
                if delivered {
                    "Left at reception"
                } else {
                    "Seongsu → Yeonnam"
                }
            );
            assert_eq!(
                read(page, ".compact-value"),
                if delivered { "✓" } else { "12m" }
            );
            assert_eq!(page.is_visible(&preview.css(".delivery-check")), delivered);
        }
        assert_eq!(scroll_width(page), width);
        save(
            format!("parcel-{}-{width}.png", step.replace(' ', "-")),
            &page.screenshot_of(&preview),
        );
        page.focus(&button);
        page.press("Enter");
    }
    assert_eq!(page.inner_text(&stage), "On the way");
}

fn introduction_source_examples_and_native_output(width: u32, height: u32) {
    let _turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let home = home();
    let page = &mut Page::open(width, height);
    page.goto(&home);
    page.eval("document.fonts.ready.then(() => true)");
    let art = css(".hero .parcel");
    page.wait_visible(&art);
    check_dither(&page.screenshot_of(&art));
    let title = page.bounds(&css("h1"));
    let bounds = page.bounds(&art);
    if width >= 760 {
        assert!(
            title.x + title.width <= bounds.x + 2.0,
            "the title stays left of the parcel"
        );
    } else {
        assert!(
            title.y + title.height <= bounds.y,
            "the title stays above the parcel"
        );
    }
    assert_eq!(scroll_width(page), u64::from(width));
    page.eval("window.scrollTo(0, 0)");
    save(format!("hero-{width}x{height}.png"), &page.screenshot());
    check_guides(page, &home, u64::from(width));
    check_delivery_preview(page, u64::from(width));
    let result = css("#preview");
    assert!(page.inner_text(&result.css("pre")).contains("deliverCard"));
    assert!(page.is_visible(&result.role("img", StartsWith("Arrives 14:32"))));
    let figures = page.all(&result.css("figure img"));
    assert_eq!(figures.len(), 2);
    for figure in &figures {
        let loaded = "function() { return this.complete && this.naturalWidth > 0; }";
        assert_eq!(page.on(figure, loaded, serde_json::Value::Null), true);
    }
    save(format!("output-{width}.png"), &page.screenshot_of(&result));
}

#[test]
fn introduction_source_examples_and_native_output_at_320x740() {
    introduction_source_examples_and_native_output(320, 740);
}

#[test]
fn introduction_source_examples_and_native_output_at_390x844() {
    introduction_source_examples_and_native_output(390, 844);
}

#[test]
fn introduction_source_examples_and_native_output_at_768x1024() {
    introduction_source_examples_and_native_output(768, 1024);
}

#[test]
fn introduction_source_examples_and_native_output_at_1440x900() {
    introduction_source_examples_and_native_output(1440, 900);
}
