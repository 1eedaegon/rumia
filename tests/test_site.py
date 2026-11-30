"""Check the static Pages artifact using its project-relative URLs."""

from html.parser import HTMLParser
from pathlib import Path
from textwrap import dedent
import unittest
from urllib.parse import unquote, urlsplit

SITE = Path(__file__).resolve().parents[1] / "site"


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
        page = Page(SITE / "index.html")
        self.assertEqual(set(page.samples), {
            "examples/tauri/delivery.js",
            "examples/tauri/parcel-card.tsx",
            "examples/mobile/src/main.rs",
        })
        for path, samples in page.samples.items():
            source = (SITE.parent / path).read_text().splitlines()
            for sample in samples:
                snippet = dedent(sample.strip("\n"))
                for start in range(len(source)):
                    lines = source[start:start + len(snippet.splitlines())]
                    if dedent("\n".join(lines)) == snippet:
                        break
                else:
                    self.fail(f"Published code differs from {path}: {snippet}")

    def test_navigation_under_the_repository_base_path(self):
        home = SITE / "index.html"
        page = Page(home)
        self.assertTrue({"tauri", "dioxus", "support", "contribute"} <= page.ids)
        for href in page.links:
            with self.subTest(href=href):
                url = urlsplit(href)
                if url.scheme:
                    self.assertEqual(url.scheme, "https")
                    continue
                self.assertFalse(url.path.startswith("/"))
                target = SITE / unquote(url.path) if url.path else home
                self.assertTrue(target.is_file())
                if url.fragment:
                    self.assertIn(url.fragment, Page(target).ids)


if __name__ == "__main__":
    unittest.main()
