#!/usr/bin/env python3
"""Puts the Tokscale program inside the Tokenkiln build, so the app needs no Node.js.

    python3 scripts/fetch_tokscale.py                          # for this computer
    python3 scripts/fetch_tokscale.py <rust target>            # e.g. x86_64-pc-windows-msvc
    python3 scripts/fetch_tokscale.py universal-apple-darwin   # both Mac builds and the universal one

Tokscale publishes a ready-made program for each system on npm (@tokscale/cli-<system>).
This downloads the one for the target, checks it against the hash pinned below and writes
src-tauri/binaries/tokscale-<target>[.exe], where Tauri finds it and bundles it next to the app.
On Windows it also copies Microsoft's C++ runtime, which tokscale.exe needs, into that folder.
It also asks that program for today's model prices and keeps them in src-tauri/binaries/pricing/.
The app ships them, because it runs Tokscale offline and Tokscale only knows Claude's prices by heart:
without them a new computer would show GPT and Gemini work at $0. They are fetched again after a week.
Tauri needs these files to build at all, so run this before `cargo build`, `cargo test` or `tauri build`.

To move to a newer Tokscale, test it first, then change VERSION and every hash on purpose
(the hashes are each package's "dist.integrity" on registry.npmjs.org).
"""
import base64
import hashlib
import io
import os
import pathlib
import shutil
import subprocess
import sys
import tarfile
import tempfile
import time

VERSION = "4.25.0"

# Rust target -> (npm package under @tokscale, its sha512 integrity for VERSION)
PACKAGES = {
    "aarch64-apple-darwin": (
        "cli-darwin-arm64",
        "sha512-zcQ9XzjJaqAuVn+q5mmQm4cgRxAhhuQ0CE7d6jgAotExEtgQvObKp9oO+hn3keLJQWY6xiRZVTtx6l/Zh+71Bg==",
    ),
    "x86_64-apple-darwin": (
        "cli-darwin-x64",
        "sha512-0YLvo1BvUxIk5TzjsGLgIU7Ir4QcxKmmPXXtC8vsA4Zxd91f04T+eBD7cXC0fcX35cQjk30FNbDDO3PsNGmt6g==",
    ),
    "x86_64-pc-windows-msvc": (
        "cli-win32-x64-msvc",
        "sha512-085p0sgTXMcb7X80R0WHjvZf1fn6AJ1de8sRUhjq5dkuUQWkPmUm0hUJ4q1q+nnSdvjdx2tJl+bIw5QS2qZipw==",
    ),
    "x86_64-unknown-linux-gnu": (
        "cli-linux-x64-gnu",
        "sha512-PaZJY3JzWZxaKOofXiTSsy2iUp/C29B7U58LCxEiRSP2yMy+YWukbg3T5931JUcaJqhziO0zOrtFpujJr/68hA==",
    ),
    "aarch64-unknown-linux-gnu": (
        "cli-linux-arm64-gnu",
        "sha512-AcPaNKyZTKbNfRIvv36KVSQol3BRFODmhdJkPX9GIuQhIGwQR1/kEMz3mSsA+5H61Gcsn5n6cStuORZXycB3pw==",
    ),
}
UNIVERSAL = "universal-apple-darwin"
# Tokscale's price lists, as `tokscale pricing refresh` writes them into <config dir>/cache
PRICING = ("pricing-litellm.json", "pricing-models-dev.json", "pricing-openrouter.json")
PRICING_MAX_AGE = 7 * 24 * 3600
OUT = pathlib.Path(__file__).resolve().parent.parent / "src-tauri" / "binaries"


def host_target():
    out = subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout
    return next(line.split(": ", 1)[1].strip() for line in out.splitlines() if line.startswith("host: "))


def is_windows(target):
    return "windows" in target


def out_path(target, out=OUT):
    """Where Tauri looks for the program: binaries/tokscale-<target>, plus .exe on Windows."""
    return out / f"tokscale-{target}{'.exe' if is_windows(target) else ''}"


def check(data, integrity):
    """Stops unless the downloaded package is exactly the one pinned in PACKAGES."""
    got = "sha512-" + base64.b64encode(hashlib.sha512(data).digest()).decode()
    if got != integrity:
        raise ValueError(f"Hash mismatch: expected {integrity}, got {got}")


def extract(tgz, windows):
    """The program from an npm package (.tgz), read in memory so nothing else is unpacked."""
    name = "package/bin/tokscale" + (".exe" if windows else "")
    with tarfile.open(fileobj=io.BytesIO(tgz), mode="r:gz") as tar:
        f = tar.extractfile(name)
        if f is None:
            raise ValueError(f"{name} is not a file in the package")
        return f.read()


def download(url):
    # curl ships with macOS, Windows 10+ and the CI images, and uses the system's certificates
    # (python.org's Python on macOS has none until "Install Certificates" runs)
    args = ["curl", "-fsSL", "--retry", "3", "--max-time", "300", "-A", "tokenkiln-build", url]
    return subprocess.run(args, capture_output=True, check=True).stdout


