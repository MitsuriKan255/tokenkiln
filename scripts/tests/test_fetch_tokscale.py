"""Tests for the script that puts Tokscale inside the build. None of them touch the network."""
import base64
import hashlib
import io
import pathlib
import shutil
import sys
import tarfile
import tempfile
import unittest

SCRIPTS = pathlib.Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SCRIPTS))
import fetch_tokscale  # noqa: E402

# Every target the release and CI workflows build for
BUILT = [
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
    "x86_64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
]


def package(name, body):
    buf = io.BytesIO()
    with tarfile.open(fileobj=buf, mode="w:gz") as tar:
        info = tarfile.TarInfo(name)
        info.size = len(body)
        tar.addfile(info, io.BytesIO(body))
    return buf.getvalue()


def integrity(data):
    return "sha512-" + base64.b64encode(hashlib.sha512(data).digest()).decode()


class FetchTokscaleTest(unittest.TestCase):
    def setUp(self):
        self.dir = pathlib.Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, self.dir)
        self.saved = dict(fetch_tokscale.PACKAGES)
        self.addCleanup(fetch_tokscale.PACKAGES.update, self.saved)

    def test_every_built_target_has_a_pinned_package(self):
        for t in BUILT:
            pkg, pin = fetch_tokscale.PACKAGES[t]
            self.assertTrue(pkg.startswith("cli-"), t)
            self.assertTrue(pin.startswith("sha512-") and len(pin) == 95, t)

    def test_file_names_match_what_tauri_looks_for(self):
        self.assertEqual(fetch_tokscale.out_path("x86_64-pc-windows-msvc", self.dir).name,
                         "tokscale-x86_64-pc-windows-msvc.exe")
        self.assertEqual(fetch_tokscale.out_path("aarch64-apple-darwin", self.dir).name,
                         "tokscale-aarch64-apple-darwin")

    def test_a_package_with_another_hash_is_refused(self):
        data = package("package/bin/tokscale", b"real")
        fetch_tokscale.PACKAGES["x86_64-unknown-linux-gnu"] = ("cli-linux-x64-gnu", integrity(b"other"))
        with self.assertRaises(ValueError):
            fetch_tokscale.fetch("x86_64-unknown-linux-gnu", self.dir, get=lambda url: data)
        self.assertFalse(fetch_tokscale.out_path("x86_64-unknown-linux-gnu", self.dir).exists())

    def test_writes_the_program_and_skips_the_download_next_time(self):
        data = package("package/bin/tokscale.exe", b"windows program")
        fetch_tokscale.PACKAGES["x86_64-pc-windows-msvc"] = ("cli-win32-x64-msvc", integrity(data))
        urls = []
        get = lambda url: urls.append(url) or data  # noqa: E731
        path = fetch_tokscale.fetch("x86_64-pc-windows-msvc", self.dir, get=get)
        self.assertEqual(path.read_bytes(), b"windows program")
        self.assertEqual(urls, [f"https://registry.npmjs.org/@tokscale/cli-win32-x64-msvc/-/"
                                f"cli-win32-x64-msvc-{fetch_tokscale.VERSION}.tgz"])
        fetch_tokscale.fetch("x86_64-pc-windows-msvc", self.dir, get=get)
        self.assertEqual(len(urls), 1)

    def test_a_package_without_the_program_is_refused(self):
        data = package("package/README.md", b"no program here")
        fetch_tokscale.PACKAGES["aarch64-unknown-linux-gnu"] = ("cli-linux-arm64-gnu", integrity(data))
        with self.assertRaises(KeyError):
            fetch_tokscale.fetch("aarch64-unknown-linux-gnu", self.dir, get=lambda url: data)


if __name__ == "__main__":
    unittest.main()
