"""Tests for the release helpers: the updater's latest.json and the website update."""
import datetime
import json
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SCRIPTS))
import release_files  # noqa: E402

REPO = "MitsuriKan255/tokenkiln"


class ReleaseFilesTest(unittest.TestCase):
    def setUp(self):
        self.dir = pathlib.Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)

    def fake_release(self, version):
        for key, f in release_files.assets(version).items():
            (self.dir / f).write_bytes(f"{key} build".encode())
            if key in release_files.SIGNED:
                (self.dir / (f + ".sig")).write_text(f"sig-of-{key}\n")
        (self.dir / "notes.md").write_text("### Added\n\n- Something new.\n")

    def test_every_updater_target_points_at_a_signed_file(self):
        self.fake_release("9.8.7")
        now = datetime.datetime(2026, 12, 11, 10, 0, tzinfo=datetime.timezone.utc)
        data = release_files.latest_json(self.dir, "9.8.7", REPO, now)
        self.assertEqual(data["version"], "9.8.7")
        self.assertEqual(data["pub_date"], "2026-12-11T10:00:00Z")
        self.assertIn("Something new", data["notes"])
        expected = {
            "darwin-aarch64", "darwin-x86_64", "windows-x86_64",
            "linux-x86_64", "linux-x86_64-deb", "linux-aarch64", "linux-aarch64-deb",
        }
        self.assertEqual(set(data["platforms"]), expected)
        for target, entry in data["platforms"].items():
            self.assertTrue(entry["url"].startswith(f"https://github.com/{REPO}/releases/download/v9.8.7/Tokenkiln_9.8.7_"), target)
            self.assertTrue(entry["signature"].startswith("sig-of-"), target)
            self.assertNotIn("\n", entry["signature"])
        # a .deb install must update with the .deb and an AppImage with the AppImage
        self.assertTrue(data["platforms"]["linux-x86_64-deb"]["url"].endswith("_amd64.deb"))
        self.assertTrue(data["platforms"]["linux-x86_64"]["url"].endswith("_amd64.AppImage"))
        self.assertTrue(data["platforms"]["linux-aarch64-deb"]["url"].endswith("_arm64.deb"))
        self.assertEqual(data["platforms"]["darwin-x86_64"], data["platforms"]["darwin-aarch64"])

    def test_missing_signature_fails(self):
        self.fake_release("1.0.0")
        (self.dir / (release_files.assets("1.0.0")["win"] + ".sig")).unlink()
        with self.assertRaises(FileNotFoundError):
            release_files.latest_json(self.dir, "1.0.0", REPO)

    def test_command_line_writes_latest_json(self):
        self.fake_release("2.0.0")
        subprocess.run([sys.executable, str(SCRIPTS / "release_files.py"), "latest", str(self.dir), "2.0.0", REPO], check=True)
        self.assertEqual(json.loads((self.dir / "latest.json").read_text())["version"], "2.0.0")

    def test_website_points_at_every_download(self):
        self.fake_release("9.8.7")
        page = self.dir / "index.html"
        shutil.copy(SCRIPTS.parent / "website" / "index.html", page)
        subprocess.run([sys.executable, str(SCRIPTS / "update-website.py"), "9.8.7", str(self.dir), str(page)],
                       check=True, capture_output=True)
        html = page.read_text()
        for key, f in release_files.assets("9.8.7").items():
            if key == "mac-update":
                continue
            self.assertIn(f"/releases/download/v9.8.7/{f}", html, f"no link to the {key} file")
        self.assertNotRegex(html, r"/releases/download/v(?!9\.8\.7/)")
        self.assertNotIn("0" * 64, html, "a checksum was left as a placeholder")


if __name__ == "__main__":
    unittest.main()
