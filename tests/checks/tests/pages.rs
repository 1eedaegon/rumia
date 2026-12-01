//! Check the static Pages artifact using its project-relative URLs.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use scraper::{ElementRef, Html, Selector};

static ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
    fs::canonicalize(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).expect("repository root")
});
static SITE: LazyLock<PathBuf> = LazyLock::new(|| ROOT.join("target/pages"));
static PAGES: LazyLock<HashMap<PathBuf, Page>> = LazyLock::new(|| {
    let read = |path: PathBuf| (path.clone(), Page::read(&path));
    html_files(&SITE).into_iter().map(read).collect()
});

struct Page {
    samples: HashMap<String, Vec<String>>,
    links: Vec<String>,
    framework: Option<String>,
    framework_links: Vec<(String, Option<String>)>,
    contents_links: Vec<String>,
    ids: HashSet<String>,
    /// Where `<html data-dioxus>` sends a reader who chose Dioxus.
    dioxus: Option<String>,
    /// The framework each switch link stores, from its `data-framework`.
    choices: Vec<Option<String>>,
    /// Scripts in `<head>` that run before anything renders.
    blocking_scripts: Vec<String>,
}

impl Page {
    fn read(path: &Path) -> Self {
        let html = Html::parse_document(&read_text(path));
        let select = |css: &str| {
            let selector = Selector::parse(css).expect("valid selector");
            html.select(&selector).collect::<Vec<_>>()
        };
        let attribute = |node: &ElementRef, name: &str| node.attr(name).map(str::to_owned);
        let href = |link: &ElementRef| attribute(link, "href").expect("link has a target");
        assert!(
            select(r#"img:not([alt]), img[alt=""]"#).is_empty(),
            "Screenshot needs alternative text in {}",
            path.display()
        );
        let mut samples = HashMap::<String, Vec<String>>::new();
        for code in select("code[data-source]") {
            let source = attribute(&code, "data-source").expect("selected by it");
            samples
                .entry(source)
                .or_default()
                .push(code.text().collect());
        }
        let switch = select(r#"div[class="framework-switch"] a"#);
        let blocking = select(r#"head script[src]:not([defer]):not([async]):not([type="module"])"#);
        let root = select("html");
        let current = |link: &ElementRef| (href(link), attribute(link, "aria-current"));
        let targets = |node: &ElementRef| [attribute(node, "href"), attribute(node, "src")];
        Page {
            samples,
            links: select("[href], [src]")
                .iter()
                .flat_map(targets)
                .flatten()
                .collect(),
            framework: root
                .first()
                .and_then(|root| attribute(root, "data-framework")),
            dioxus: root.first().and_then(|root| attribute(root, "data-dioxus")),
            choices: switch
                .iter()
                .map(|link| attribute(link, "data-framework"))
                .collect(),
            blocking_scripts: blocking
                .iter()
                .filter_map(|script| attribute(script, "src"))
                .collect(),
            framework_links: switch.iter().map(current).collect(),
            contents_links: select("nav#contents a").iter().map(href).collect(),
            ids: select("[id]")
                .iter()
                .filter_map(|node| attribute(node, "id"))
                .collect(),
        }
    }
}

fn read_text(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

/// Every HTML file below `folder`, like `rglob("*.html")`.
fn html_files(folder: &Path) -> Vec<PathBuf> {
    let entries = fs::read_dir(folder).unwrap_or_else(|error| {
        panic!(
            "{}: {error}; run python3 docs/build.py first",
            folder.display()
        )
    });
    let mut files = Vec::new();
    for entry in entries {
        let path = entry.expect("readable folder entry").path();
        if path.is_dir() {
            files.extend(html_files(&path));
        } else if path
            .extension()
            .is_some_and(|extension| extension == "html")
        {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn read_page(path: &Path) -> &'static Page {
    let missing = || panic!("{} is not a published page", path.display());
    PAGES.get(path).unwrap_or_else(missing)
}

/// The file a relative link in `file` points at, with `..` folded away.
fn resolve(file: &Path, href: &str) -> PathBuf {
    let mut target = PathBuf::new();
    for part in file
        .parent()
        .expect("page in a folder")
        .join(href)
        .components()
    {
        match part {
            Component::ParentDir => drop(target.pop()),
            Component::CurDir => {}
            part => target.push(part),
        }
    }
    target
}

fn file_name(path: &Path) -> &str {
    path.file_name()
        .and_then(|name| name.to_str())
        .expect("UTF-8 file name")
}

/// `textwrap.dedent`: blank out whitespace-only lines, then drop the indent the rest share.
fn dedent(text: &str) -> String {
    fn indent(line: &str) -> &str {
        &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
    }
    fn shared<'a>(a: &'a str, b: &str) -> &'a str {
        &a[..a.bytes().zip(b.bytes()).take_while(|(a, b)| a == b).count()]
    }
    let blank = |line: &str| line.trim_matches([' ', '\t']).is_empty();
    let lines: Vec<&str> = text
        .split('\n')
        .map(|line| if blank(line) { "" } else { line })
        .collect();
    let indents = lines
        .iter()
        .filter(|line| !line.is_empty())
        .map(|line| indent(line));
    let margin = indents.reduce(shared).unwrap_or("");
    let cut = |line: &&str| line.strip_prefix(margin).unwrap_or(line).to_owned();
    lines.iter().map(cut).collect::<Vec<_>>().join("\n")
}

/// `urllib.parse.unquote` for the path of a link.
fn unquote(path: &str) -> String {
    let bytes = path.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escape = bytes.get(at + 1..at + 3).filter(|_| bytes[at] == b'%');
        let hex = escape.filter(|pair| pair.iter().all(u8::is_ascii_hexdigit));
        let byte = hex.and_then(|pair| u8::from_str_radix(str::from_utf8(pair).ok()?, 16).ok());
        decoded.push(byte.unwrap_or(bytes[at]));
        at += if byte.is_some() { 3 } else { 1 };
    }
    String::from_utf8_lossy(&decoded).into_owned()
}

/// The scheme of an absolute link, as `urlsplit` reads it.
fn scheme(address: &str) -> Option<&str> {
    let (scheme, _) = address.split_once(':')?;
    let valid = scheme.starts_with(|first: char| first.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
    valid.then_some(scheme)
}

#[test]
fn every_guide_lists_all_framework_components_in_its_navigation() {
    let docs = SITE.join("docs");
    for path in html_files(&docs) {
        let page = read_page(&path);
        let dioxus = page.framework.as_deref() == Some("dioxus");
        let components = docs.join(if dioxus {
            "dioxus/components"
        } else {
            "components"
        });
        let links: HashSet<PathBuf> = page
            .contents_links
            .iter()
            .map(|href| resolve(&path, href))
            .collect();
        for component in html_files(&components) {
            let (guide, missing) = (path.display(), component.display());
            assert!(
                links.contains(&component),
                "{guide} does not list {missing}"
            );
        }
    }
}

#[test]
fn framework_switches_preserve_each_topic() {
    for path in html_files(&SITE.join("docs")) {
        let at = path.display();
        let links = &read_page(&path).framework_links;
        assert_eq!(links.len(), 2, "{at}");
        for ((href, selected), framework) in links.iter().zip(["tauri", "dioxus"]) {
            let target = resolve(&path, href);
            assert_eq!(
                read_page(&target).framework.as_deref(),
                Some(framework),
                "{at}"
            );
            assert_eq!(
                selected.as_deref(),
                (target == path).then_some("page"),
                "{at}"
            );
            if ["tauri.html", "dioxus.html"].contains(&file_name(&path)) {
                assert_eq!(file_name(&target), format!("{framework}.html"), "{at}");
            } else {
                assert_eq!(file_name(&target), file_name(&path), "{at}");
            }
        }
    }
}

#[test]
fn default_pages_name_the_dioxus_edition_a_stored_choice_leads_to() {
    let docs = SITE.join("docs");
    for path in html_files(&docs) {
        let page = read_page(&path);
        // Dioxus URLs and the Tauri guide name their framework, so they send nobody away.
        let named = page.framework.as_deref() == Some("dioxus") || path == docs.join("tauri.html");
        let edition = (!named).then(|| resolve(&path, &page.framework_links[1].0));
        let target = page.dioxus.as_deref().map(|href| resolve(&path, href));
        assert_eq!(target, edition, "{}", path.display());
    }
    assert_eq!(read_page(&SITE.join("index.html")).dioxus, None);
}

#[test]
fn every_guide_runs_the_framework_script_before_it_renders() {
    for path in html_files(&SITE.join("docs")) {
        let scripts = &read_page(&path).blocking_scripts;
        let scripts: Vec<PathBuf> = scripts.iter().map(|src| resolve(&path, src)).collect();
        assert_eq!(scripts, [SITE.join("framework.js")], "{}", path.display());
    }
}

#[test]
fn framework_switch_links_name_the_framework_they_store() {
    for path in html_files(&SITE.join("docs")) {
        let choices = &read_page(&path).choices;
        let choices: Vec<Option<&str>> = choices.iter().map(Option::as_deref).collect();
        assert_eq!(
            choices,
            [Some("tauri"), Some("dioxus")],
            "{}",
            path.display()
        );
    }
}

#[test]
fn courier_art_downloads_match_the_widget_assets() {
    let catalog = ROOT.join("examples/mobile/ios/Courier.xcassets");
    for name in ["RouteTransit", "RouteHandoff"] {
        let folder = catalog.join(format!("{name}.imageset"));
        let metadata: serde_json::Value =
            serde_json::from_str(&read_text(&folder.join("Contents.json")))
                .expect("asset metadata");
        let asset = metadata["images"][0]["filename"]
            .as_str()
            .expect("asset file name");
        assert_eq!(
            metadata["properties"]["preserves-vector-representation"], true,
            "{name}"
        );
        let published = fs::read(SITE.join("assets").join(asset)).expect("published asset");
        assert!(
            published == fs::read(folder.join(asset)).expect("widget asset"),
            "{asset} differs"
        );
    }
}

#[test]
fn components_have_examples_in_both_frameworks() {
    let names = "vstack hstack zstack spacer divider text sf-symbol image path progress gauge \
                 timer-text button toggle link custom";
    for (scope, language) in [
        ("docs/components", "tsx"),
        ("docs/dioxus/components", "rust"),
    ] {
        let directory = SITE.join(scope);
        let contents = read_page(&directory.join("index.html"));
        for name in names.split_whitespace() {
            assert!(
                contents.links.contains(&format!("{name}.html")),
                "{scope}/{name}"
            );
            let page = read_text(&directory.join(format!("{name}.html")));
            assert!(
                page.contains(&format!(r#"class="language-{language}""#)),
                "{scope}/{name}"
            );
        }
    }
}

#[test]
fn published_calls_match_the_mobile_and_tauri_examples() {
    let mut collected = HashMap::<&str, Vec<&str>>::new();
    for page in PAGES.values() {
        for (path, samples) in &page.samples {
            collected
                .entry(path)
                .or_default()
                .extend(samples.iter().map(String::as_str));
        }
    }
    for path in [
        "examples/tauri/delivery.js",
        "examples/tauri/parcel-card.tsx",
        "examples/mobile/src/main.rs",
    ] {
        assert!(collected.contains_key(path), "{path} is not published");
    }
    for (path, samples) in collected {
        let text = read_text(&ROOT.join(path));
        let source: Vec<&str> = text.lines().collect();
        for sample in samples {
            let snippet = dedent(sample.trim_matches('\n'));
            let length = snippet.lines().count();
            let matches = |start: usize| {
                let end = source.len().min(start + length);
                dedent(&source[start..end].join("\n")) == snippet
            };
            assert!(
                (0..source.len()).any(matches),
                "Published code differs from {path}: {snippet}"
            );
        }
    }
}

#[test]
fn settings_catalog_is_linked_from_home_and_every_guide() {
    let home = read_page(&SITE.join("index.html"));
    assert!(home.links.iter().any(|link| link == "docs/features.html"));
    let catalog = read_page(&SITE.join("docs/features.html"));
    for id in [
        "sessions",
        "regions",
        "components",
        "node-options",
        "styles",
        "native-options",
        "android-content",
        "setup",
    ] {
        assert!(catalog.ids.contains(id), "features.html lacks #{id}");
    }
    for guide in html_files(&SITE.join("docs")) {
        let links = &read_page(&guide).links;
        assert!(
            links.iter().any(|link| link.ends_with("features.html")),
            "{}",
            guide.display()
        );
    }
}

#[test]
fn navigation_under_the_repository_base_path() {
    for name in [
        "introduction",
        "installation",
        "first-activity",
        "tauri",
        "dioxus",
        "ios",
        "android",
        "layouts",
        "api",
    ] {
        assert!(SITE.join(format!("docs/{name}.html")).is_file(), "{name}");
    }
    for (file, page) in PAGES.iter() {
        for href in &page.links {
            let context = format!("{href} in {}", file.display());
            let (address, fragment) = href.split_once('#').unwrap_or((href, ""));
            if let Some(scheme) = scheme(address) {
                assert!(scheme.eq_ignore_ascii_case("https"), "{context}");
                continue;
            }
            let path = unquote(address.split_once('?').map_or(address, |(path, _)| path));
            assert!(!path.starts_with('/'), "{context}");
            let target = if path.is_empty() {
                file.clone()
            } else {
                resolve(file, &path)
            };
            assert!(target.is_file(), "{context}");
            if !fragment.is_empty() {
                assert!(read_page(&target).ids.contains(fragment), "{context}");
            }
        }
    }
}
