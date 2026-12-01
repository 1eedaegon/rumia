//! Drive an installed Chrome or Chromium over the DevTools protocol.

use std::collections::VecDeque;
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};
use std::{env, fs, io, process, thread};

use base64::Engine;
use serde_json::{Value, json};
use tungstenite::{Message, WebSocket};

/// How long one action may wait for the page.
const ACTION_TIMEOUT: Duration = Duration::from_millis(3500);
/// How long the browser may take to start, or to answer one command.
const BROWSER_TIMEOUT: Duration = Duration::from_secs(30);
const TICK: Duration = Duration::from_millis(50);

const NAMES: [&str; 5] = [
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "chrome",
];
const APPS: [&str; 3] = [
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    "/Applications/Chromium.app/Contents/MacOS/Chromium",
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
];
const FLAGS: [&str; 14] = [
    "--headless=new",
    "--remote-debugging-port=0",
    "--no-first-run",
    "--no-default-browser-check",
    "--no-sandbox",
    "--hide-scrollbars",
    "--mute-audio",
    "--use-mock-keychain",
    "--password-store=basic",
    "--force-color-profile=srgb",
    "--disable-back-forward-cache",
    "--disable-background-timer-throttling",
    "--disable-backgrounding-occluded-windows",
    "--disable-renderer-backgrounding",
];

const CSS: &str = "function(selector) { return [...this.querySelectorAll(selector)]; }";
/// The smallest elements whose whole text is `text`.
const TEXT: &str = r"function(text) {
  const read = node => node.textContent.replace(/\s+/g, ' ').trim();
  const smallest = node =>
    read(node) === text && ![...node.children].some(child => read(child) === text);
  return [...this.querySelectorAll('*')].filter(smallest);
}";
const VISIBLE: &str = "function() {
  const box = this.getBoundingClientRect();
  const shown = this.checkVisibility() && getComputedStyle(this).visibility === 'visible';
  return shown && box.width > 0 && box.height > 0;
}";
/// The middle of the element, when a click there reaches it.
const CLICK_POINT: &str = "function() {
  const box = this.getClientRects()[0];
  if (!box) return null;
  const x = box.x + box.width / 2, y = box.y + box.height / 2;
  const hit = document.elementFromPoint(x, y);
  return hit && this.contains(hit) ? [x, y] : null;
}";
const BOUNDS: &str = "function() {
  const box = this.getBoundingClientRect();
  return [box.x, box.y, box.width, box.height];
}";
/// The element's box in document pixels, and whether the viewport shows all of it.
const CLIP: &str = "function() {
  const box = this.getBoundingClientRect();
  const left = Math.floor(box.left), top = Math.floor(box.top);
  const right = Math.ceil(box.right), bottom = Math.ceil(box.bottom);
  const clip = { x: left + scrollX, y: top + scrollY, width: right - left, height: bottom - top };
  const fits = left >= 0 && top >= 0 && right <= innerWidth && bottom <= innerHeight;
  return { clip: { ...clip, scale: 1 }, fits };
}";

