"""Check the static Pages artifact using its project-relative URLs."""

from html.parser import HTMLParser
import json
from pathlib import Path
from textwrap import dedent
from functools import lru_cache
import unittest
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "target" / "pages"


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.samples = {}
        self.source = None
        self.links = []
        self.framework = None
        self.framework_links = []
        self.in_switch = False
        self.in_contents = False
        self.contents_links = []
        self.ids = set()
        self.feed(path.read_text())

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "html":
            self.framework = attrs.get("data-framework")
        if tag == "nav":
            self.in_contents = attrs.get("id") == "contents"
        if tag == "a" and self.in_contents:
            self.contents_links.append(attrs["href"])
        if tag == "div" and attrs.get("class") == "framework-switch":
            self.in_switch = True
        if tag == "a" and self.in_switch:
            self.framework_links.append((attrs["href"], attrs.get("aria-current")))
        if tag == "code" and "data-source" in attrs:
            self.source = attrs["data-source"]
            self.samples.setdefault(self.source, []).append("")
        if "id" in attrs:
            self.ids.add(attrs["id"])
        for key in ("href", "src"):
            if key in attrs:
                self.links.append(attrs[key])
        if tag == "img" and not attrs.get("alt"):
            raise AssertionError("Screenshot needs alternative text")

    def handle_data(self, data):
        if self.source:
            self.samples[self.source][-1] += data

    def handle_endtag(self, tag):
        if tag == "nav":
            self.in_contents = False
        if tag == "div":
            self.in_switch = False
        if tag == "code":
            self.source = None


@lru_cache(maxsize=None)
def read_page(path):
    return Page(path.resolve())


class PagesTest(unittest.TestCase):
    def test_every_guide_lists_all_framework_components_in_its_navigation(self):
        for path in (SITE / "docs").rglob("*.html"):
            with self.subTest(guide=path.relative_to(SITE)):
                page = read_page(path)
                scope = "dioxus" if page.framework == "dioxus" else ""
                components = SITE / "docs" / scope / "components"
                links = {(path.parent / href).resolve() for href in page.contents_links}
                self.assertTrue(set(components.glob("*.html")) <= links)

    def test_framework_switches_preserve_each_topic(self):
        docs = SITE / "docs"
        for path in docs.rglob("*.html"):
            with self.subTest(path=path):
                page = read_page(path)
                self.assertEqual(len(page.framework_links), 2)
                for (href, selected), framework in zip(page.framework_links, ("tauri", "dioxus")):
                    target = (path.parent / href).resolve()
                    self.assertEqual(read_page(target).framework, framework)
                    self.assertEqual(selected, "page" if target == path else None)
                    if path.name in ("tauri.html", "dioxus.html"):
                        self.assertEqual(target.name, framework + ".html")
                    else:
                        self.assertEqual(target.name, path.name)

    def test_courier_art_downloads_match_the_widget_assets(self):
        catalog = ROOT / "examples/mobile/ios/Courier.xcassets"
        for name in ("RouteTransit", "RouteHandoff"):
            folder = catalog / f"{name}.imageset"
            metadata = json.loads((folder / "Contents.json").read_text())
            asset = metadata["images"][0]["filename"]
            self.assertTrue(metadata["properties"]["preserves-vector-representation"])
            self.assertEqual((SITE / "assets" / asset).read_bytes(), (folder / asset).read_bytes())

    def test_components_have_examples_in_both_frameworks(self):
        names = "vstack hstack zstack spacer divider text sf-symbol image path progress gauge timer-text button toggle link custom".split()
        for scope, language in (("", "tsx"), ("dioxus", "rust")):
            directory = SITE / "docs" / scope / "components"
            contents = read_page(directory / "index.html")
            for name in names:
                with self.subTest(scope=scope, component=name):
                    self.assertIn(f"{name}.html", contents.links)
                    page = (directory / f"{name}.html").read_text()
                    self.assertIn(f'class="language-{language}"', page)

    def test_published_calls_match_the_mobile_and_tauri_examples(self):
        collected = {}
        for file in SITE.rglob("*.html"):
            for path, samples in Page(file).samples.items():
                collected.setdefault(path, []).extend(samples)
        self.assertTrue({"examples/tauri/delivery.js", "examples/tauri/parcel-card.tsx",
                         "examples/mobile/src/main.rs"} <= set(collected))
        for path, samples in collected.items():
            source = (ROOT / path).read_text().splitlines()
            for sample in samples:
                snippet = dedent(sample.strip("\n"))
                for start in range(len(source)):
                    lines = source[start:start + len(snippet.splitlines())]
                    if dedent("\n".join(lines)) == snippet:
                        break
                else:
                    self.fail(f"Published code differs from {path}: {snippet}")

    def test_settings_catalog_is_linked_from_home_and_every_guide(self):
        home = Page(SITE / "index.html")
        self.assertIn("docs/features.html", home.links)
        catalog = Page(SITE / "docs/features.html")
        self.assertTrue({"sessions", "regions", "components", "node-options", "styles",
                         "native-options", "android-content", "setup"} <= catalog.ids)
        for guide in (SITE / "docs").rglob("*.html"):
            with self.subTest(guide=guide.name):
                self.assertTrue(any(link.endswith("features.html") for link in read_page(guide).links))

    def test_navigation_under_the_repository_base_path(self):
        for name in ("introduction", "installation", "first-activity", "tauri",
                     "dioxus", "ios", "android", "layouts", "api"):
            self.assertTrue((SITE / "docs" / f"{name}.html").is_file(), name)
        for file in SITE.rglob("*.html"):
            for href in Page(file).links:
                with self.subTest(file=file, href=href):
                    url = urlsplit(href)
                    if url.scheme:
                        self.assertEqual(url.scheme, "https")
                        continue
                    self.assertFalse(url.path.startswith("/"))
                    target = file.parent / unquote(url.path) if url.path else file
                    self.assertTrue(target.is_file())
                    if url.fragment:
                        self.assertIn(url.fragment, read_page(target.resolve()).ids)


if __name__ == "__main__":
    unittest.main()
