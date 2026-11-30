import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from contextlib import chdir
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "tools"))
from npm_release import prepare


class ReleaseTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.env = dict(os.environ, GIT_CONFIG_GLOBAL=os.devnull, GIT_CONFIG_NOSYSTEM="1",
                        GIT_AUTHOR_NAME="Test", GIT_COMMITTER_NAME="Test",
                        GIT_AUTHOR_EMAIL="test@example.org", GIT_COMMITTER_EMAIL="test@example.org")
        self.git("init", "-q")
        self.write("package.json", {"name": "@1eedaegon/rumia", "version": "0.1.0"})
        self.lock = "examples/tauri/package-lock.json"
        self.write(self.lock, {"packages": {"node_modules/@1eedaegon/rumia": {"version": "0.1.0"}},
                               "dependencies": {"@1eedaegon/rumia": {"version": "0.1.0"}}})
        self.git("add", ".")
        self.commit("feat: add Rumia")

    def write(self, name, data):
        path = self.root / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(data, indent=2) + "\n")

    def git(self, *args):
        subprocess.run(["git", *args], cwd=self.root, env=self.env, check=True,
                       stdout=subprocess.DEVNULL)

    def commit(self, *messages):
        self.git("commit", "--allow-empty", *[arg for msg in messages for arg in ("-m", msg)])

    def plan(self):
        with chdir(self.root), patch.dict(os.environ, self.env):
            return prepare()

    def test_initial_release_uses_manifest_and_tagged_head_can_be_retried(self):
        self.assertEqual(self.plan(), "v0.1.0")
        self.git("tag", "v0.1.0")
        self.assertEqual(self.plan(), "v0.1.0")

    def test_no_bump_for_ci_or_tests(self):
        self.git("tag", "v0.1.0")
        self.commit("ci: check browsers")
        self.commit("test: cover installation")
        self.assertEqual(self.plan(), "")

    def test_doc_fix_and_prerelease_tag(self):
        self.git("tag", "v0.1.0")
        self.commit("docs(install): explain setup")
        self.git("tag", "v0.2.0-rc.1")
        self.assertEqual(self.plan(), "v0.1.1")

    def test_highest_bump_updates_manifest_and_both_locked_versions(self):
        self.git("tag", "v0.1.0")
        self.commit("feat(tauri): add state")
        self.commit("fix: handle dismissal")
        self.assertEqual(self.plan(), "v0.2.0")
        self.assertEqual(json.loads((self.root / "package.json").read_text())["version"], "0.2.0")
        lock = json.loads((self.root / self.lock).read_text())
        self.assertEqual(lock["packages"]["node_modules/@1eedaegon/rumia"]["version"], "0.2.0")
        self.assertEqual(lock["dependencies"]["@1eedaegon/rumia"]["version"], "0.2.0")

    def test_breaking_marker_and_trailer(self):
        self.git("tag", "v0.1.0")
        self.commit("feat(api)!: change contract")
        self.assertEqual(self.plan(), "v1.0.0")
        self.git("reset", "--hard", "v0.1.0")
        self.commit("fix(api): change contract", "BREAKING CHANGE: renamed fields")
        self.assertEqual(self.plan(), "v1.0.0")

    def test_manifest_tag_disagreement_stops_release(self):
        self.git("tag", "v0.9.0")
        with self.assertRaisesRegex(SystemExit, "stable tag"):
            self.plan()


if __name__ == "__main__":
    unittest.main()