/// How a role's accessible name must read.
#[derive(Clone, Debug)]
pub enum Name {
    Any,
    Is(&'static str),
    /// Contains the text, ignoring case.
    Has(&'static str),
    StartsWith(&'static str),
}

impl Name {
    fn matches(&self, name: &str) -> bool {
        match self {
            Name::Any => true,
            Name::Is(text) => name == *text,
            Name::Has(text) => name.to_lowercase().contains(&text.to_lowercase()),
            Name::StartsWith(text) => name.starts_with(text),
        }
    }
}

#[derive(Clone, Debug)]
enum Step {
    Css(String),
    Role(&'static str, Name),
    Text(String),
}

/// A path to elements: each step searches inside the matches of the one before.
#[derive(Clone, Debug)]
pub struct Locator(Vec<Step>);

pub fn css(selector: &str) -> Locator {
    Locator(Vec::new()).css(selector)
}

/// Elements that Chrome's accessibility tree exposes with this ARIA role.
pub fn role(role: &'static str, name: Name) -> Locator {
    Locator(Vec::new()).role(role, name)
}

impl Locator {
    pub fn css(&self, selector: &str) -> Self {
        self.then(Step::Css(selector.to_owned()))
    }

    pub fn role(&self, role: &'static str, name: Name) -> Self {
        self.then(Step::Role(role, name))
    }

    pub fn text(&self, text: &str) -> Self {
        self.then(Step::Text(text.to_owned()))
    }

    fn then(&self, step: Step) -> Self {
        Locator(self.0.iter().cloned().chain([step]).collect())
    }
}

/// An element of the current document, by its DevTools object id.
pub struct Element(String);

pub struct Bounds {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// The browser process and its throwaway profile, both removed on drop.
struct Browser {
    process: Child,
    profile: PathBuf,
}

impl Drop for Browser {
    fn drop(&mut self) {
        // The process may already be gone, and its helpers may still hold profile files.
        let _ = self.process.kill();
        let _ = self.process.wait();
        let _ = fs::remove_dir_all(&self.profile);
    }
}

/// One tab in its own browser, so each test starts without history or storage.
pub struct Page {
    socket: WebSocket<TcpStream>,
    session: Option<String>,
    sent: u64,
    events: VecDeque<Value>,
    _browser: Browser,
}

/// `CHROME_BIN`, or the first installed browser under its usual names and places.
fn executable() -> PathBuf {
    if let Some(path) = env::var_os("CHROME_BIN").filter(|path| !path.is_empty()) {
        return path.into();
    }
    let path = env::var_os("PATH").unwrap_or_default();
    let folders: Vec<PathBuf> = env::split_paths(&path).collect();
    let named = folders
        .iter()
        .flat_map(|folder| NAMES.map(|name| folder.join(name)));
    let found = named
        .chain(APPS.map(PathBuf::from))
        .find(|path| path.is_file());
    found.expect("no Chrome or Chromium found: set CHROME_BIN to its executable")
}

fn poll<T>(limit: Duration, what: &str, mut probe: impl FnMut() -> Option<T>) -> T {
    let deadline = Instant::now() + limit;
    loop {
        if let Some(found) = probe() {
            return found;
        }
        assert!(Instant::now() < deadline, "timed out waiting for {what}");
        thread::sleep(TICK);
    }
}

fn string(value: &Value) -> String {
    let text = value
        .as_str()
        .unwrap_or_else(|| panic!("expected a string, got {value}"));
    text.to_owned()
}

impl Page {
    pub fn open(width: u32, height: u32) -> Self {
        static OPENED: AtomicU32 = AtomicU32::new(0);
        let opened = OPENED.fetch_add(1, Ordering::Relaxed);
        let profile = format!("chrome-{}-{opened}", process::id());
        let profile = Path::new(env!("CARGO_TARGET_TMPDIR")).join(profile);
        fs::create_dir_all(&profile).expect("browser profile folder");
        let mut command = Command::new(executable());
        command
            .args(FLAGS)
            .arg(format!("--user-data-dir={}", profile.display()));
        command.stdout(Stdio::null()).stderr(Stdio::null());
        let process = command.spawn().expect("Chrome starts");
        let mut browser = Browser { process, profile };
        let (port, path) = poll(BROWSER_TIMEOUT, "Chrome to open its DevTools port", || {
            let exited = browser.process.try_wait().expect("Chrome process state");
            assert!(exited.is_none(), "Chrome exited at launch: {exited:?}");
            let file = fs::read_to_string(browser.profile.join("DevToolsActivePort")).ok()?;
            let mut lines = file.lines().map(str::to_owned);
            Some((lines.next()?.parse::<u16>().ok()?, lines.next()?))
        });
        let stream = TcpStream::connect(("127.0.0.1", port)).expect("DevTools port accepts");
        let (socket, _) = tungstenite::client(format!("ws://127.0.0.1:{port}{path}"), stream)
            .unwrap_or_else(|error| panic!("DevTools handshake: {error}"));
        let timed = socket.get_ref().set_read_timeout(Some(TICK));
        timed.expect("socket read timeout");
        let events = VecDeque::new();
        let mut page = Page {
            socket,
            session: None,
            sent: 0,
            events,
            _browser: browser,
        };
        let target = page.command("Target.createTarget", json!({ "url": "about:blank" }));
        let attach = json!({ "targetId": target["targetId"], "flatten": true });
        let attached = page.command("Target.attachToTarget", attach);
        page.session = Some(string(&attached["sessionId"]));
        let metrics = json!({
            "width": width, "height": height, "deviceScaleFactor": 1, "mobile": false,
        });
        let motion = json!({ "name": "prefers-reduced-motion", "value": "reduce" });
        for (method, params) in [
            ("Page.enable", json!({})),
            ("Emulation.setDeviceMetricsOverride", metrics),
            (
                "Emulation.setEmulatedMedia",
                json!({ "features": [motion] }),
            ),
            (
                "Emulation.setFocusEmulationEnabled",
                json!({ "enabled": true }),
            ),
        ] {
            page.command(method, params);
        }
        page
    }

    /// Sends one protocol command and returns its result.
    pub fn command(&mut self, method: &str, params: Value) -> Value {
        let reply = self.send(method, params);
        reply.unwrap_or_else(|error| panic!("{method}: {error}"))
    }

    fn send(&mut self, method: &str, params: Value) -> Result<Value, String> {
        self.sent += 1;
        let mut message = json!({ "id": self.sent, "method": method, "params": params });
        if let Some(session) = &self.session {
            message["sessionId"] = json!(session);
        }
        let sent = self.socket.send(Message::text(message.to_string()));
        sent.unwrap_or_else(|error| panic!("DevTools connection: {error}"));
        let deadline = Instant::now() + BROWSER_TIMEOUT;
        loop {
            let reply = self.receive(deadline);
            let reply = reply.unwrap_or_else(|| panic!("Chrome did not answer {method}"));
            if reply["id"] != self.sent {
                self.events.push_back(reply);
            } else if let Some(error) = reply.get("error") {
                return Err(error["message"].to_string());
            } else {
                return Ok(reply["result"].clone());
            }
        }
    }

    fn receive(&mut self, deadline: Instant) -> Option<Value> {
        loop {
            match self.socket.read() {
                Ok(Message::Text(message)) => {
                    let message = serde_json::from_str(message.as_str());
                    return Some(message.expect("DevTools sends JSON"));
                }
                Ok(_) => {}
                Err(tungstenite::Error::Io(error))
                    if [io::ErrorKind::WouldBlock, io::ErrorKind::TimedOut]
                        .contains(&error.kind()) =>
                {
                    if Instant::now() >= deadline {
                        return None;
                    }
                }
                Err(error) => panic!("DevTools connection: {error}"),
            }
        }
    }

    fn event(&mut self, wanted: impl Fn(&Value) -> bool) -> Value {
        let deadline = Instant::now() + ACTION_TIMEOUT;
        loop {
            while let Some(event) = self.events.pop_front() {
                if wanted(&event) {
                    return event;
                }
            }
            let event = self.receive(deadline);
            self.events
                .push_back(event.expect("timed out waiting for the page to navigate"));
        }
    }

    fn wait<T>(&mut self, what: &str, mut probe: impl FnMut(&mut Self) -> Option<T>) -> T {
        poll(ACTION_TIMEOUT, what, || probe(self))
    }

    /// Runs `start`, then waits until the page it leads to has loaded, or the fragment changed.
    pub fn navigate(&mut self, start: impl FnOnce(&mut Self)) {
        self.events.clear();
        start(self);
        let is = |event: &Value, method: &str| event["method"] == method;
        let document = |event: &Value| {
            is(event, "Page.frameNavigated") && event["params"]["frame"]["parentId"].is_null()
        };
        let moved =
            self.event(|event| document(event) || is(event, "Page.navigatedWithinDocument"));
        if document(&moved) {
            self.event(|event| is(event, "Page.loadEventFired"));
        }
    }

    pub fn goto(&mut self, url: &str) {
        self.navigate(|page| {
            let reply = page.command("Page.navigate", json!({ "url": url }));
            assert!(reply.get("errorText").is_none(), "{url}: {reply}");
        });
    }

    pub fn reload(&mut self) {
        self.navigate(|page| drop(page.command("Page.reload", json!({}))));
    }

    pub fn go_back(&mut self) {
        let history = self.command("Page.getNavigationHistory", json!({}));
        let current = history["currentIndex"].as_u64().expect("history position") as usize;
        let previous = current.checked_sub(1).expect("a page to go back to");
        let entry = json!({ "entryId": history["entries"][previous]["id"] });
        self.navigate(|page| drop(page.command("Page.navigateToHistoryEntry", entry)));
    }

    /// Evaluates an expression in the page, awaiting a promise.
    pub fn eval(&mut self, expression: &str) -> Value {
        let params = json!({
            "expression": expression, "awaitPromise": true, "returnByValue": true,
        });
        let reply = self.command("Runtime.evaluate", params);
        assert!(
            reply.get("exceptionDetails").is_none(),
            "{expression}: {reply}"
        );
        reply["result"]["value"].clone()
    }

    /// Waits until the expression holds, also while a redirect swaps the document.
    pub fn wait_for(&mut self, expression: &str) {
        self.wait(expression, |page| {
            let params = json!({ "expression": expression, "returnByValue": true });
            let reply = page.send("Runtime.evaluate", params).ok()?;
            (reply["result"]["value"] == true).then_some(())
        });
    }

    /// Calls a JavaScript function with the element as `this`.
    pub fn on(&mut self, element: &Element, function: &str, argument: Value) -> Value {
        let params = json!({
            "objectId": element.0, "functionDeclaration": function,
            "arguments": [{ "value": argument }], "returnByValue": true, "awaitPromise": true,
        });
        let reply = self.command("Runtime.callFunctionOn", params);
        assert!(
            reply.get("exceptionDetails").is_none(),
            "{function}: {reply}"
        );
        reply["result"]["value"].clone()
    }

    /// The elements in the array that `function` returns for `scope`.
    fn list(&mut self, scope: &Element, function: &str, argument: &str) -> Vec<Element> {
        let call = json!({
            "objectId": scope.0, "functionDeclaration": function,
            "arguments": [{ "value": argument }],
        });
        let array = self.command("Runtime.callFunctionOn", call);
        let own = json!({ "objectId": array["result"]["objectId"], "ownProperties": true });
        let properties = self.command("Runtime.getProperties", own);
        let items = properties["result"].as_array().into_iter().flatten();
        let indexed = items.filter(|item| string(&item["name"]).parse::<usize>().is_ok());
        indexed
            .map(|item| Element(string(&item["value"]["objectId"])))
            .collect()
    }

    fn with_role(&mut self, scope: &Element, role: &str, name: &Name) -> Vec<Element> {
        let scope = json!({ "objectId": scope.0 });
        let own = self.command("DOM.describeNode", scope.clone())["node"]["backendNodeId"].clone();
        // Chrome reports an `img` as `image`, older versions as `img`.
        let roles = if role == "img" {
            vec!["image", "img"]
        } else {
            vec![role]
        };
        let mut found = Vec::new();
        for role in roles {
            let query = json!({ "objectId": scope["objectId"], "role": role });
            let reply = self.command("Accessibility.queryAXTree", query);
            for node in reply["nodes"].as_array().into_iter().flatten() {
                let id = &node["backendDOMNodeId"];
                let label = node["name"]["value"].as_str().unwrap_or_default();
                if node["ignored"] == true || *id == own || !name.matches(label) {
                    continue;
                }
                let resolved = self.command("DOM.resolveNode", json!({ "backendNodeId": id }));
                found.push(Element(string(&resolved["object"]["objectId"])));
            }
        }
        found
    }

    /// Every element the locator matches now.
    pub fn all(&mut self, locator: &Locator) -> Vec<Element> {
        let root = json!({ "expression": "document.documentElement" });
        let root = self.command("Runtime.evaluate", root);
        let mut found = vec![Element(string(&root["result"]["objectId"]))];
        for step in &locator.0 {
            let mut inside = Vec::new();
            for scope in &found {
                inside.extend(match step {
                    Step::Css(selector) => self.list(scope, CSS, selector),
                    Step::Text(text) => self.list(scope, TEXT, text),
                    Step::Role(role, name) => self.with_role(scope, role, name),
                });
            }
            found = inside;
        }
        found
    }

    pub fn count(&mut self, locator: &Locator) -> usize {
        self.all(locator).len()
    }

    fn only(&mut self, locator: &Locator) -> Option<Element> {
        let mut found = self.all(locator);
        assert!(
            found.len() < 2,
            "{locator:?} matches {} elements",
            found.len()
        );
        found.pop()
    }

    /// The single element the locator matches, waiting for it to appear.
    fn one(&mut self, locator: &Locator) -> Element {
        self.wait(&format!("{locator:?}"), |page| page.only(locator))
    }

    pub fn is_visible(&mut self, locator: &Locator) -> bool {
        let found = self.only(locator);
        found.is_some_and(|element| self.on(&element, VISIBLE, Value::Null) == true)
    }

    /// The single element the locator matches, once it is visible.
    fn visible(&mut self, locator: &Locator) -> Element {
        let element = self.one(locator);
        self.wait(&format!("{locator:?} to be visible"), |page| {
            (page.on(&element, VISIBLE, Value::Null) == true).then_some(())
        });
        element
    }

    pub fn wait_visible(&mut self, locator: &Locator) {
        self.visible(locator);
    }

    fn in_view(&mut self, locator: &Locator) -> Element {
        let element = self.visible(locator);
        self.command(
            "DOM.scrollIntoViewIfNeeded",
            json!({ "objectId": element.0 }),
        );
        element
    }

    pub fn inner_text(&mut self, locator: &Locator) -> String {
        let element = self.one(locator);
        string(&self.on(
            &element,
            "function() { return this.innerText; }",
            Value::Null,
        ))
    }

    pub fn attribute(&mut self, locator: &Locator, name: &str) -> Option<String> {
        let element = self.one(locator);
        let read = "function(name) { return this.getAttribute(name); }";
        self.on(&element, read, json!(name))
            .as_str()
            .map(str::to_owned)
    }

    pub fn bounds(&mut self, locator: &Locator) -> Bounds {
        let element = self.one(locator);
        let edges = self.on(&element, BOUNDS, Value::Null);
        let [x, y, width, height] = [0, 1, 2, 3].map(|edge| edges[edge].as_f64().expect("a box"));
        Bounds {
            x,
            y,
            width,
            height,
        }
    }

    pub fn focus(&mut self, locator: &Locator) {
        let element = self.one(locator);
        self.on(&element, "function() { this.focus(); }", Value::Null);
    }

    /// Clicks the middle of the element with the mouse, once nothing covers it.
    pub fn click(&mut self, locator: &Locator) {
        let element = self.in_view(locator);
        let point = self.wait(&format!("{locator:?} to take a click"), |page| {
            Some(page.on(&element, CLICK_POINT, Value::Null)).filter(|point| !point.is_null())
        });
        let (x, y) = (&point[0], &point[1]);
        self.command(
            "Input.dispatchMouseEvent",
            json!({ "type": "mouseMoved", "x": x, "y": y }),
        );
        for kind in ["mousePressed", "mouseReleased"] {
            let event = json!({ "type": kind, "x": x, "y": y, "button": "left", "clickCount": 1 });
            self.command("Input.dispatchMouseEvent", event);
        }
    }

    /// Clicks a link and waits for where it leads.
    pub fn follow(&mut self, locator: &Locator) {
        self.navigate(|page| page.click(locator));
    }

    pub fn press(&mut self, key: &str) {
        let (code, text) = match key {
            "Tab" => (9, ""),
            "Enter" => (13, "\r"),
            _ => panic!("no key code for {key}"),
        };
        let down = if text.is_empty() {
            "rawKeyDown"
        } else {
            "keyDown"
        };
        for (kind, text) in [(down, text), ("keyUp", "")] {
            let event = json!({
                "type": kind, "key": key, "code": key, "windowsVirtualKeyCode": code, "text": text,
            });
            self.command("Input.dispatchKeyEvent", event);
        }
    }

    fn capture(&mut self, params: Value) -> Vec<u8> {
        let reply = self.command("Page.captureScreenshot", params);
        let data = reply["data"].as_str().expect("screenshot data");
        let png = base64::engine::general_purpose::STANDARD.decode(data);
        png.expect("base64 screenshot")
    }

    /// A PNG of the viewport.
    pub fn screenshot(&mut self) -> Vec<u8> {
        self.capture(json!({ "format": "png" }))
    }

    /// A PNG of one element.
    pub fn screenshot_of(&mut self, locator: &Locator) -> Vec<u8> {
        let element = self.in_view(locator);
        let shot = self.on(&element, CLIP, Value::Null);
        let beyond = shot["fits"] == false;
        self.capture(
            json!({ "format": "png", "clip": shot["clip"], "captureBeyondViewport": beyond }),
        )
    }
}
