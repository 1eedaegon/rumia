"""Check the static Pages artifact using its project-relative URLs."""

from html.parser import HTMLParser
from pathlib import Path
from textwrap import dedent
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
        self.ids = set()
        self.feed(path.read_text())

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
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
        if tag == "code":
            self.source = None


class PagesTest(unittest.TestCase):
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
        for guide in (SITE / "docs").glob("*.html"):
            with self.subTest(guide=guide.name):
                self.assertIn("features.html", Page(guide).links)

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
                        self.assertIn(url.fragment, Page(target).ids)


if __name__ == "__main__":
    unittest.main()
