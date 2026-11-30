"""Prepare the version files for the next stable npm tag and print its name."""

import json
import re
import subprocess
from pathlib import Path

STABLE = re.compile(r"v(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)")
SUBJECT = re.compile(r"^(\w+)(?:\([^()]+\))?(!)?:\s+\S")


def git(*args):
    return subprocess.check_output(["git", *args], text=True).strip()


def bump_level(message):
    subject = SUBJECT.match(message)
    if re.search(r"^BREAKING[ -]CHANGE:\s+\S", message, re.MULTILINE) or (subject and subject[2]):
        return 3
    if subject and subject[1] == "feat":
        return 2
    return int(bool(subject and subject[1] in {"fix", "perf", "docs", "revert", "refactor"}))


def update_files(manifest, version):
    lock_path = Path("examples/tauri/package-lock.json")
    lock = json.loads(lock_path.read_text())
    name = manifest["name"]
    for entry in (lock["packages"]["node_modules/" + name], lock["dependencies"][name]):
        entry["version"] = version
    # Keep inline export definitions compact when only the version changes.
    path = Path("package.json")
    source, count = re.subn(r'(?m)^(  "version": ")[^"]+(")', rf'\g<1>{version}\2', path.read_text())
    updated = {**manifest, "version": version}
    if count != 1 or json.loads(source) != updated:
        source = json.dumps(updated, indent=2, ensure_ascii=False) + "\n"
    path.write_text(source)
    lock_path.write_text(json.dumps(lock, indent=2, ensure_ascii=False) + "\n")


def prepare():
    manifest = json.loads(Path("package.json").read_text())
    current = "v" + manifest["version"]
    if not STABLE.fullmatch(current):
        raise SystemExit("Expected a stable npm version on main")
    tags = [m for tag in git("tag", "--merged", "HEAD").splitlines() if (m := STABLE.fullmatch(tag))]
    if not tags:
        return current
    previous = max(tags, key=lambda m: tuple(map(int, m.groups())))
    if previous[0] != current:
        raise SystemExit(f"Expected package.json to match latest stable tag {previous[0]}")
    history = git("log", "--format=%B%x00", current + "..HEAD")
    if not history:
        return current  # Retry a tag whose publish run failed to start or finish.
    level = max(bump_level(message.strip()) for message in history.split("\0"))
    if not level:
        return ""
    major, minor, patch = map(int, previous.groups())
    version = {3: f"{major + 1}.0.0", 2: f"{major}.{minor + 1}.0",
               1: f"{major}.{minor}.{patch + 1}"}[level]
    update_files(manifest, version)
    return "v" + version


if __name__ == "__main__":
    print(prepare())