def write(path, data, stamp):
    path.parent.mkdir(parents=True, exist_ok=True)
    tmp = path.with_name(path.name + ".tmp")
    tmp.write_bytes(data)
    tmp.chmod(0o755)
    tmp.replace(path)
    stamp_path(path).write_text(stamp)


def stamp_path(path):
    """Records which pinned package a program came from, so a version change fetches again."""
    return path.with_name(path.name + ".integrity")


def current(path, stamp):
    s = stamp_path(path)
    return path.is_file() and s.is_file() and s.read_text() == stamp


def fetch(target, out=OUT, get=download):
    if target not in PACKAGES:
        sys.exit(f"No Tokscale build for {target}. Known: {', '.join(sorted(PACKAGES))}, {UNIVERSAL}")
    pkg, integrity = PACKAGES[target]
    path = out_path(target, out)
    if current(path, integrity):
        print(f"Tokscale {VERSION} for {target} is already in place")
        return path
    url = f"https://registry.npmjs.org/@tokscale/{pkg}/-/{pkg}-{VERSION}.tgz"
    print(f"Downloading Tokscale {VERSION} for {target}…")
    tgz = get(url)
    check(tgz, integrity)
    write(path, extract(tgz, is_windows(target)), integrity)
    return path


def fetch_universal(out=OUT, get=download):
    """Tauri builds each Mac architecture on its own, then bundles the universal program."""
    parts = [fetch(t, out, get) for t in ("aarch64-apple-darwin", "x86_64-apple-darwin")]
    path = out_path(UNIVERSAL, out)
    stamp = "+".join(PACKAGES[t][1] for t in ("aarch64-apple-darwin", "x86_64-apple-darwin"))
    if current(path, stamp):
        print(f"Tokscale {VERSION} for {UNIVERSAL} is already in place")
        return path
    joined = path.with_name(path.name + ".lipo")
    subprocess.run(["lipo", "-create", "-output", str(joined), *map(str, parts)], check=True)
    write(path, joined.read_bytes(), stamp)
    joined.unlink()
    return path


def windows_runtime(out=OUT):
    """tokscale.exe needs Microsoft's C++ runtime (vcruntime140.dll), which a fresh Windows may lack.
    Tokenkiln installs a copy next to it, taken from the Windows machine that builds the release."""
    src = pathlib.Path(os.environ.get("SystemRoot", r"C:\Windows")) / "System32" / "vcruntime140.dll"
    dst = out / "vcruntime140.dll"
    shutil.copyfile(src, dst)
    print(f"Ready: {dst}")


def pricing_stamp(path):
    """When Tokscale fetched a price list: the "timestamp" that opens the file, or None."""
    try:
        with open(path, "rb") as f:
            head = f.read(64).decode("ascii", "replace")
    except OSError:
        return None
    prefix = '{"timestamp":'
    if not head.startswith(prefix):
        return None
    digits = head[len(prefix):].split(",", 1)[0]
    return int(digits) if digits.isdigit() else None


def fetch_pricing(program, out=OUT, run=subprocess.run, now=time.time):
    """Has Tokscale download its price lists into a throwaway folder and keeps them in out/pricing."""
    dest = out / "pricing"
    stamps = [pricing_stamp(dest / name) for name in PRICING]
    if all(s is not None and now() - s < PRICING_MAX_AGE for s in stamps):
        return dest
    with tempfile.TemporaryDirectory() as tmp:
        env = dict(os.environ, TOKSCALE_CONFIG_DIR=tmp)
        run([str(program), "pricing", "refresh", "--no-spinner"], env=env, check=True, stdout=subprocess.DEVNULL)
        dest.mkdir(parents=True, exist_ok=True)
        for name in PRICING:
            src = pathlib.Path(tmp) / "cache" / name
            if pricing_stamp(src) is None:
                sys.exit(f"Tokscale did not write {name}; the app would show GPT and Gemini work at $0")
            shutil.copyfile(src, dest / name)
    return dest


def main(argv):
    if len(argv) > 1 or (argv and argv[0].startswith("-")):
        sys.exit(__doc__)
    target = argv[0] if argv else host_target()
    path = fetch_universal() if target == UNIVERSAL else fetch(target)
    print(f"Ready: {path}")
    runs_here = target == host_target() or (target == UNIVERSAL and sys.platform == "darwin")
    if runs_here:
        print(f"Ready: {fetch_pricing(path)}")
    elif not (OUT / "pricing").is_dir():
        sys.exit("The model prices come from Tokscale itself: run this for your own computer first.")
    if is_windows(target):
        if sys.platform == "win32":
            windows_runtime()
        else:
            print("Note: a Windows build also needs binaries/vcruntime140.dll; run this on Windows.")


if __name__ == "__main__":
    main(sys.argv[1:])
