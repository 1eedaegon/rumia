"""Render the GitHub Pages site with code from the runnable examples."""
from html import escape
from pathlib import Path
import re
import shutil
from textwrap import dedent

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"
OUT = ROOT / "target/pages"
SOURCE = "https://github.com/1eedaegon/rumia/blob/main/"
GROUPS = {
    "Getting started": [("introduction", "Introduction"), ("features", "Features & settings"),
                        ("installation", "Installation"),
                        ("first-activity", "First activity")],
    "Frameworks": [("tauri", "Tauri"), ("dioxus", "Dioxus")],
    "Platforms": [("ios", "iOS"), ("android", "Android")],
    "Build with Rumia": [("layouts", "Custom layouts"), ("api", "API reference")],
}
PAGES = [page for group in GROUPS.values() for page in group]


def example(match):
    path, *markers = [item.strip() for item in match[1].split("|")]
    lines = (ROOT / path).read_text().splitlines()
    if markers:
        start = next(i for i, line in enumerate(lines) if markers[0] in line)
        lines = lines[start:]
    if len(markers) > 1:
        end = next(i for i, line in enumerate(lines[1:], 1) if markers[1] in line)
        lines = lines[:end]
    code = escape(dedent("\n".join(lines)).strip("\n"), quote=False)
    return (f'<div class="listing"><div class="filebar"><span>{escape(path)}</span>'
            f'<a href="{SOURCE}{path}">Source ↗</a></div>'
            f'<pre tabindex="0"><code data-source="{path}">{code}</code></pre></div>')


def navigation(current):
    groups = []
    for group, pages in GROUPS.items():
        links = []
        for slug, title in pages:
            state = ' aria-current="page"' if slug == current else ''
            links.append(f'<a href="{slug}.html"{state}>{escape(title)}</a>')
        groups.append(f'<div><strong>{group}</strong>{"".join(links)}</div>')
    return '<nav id="contents" aria-label="Documentation">' + "".join(groups) + '</nav>'


def render(text):
    return re.sub(r'<!-- example (.+?) -->', example, text)


def main():
    shutil.copytree(SITE, OUT, dirs_exist_ok=True)
    (OUT / "index.html").write_text(render((SITE / "index.html").read_text()))
    directory = OUT / "docs"
    directory.mkdir(exist_ok=True)
    template = (ROOT / "docs/template.html").read_text()
    for i, (slug, title) in enumerate(PAGES):
        body = (ROOT / f"docs/pages/{slug}.html").read_text()
        group = next(name for name, pages in GROUPS.items() if (slug, title) in pages)
        links = []
        for j, direction in ((i - 1, 'Previous'), (i + 1, 'Next')):
            if 0 <= j < len(PAGES):
                dest, label = PAGES[j]
                links.append(f'<a href="{dest}.html">{direction} · {escape(label)}</a>')
        tokens = dict(features_current=' aria-current="page"' if slug == "features" else "", title=escape(title), group=group, contents=navigation(slug),
                      body=render(body), pagination="".join(links))
        (directory / f"{slug}.html").write_text(template.format_map(tokens))


if __name__ == "__main__":
    main()
