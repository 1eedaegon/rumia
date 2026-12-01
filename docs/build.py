"""Render both framework editions as static GitHub Pages documents."""
from html import escape
from pathlib import Path
from posixpath import relpath
import re
import shutil
from textwrap import dedent
from urllib.parse import urlsplit

import components

ROOT = Path(__file__).resolve().parents[1]
SITE = ROOT / "site"
OUT = ROOT / "target/pages"
SOURCE = "https://github.com/1eedaegon/rumia/blob/main/"
FRAMEWORKS = {"tauri": "Tauri", "dioxus": "Dioxus"}
GROUPS = {
    "Getting started": [("introduction", "Introduction"), ("installation", "Installation"), ("first-activity", "First activity")],
    "Guides": [("usage", "App integration"), ("layouts", "Custom layouts"), ("ios", "iOS"), ("android", "Android")],
    "Components": [("components/index", "Overview"), *((f"components/{n.slug}", n.name) for n in components.NODES.values())],
    "Reference": [("features", "Features & settings"), ("api", "Session API")],
}
PAGES = [(slug, title, group) for group, entries in GROUPS.items() for slug, title in entries]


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


def route(framework, slug):
    if slug == "usage":
        return Path("docs") / f"{framework}.html"  # Existing guide URLs.
    folder = Path("docs") if framework == "tauri" else Path("docs/dioxus")
    return folder / f"{slug}.html"


def page_link(current, framework, slug, label, active=False, attrs=''):
    href = relpath(route(framework, slug), current.parent)
    state = ' aria-current="page"' if active else ''
    return f'<a href="{href}"{attrs}{state}>{escape(label)}</a>'


def navigation(current, framework, slug):
    groups = []
    for group, entries in GROUPS.items():
        links = "".join(page_link(current, framework, key, label, key == slug) for key, label in entries)
        groups.append(f'<div><strong>{group}</strong>{links}</div>')
    return '<nav id="contents" aria-label="Documentation">' + "".join(groups) + '</nav>'


def body_source(framework, slug):
    if slug == "components/index":
        return components.overview(framework)
    if slug.startswith("components/"):
        return components.reference(components.NODES[slug.split("/")[1]], framework)
    name = framework if slug == "usage" else slug
    source = (ROOT / f"docs/pages/{name}.html").read_text()
    return re.sub(r"<!-- (tauri|dioxus) -->(.*?)<!-- /\1 -->",
                  lambda m: m[2] if m[1] == framework else "", source, flags=re.S)


def render_body(source, current, framework):
    def resolve(match):
        attr, value = match.groups()
        url = urlsplit(value)
        if url.scheme or not url.path:
            return match[0]
        if url.path.startswith("../assets/"):
            dest = Path("docs") / url.path
        else:
            dest = route(framework, url.path.removesuffix(".html"))
        href = relpath(dest, current.parent)
        return f'{attr}="{href}' + (f'#{url.fragment}' if url.fragment else '') + '"'
    body = re.sub(r'(href|src)="([^"]+)"', resolve, source)
    return re.sub(r'<!-- example (.+?) -->', example, body)


def write_page(template, framework, index):
    slug, title, group = PAGES[index]
    current = route(framework, slug)
    switch = "".join(
        page_link(current, key, slug, name, key == framework, f' data-framework="{key}"')
        for key, name in FRAMEWORKS.items()
    )
    # site/framework.js sends a reader who chose Dioxus from a default (Tauri) URL to this edition.
    # A URL that names its framework stays: every Dioxus page, and the Tauri usage guide.
    default = framework == "tauri" and slug != "usage"
    dioxus = f' data-dioxus="{relpath(route("dioxus", slug), current.parent)}"' if default else ''
    header = "".join(page_link(current, framework, key, label, key == slug) for key, label in (
        ("introduction", "Docs"), ("components/index", "Components"), ("features", "Features")))
    pagination = []
    for i, rel, name, text in ((index - 1, "prev", "Previous", "< {}"), (index + 1, "next", "Next", "{} >")):
        if 0 <= i < len(PAGES):
            key, label, _ = PAGES[i]
            attrs = f' rel="{rel}" aria-label="{name}: {escape(label)}"'
            pagination.append(page_link(current, framework, key, text.format(label), attrs=attrs))
    output = OUT / current
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(template.format(
        framework=framework, framework_name=FRAMEWORKS[framework], dioxus=dioxus, switch=switch, header=header,
        root=relpath(".", current.parent), title=escape(title), group=group,
        contents=navigation(current, framework, slug), body=render_body(body_source(framework, slug), current, framework),
        pagination="".join(pagination),
    ))


def main():
    shutil.copytree(SITE, OUT, dirs_exist_ok=True)
    catalog = ROOT / "examples/mobile/ios/Courier.xcassets"
    for asset in catalog.glob("*.imageset/*.svg"):
        shutil.copyfile(asset, OUT / "assets" / asset.name)
    (OUT / "index.html").write_text(re.sub(r'<!-- example (.+?) -->', example, (SITE / "index.html").read_text()))
    template = (ROOT / "docs/template.html").read_text()
    for framework in FRAMEWORKS:
        for index in range(len(PAGES)):
            write_page(template, framework, index)


if __name__ == "__main__":
    main()
