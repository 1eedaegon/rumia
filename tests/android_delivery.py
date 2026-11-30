"""Drive a fresh install of the delivery demo on the selected Android emulator."""

import os
import re
import subprocess
import time
import xml.etree.ElementTree as ET

PACKAGE = "dev.rumia.delivery"
SERIAL = os.environ.get("ANDROID_SERIAL", "emulator-5554")


def adb(*args):
    return subprocess.check_output(["adb", "-s", SERIAL, *args], text=True, timeout=60)


def find_label(label, timeout=60):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            output = adb("shell", "uiautomator", "dump", "/data/local/tmp/rumia-ui.xml")
        except subprocess.CalledProcessError as error:
            if error.returncode != 137:
                raise
            time.sleep(0.5)
            continue
        if "dumped to" not in output:
            time.sleep(0.5)
            continue
        tree = ET.fromstring(adb("shell", "cat", "/data/local/tmp/rumia-ui.xml"))
        for node in tree.iter("node"):
            if label in (node.get("text"), node.get("content-desc")):
                return node
        time.sleep(0.3)
    raise AssertionError(f"Timed out waiting for {label!r} on {SERIAL}")


def tap(label):
    node = find_label(label)
    left, top, right, bottom = map(int, re.findall(r"\d+", node.attrib["bounds"]))
    adb("shell", "input", "tap", str((left + right) // 2), str((top + bottom) // 2))


def main():
    adb("shell", "am", "start", "-n", f"{PACKAGE}/dev.dioxus.main.MainActivity")
    # When the notification prompt appears on a new install, verify its user path.
    if int(adb("shell", "getprop", "ro.build.version.sdk")) >= 33:
        grants = adb("shell", "dumpsys", "package", PACKAGE)
        if "android.permission.POST_NOTIFICATIONS: granted=true" not in grants:
            tap("Allow")
    run_delivery()
    tap("Use custom layout")
    run_delivery()


def run_delivery():
    tap("Start delivery")
    find_label("Mark delivered")
    assert PACKAGE in adb("shell", "cmd", "notification", "list")
    tap("Mark delivered")
    tap("End activity")
    find_label("Ended")
    assert PACKAGE not in adb("shell", "cmd", "notification", "list")


if __name__ == "__main__":
    main()
