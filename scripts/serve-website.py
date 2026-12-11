#!/usr/bin/env python3
"""Serve website/ locally the way Cloudflare Pages will: same headers from _headers, clean URLs, 404 page.

    python3 scripts/serve-website.py [port]     # default 8000, http://127.0.0.1:8000
"""
import http.server
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent / "website"


def load_rules(text):
    """Parse a Cloudflare Pages _headers file into [(path pattern, {header: value})]."""
    rules = []
    for line in text.splitlines():
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if line[0].isspace():
            key, value = line.strip().split(":", 1)
            rules[-1][1][key.strip()] = value.strip()
        else:
            rules.append((line.strip(), {}))
    return rules


RULES = load_rules((ROOT / "_headers").read_text())


def headers_for(path):
    out = {}
    for source, headers in RULES:
        # these _headers patterns only use a trailing *, which matches anything
        pattern = "^" + re.escape(source).replace(r"\*", ".*") + "$"
        if re.match(pattern, path):
            out.update(headers)
    # Cloudflare Pages' default for static files when _headers sets nothing
    out.setdefault("Cache-Control", "public, max-age=0, must-revalidate")
    # Local preview runs on plain http, so the browser must not be told to upgrade or pin https.
    out.pop("Strict-Transport-Security", None)
    if "Content-Security-Policy" in out:
        out["Content-Security-Policy"] = out["Content-Security-Policy"].replace("; upgrade-insecure-requests", "")
    return out


class Handler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *a, **kw):
        super().__init__(*a, directory=str(ROOT), **kw)

    def translate_path(self, path):
        clean = path.split("?", 1)[0].split("#", 1)[0]
        if clean == "/_headers":  # config file, never served by Pages
            return str(ROOT / "_missing_")
        if clean != "/" and not pathlib.PurePosixPath(clean).suffix:
            candidate = ROOT / (clean.lstrip("/") + ".html")
            if candidate.is_file():
                return str(candidate)
        return super().translate_path(path)

    def send_error(self, code, message=None, explain=None):
        if code == 404 and (ROOT / "404.html").is_file():
            body = (ROOT / "404.html").read_bytes()
            self.send_response(404)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            return
        super().send_error(code, message, explain)

    def end_headers(self):
        for k, v in headers_for(self.path.split("?", 1)[0]).items():
            self.send_header(k, v)
        super().end_headers()

    def list_directory(self, path):
        self.send_error(404)


if __name__ == "__main__":
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8000
    print(f"Serving {ROOT} at http://127.0.0.1:{port}")
    http.server.ThreadingHTTPServer(("127.0.0.1", port), Handler).serve_forever()
