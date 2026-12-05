//! Drive a fresh install of the delivery demo on the selected Android emulator.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, thread};

const PACKAGE: &str = "dev.rumia.delivery";
const UI_DUMP: &str = "/data/local/tmp/rumia-ui.xml";
/// The longest one adb command may run, and the longest wait for a label.
const LIMIT: Duration = Duration::from_secs(60);
/// How many of the application's own log lines a failure's report ends with.
const CRASH_LINES: usize = 60;

struct Device {
    serial: String,
}

impl Device {
    /// Runs adb on this device and returns what it printed, or the exit code of a failure.
    fn adb(&self, arguments: &[&str]) -> Result<String, Option<i32>> {
        let mut command = Command::new("adb");
        command
            .args(["-s", &self.serial])
            .args(arguments)
            .stdout(Stdio::piped());
        let mut child = command.spawn().expect("adb is on PATH");
        let mut pipe = child.stdout.take().expect("piped output");
        let printed = thread::spawn(move || {
            let mut output = String::new();
            pipe.read_to_string(&mut output).map(|_| output)
        });
        let deadline = Instant::now() + LIMIT;
        let status = loop {
            if let Some(status) = child.try_wait().expect("adb process state") {
                break status;
            }
            if Instant::now() >= deadline {
                child.kill().expect("adb stops");
                panic!("adb {arguments:?} timed out after {LIMIT:?}");
            }
            thread::sleep(Duration::from_millis(20));
        };
        let output = printed
            .join()
            .expect("output reader")
            .expect("adb prints UTF-8");
        if status.success() {
            Ok(output)
        } else {
            Err(status.code())
        }
    }

    /// What the device logged of a crash and of the application's own words, for the report of a failure.
    fn crash_log(&self) -> String {
        let logged = |arguments: &[&str]| {
            let output = Command::new("adb")
                .args(["-s", &self.serial, "logcat", "-d"])
                .args(arguments)
                .output()
                .expect("adb is on PATH");
            String::from_utf8_lossy(&output.stdout).into_owned()
        };
        let said = logged(&["-t", "6000"]);
        let own = said
            .lines()
            .filter(|line| line.contains("panicked") || line.contains("RustStdoutStderr"));
        let own: Vec<&str> = own.collect();
        let last = own.len().saturating_sub(CRASH_LINES);
        format!(
            "{}\n{}",
            logged(&["-b", "crash", "-t", "120"]),
            own[last..].join("\n")
        )
    }

    fn shell(&self, arguments: &[&str]) -> String {
        let command = [&["shell"], arguments].concat();
        self.adb(&command)
            .unwrap_or_else(|code| panic!("adb {command:?} exited with {code:?}"))
    }

    /// Waits for a node with this text or description and returns its bounds.
    fn find_label(&self, label: &str) -> Option<String> {
        let deadline = Instant::now() + LIMIT;
        let mut shown = Vec::new();
        while Instant::now() < deadline {
            match self.adb(&["shell", "uiautomator", "dump", UI_DUMP]) {
                Ok(output) if output.contains("dumped to") => {}
                // Killed while the window was changing, or nothing dumped yet: ask again.
                Ok(_) | Err(Some(137)) => {
                    thread::sleep(Duration::from_millis(500));
                    continue;
                }
                Err(code) => panic!("uiautomator dump exited with {code:?}"),
            }
            let dump = self.shell(&["cat", UI_DUMP]);
            let tree = roxmltree::Document::parse(&dump).expect("UI dump is XML");
            let nodes = || tree.descendants().filter(|node| node.has_tag_name("node"));
            let labelled = |node: &roxmltree::Node| {
                [node.attribute("text"), node.attribute("content-desc")].contains(&Some(label))
            };
            if let Some(node) = nodes().find(labelled) {
                return node.attribute("bounds").map(str::to_owned);
            }
            // What the screen says, for the report of a label that never comes.
            shown = nodes()
                .filter_map(|node| node.attribute("text").filter(|text| !text.is_empty()))
                .map(str::to_owned)
                .collect();
            thread::sleep(Duration::from_millis(300));
        }
        panic!(
            "Timed out waiting for {label:?} on {}, which shows {shown:?}\n{}",
            self.serial,
            self.crash_log()
        );
    }

    fn tap(&self, label: &str) {
        let bounds = self.find_label(label).expect("node bounds");
        let digits = bounds
            .split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty());
        let edges: Vec<u32> = digits
            .map(|part| part.parse().expect("a pixel edge"))
            .collect();
        let [left, top, right, bottom] = edges[..] else {
            panic!("{label:?} has bounds {bounds}");
        };
        self.shell(&[
            "input",
            "tap",
            &((left + right) / 2).to_string(),
            &((top + bottom) / 2).to_string(),
        ]);
    }

    /// Waits until the system's notifications hold `text`, and returns them as the system prints them.
    fn find_notified(&self, text: &str) -> String {
        let deadline = Instant::now() + LIMIT;
        while Instant::now() < deadline {
            let shown = self.shell(&["dumpsys", "notification", "--noredact"]);
            if shown.contains(text) {
                return shown;
            }
            thread::sleep(Duration::from_millis(300));
        }
        panic!(
            "Timed out waiting for a notification with {text:?} on {}",
            self.serial
        );
    }

    fn run_delivery(&self, card: bool) {
        self.tap("Start delivery");
        self.find_label("Mark delivered");
        assert!(
            self.shell(&["cmd", "notification", "list"])
                .contains(PACKAGE)
        );
        self.tap("Mark delivered");
        if card {
            // The card shows another layout, with values of its own, in place of the one before.
            self.find_label("Show receipt");
            self.find_notified("Delivered 14:29");
            self.tap("Show receipt");
            self.find_label("End activity");
            let shown = self.find_notified("Signed 14:31");
            assert!(
                !shown.contains("Delivered 14:29"),
                "the receipt replaces the card"
            );
        }
        self.tap("End activity");
        self.find_label("Ended");
        assert!(
            !self
                .shell(&["cmd", "notification", "list"])
                .contains(PACKAGE)
        );
    }
}

fn main() {
    let serial = env::var("ANDROID_SERIAL").unwrap_or_else(|_| "emulator-5554".to_owned());
    let device = Device { serial };
    device.shell(&[
        "am",
        "start",
        "-n",
        &format!("{PACKAGE}/dev.dioxus.main.MainActivity"),
    ]);
    // When the notification prompt appears on a new install, verify its user path.
    let sdk = device.shell(&["getprop", "ro.build.version.sdk"]);
    if sdk.trim().parse::<u32>().expect("SDK level") >= 33 {
        let grants = device.shell(&["dumpsys", "package", PACKAGE]);
        if !grants.contains("android.permission.POST_NOTIFICATIONS: granted=true") {
            device.tap("Allow");
        }
    }
    device.run_delivery(false);
    device.tap("Use custom layout");
    device.run_delivery(true);
}
