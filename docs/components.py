"""Public layout nodes and minimal examples for each Rumia binding."""

from dataclasses import dataclass
from html import escape


@dataclass(frozen=True)
class Component:
    name: str
    slug: str
    summary: str
    options: str
    tsx: str
    rust: str


GROUPS = {
    "Layout": (
        Component("VStack", "vstack", "Stack children vertically.", "1–12 children. Spacing 0–64. Align leading, center or trailing.",
                  '<VStack spacing={8}><Text>Parcel</Text><Progress bind="done" /></VStack>',
                  'vstack([text("Parcel"), progress("done")]).spacing(8.0)'),
        Component("HStack", "hstack", "Place children in a row.", "1–12 children. Spacing 0–64. Align top, center, bottom or first text baseline.",
                  '<HStack spacing={6}><SFSymbol name="shippingbox" /><Text>Parcel</Text></HStack>',
                  'hstack([symbol("shippingbox"), text("Parcel")]).spacing(6.0)'),
        Component("ZStack", "zstack", "Layer children from back to front.", "1–12 children. Align to the center, an edge or a corner.",
                  '<ZStack><SFSymbol name="circle" /><Text>1</Text></ZStack>',
                  'zstack([symbol("circle"), text("1")])'),
        Component("Spacer", "spacer", "Fill unused space in a stack.", "Optional minimum length, 0–256 points.",
                  '<Spacer minLength={8} />', 'spacer().min_length(8.0)'),
        Component("Divider", "divider", "Draw a separator between items.", "Place inside a stack. Android omits separators.",
                  '<Divider />', 'divider()'),
    ),
    "Text and graphics": (
        Component("Text", "text", "Display a label or a live value.", "Use literal text (up to 200 characters) or bind a value key. Android uses the first two visible texts as title and status.",
                  '<Text bind="status" />', 'text(Bound::key("status"))'),
        Component("SFSymbol", "sf-symbol", "Draw an SF Symbol on iOS.", "Choose monochrome, hierarchical, palette or multicolor rendering. Bind a fraction from 0–1 for variable symbols.",
                  '<SFSymbol name="shippingbox.fill" rendering="monochrome" />',
                  'symbol("shippingbox.fill").rendering(SymbolRendering::Monochrome)'),
        Component("Image", "image", "Display an asset or a prepared PNG.", "Choose an extension asset or file name. Resizable images support fit and fill. Android can use a file image as the large icon.",
                  '<Image asset="parcel" resizable contentMode="fit" />',
                  'image(ImageSource::asset("parcel")).resizable().content_mode(ContentMode::Fit)'),
        Component("Path", "path", "Draw a vector in a bounding box.", "Supply path data and box dimensions. Omit stroke to fill the path, or set a line width from 0.5–16 points.",
                  '<Path d="M2 8L6 12L14 3" box={[16, 16]} stroke={2} />',
                  'path("M2 8L6 12L14 3", [16.0, 16.0]).stroke(2.0)'),
        Component("Custom", "custom", "Render a registered SwiftUI view.", "Register the view name in the iOS host and widget extension. Props accept literals and bound values.",
                  '<Custom name="ParcelBadge" />', 'custom("ParcelBadge")'),
    ),
    "Status": (
        Component("Progress", "progress", "Show completion as a bar or ring.", "Bind a fraction from 0–1. Choose linear or circular. Android uses the first visible progress node.",
                  '<Progress bind="done" kind="linear" />', 'progress("done").kind(IndicatorKind::Linear)'),
        Component("Gauge", "gauge", "Show a numeric value within a range on iOS.", "Minimum defaults to 0, maximum to 1. Choose a linear or circular gauge.",
                  '<Gauge bind="speed" min={0} max={120} kind="circular" />',
                  'gauge("speed").range(0.0, 120.0).kind(IndicatorKind::Circular)'),
        Component("TimerText", "timer-text", "Display elapsed or remaining time.", "Bind start and end timestamps in Unix milliseconds. End must follow start. Countdown is the default.",
                  '<TimerText start="depart" end="arrive" countsDown={false} />',
                  'timer("depart", "arrive").counts_up()'),
    ),
    "Actions": (
        Component("Button", "button", "Send an action ID to the host app.", "Supply one label node. Handle the action in the host. Android supports up to three notification actions.",
                  '<Button actionId="confirm"><Text>Confirm</Text></Button>',
                  'button("confirm", text("Confirm"))'),
        Component("Toggle", "toggle", "Request a change to a boolean value.", "Supply an action ID, a boolean binding and a label. Update the activity with the requested state.",
                  '<Toggle actionId="mute" bind="muted"><Text>Mute</Text></Toggle>',
                  'toggle("mute", "muted", text("Mute"))'),
        Component("Link", "link", "Open a URL when the label is tapped.", "Supply one label and a literal or bound URL. Register the URL scheme in the app.",
                  '<Link url="parcel://tracking/42"><Text>Track parcel</Text></Link>',
                  'link("parcel://tracking/42", text("Track parcel"))'),
    ),
}
NODES = {node.slug: node for group in GROUPS.values() for node in group}


def overview(framework):
    source = "@1eedaegon/rumia/jsx" if framework == "tauri" else "rumia::layout"
    groups = []
    for title, nodes in GROUPS.items():
        links = "".join(f'<li><a href="components/{node.slug}.html">{node.name}</a> — {node.summary}</li>'
                        for node in nodes)
        groups.append(f"<h2>{title}</h2><ul>{links}</ul>")
    return f"<p>Import layout nodes from <code>{source}</code>.</p>" + "".join(groups)


def reference(node, framework):
    if framework == "tauri":
        imports = [n.name for n in NODES.values() if f"<{n.name} " in node.tsx or f"<{n.name}>" in node.tsx]
        snippet = ('/** @jsxImportSource @1eedaegon/rumia/jsx */\n'
                   + "import { " + ", ".join(imports) + " } from '@1eedaegon/rumia/jsx';\n\n"
                   + "const node = " + node.tsx + ";")
        language = "tsx"
    else:
        snippet = f'use rumia::layout::*;\n\nlet node = {node.rust};'
        language = "rust"
    asset_guide = '<p><a href="layouts.html#route-map">Use SVG assets in a card</a></p>' if node.name == "Image" else ""
    return (f'<p class="deck">{node.summary}</p><pre><code class="language-{language}">{escape(snippet)}</code></pre>'
            f'<p>{node.options}</p>{asset_guide}<p><a href="features.html#node-options">Shared node settings</a></p>')
