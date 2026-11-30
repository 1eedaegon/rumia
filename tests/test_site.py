"""Check the static Pages artifact using its project-relative URLs."""

from html.parser import HTMLParser
from pathlib import Path
import unittest
from urllib.parse import unquote, urlsplit

SITE = Path(__file__).resolve().parents[1] / "site"


class Page(HTMLParser):
    def __init__(self, path):
        super().__init__()
        self.preview_states = {}
        self.links = []
        self.ids = set()
        self.feed(path.read_text())

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "input" and attrs.get("name") == "parcel-stage":
            self.preview_states[attrs["value"]] = "checked" in attrs
        if "id" in attrs:
            self.ids.add(attrs["id"])
        for key in ("href", "src"):
            if key in attrs:
                self.links.append(attrs[key])
        if tag == "img" and not attrs.get("alt"):
            raise AssertionError("Screenshot needs alternative text")


class PagesTest(unittest.TestCase):
    def test_preview_has_the_three_parcel_lifecycle_states(self):
        page = Page(SITE / "index.html")
        self.assertEqual(page.preview_states, {"start": True, "update": False, "end": False})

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
