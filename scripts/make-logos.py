#!/usr/bin/env python3
"""Writes ui/logos.js: the official symbol of each agent, as one-colour SVG that the app tints.

The drawings come unchanged from two pinned packages: Lobe Icons (MIT) and Simple Icons (CC0).
An agent that neither has gets its initial in the app instead of an invented logo.
usage: python3 scripts/make-logos.py
"""
import concurrent.futures
import json
import pathlib
import re
import subprocess

LOBE = "https://unpkg.com/@lobehub/icons-static-svg@1.107.0/icons/{}.svg"
SIMPLE = "https://unpkg.com/simple-icons@16.41.0/icons/{}.svg"
OUT = pathlib.Path(__file__).resolve().parent.parent / "ui" / "logos.js"

# logo name -> the Tokscale agent ids that use it
LOBE_ICONS = {
    "claude": ["claude"],
    "codex": ["codex"],
    "opencode": ["opencode"],
    "geminicli": ["gemini"],
    "cursor": ["cursor"],
    "amp": ["amp"],
    "antigravity": ["antigravity", "antigravity-cli", "antigravity-extension"],
    "openclaw": ["openclaw"],
    "pi": ["pi"],
    "kimi": ["kimi"],
    "qwen": ["qwen"],
    "roocode": ["roocode"],
    "kilocode": ["kilocode", "kilo"],
    "hermesagent": ["hermes"],
    "githubcopilot": ["copilot"],
    "goose": ["goose"],
    "kiro": ["kiro"],
    "trae": ["trae"],
    "cline": ["cline"],
    "grok": ["grok"],
    "commandcode": ["commandcode"],
    "xiaomimimo": ["micode", "micode-desktop"],
    "junie": ["junie"],
    "zai": ["zcode"],
    "codebuddy": ["codebuddy"],
    "workbuddy": ["workbuddy"],
    "devin": ["devin-cli", "devin-desktop", "devin-cloud"],
    "cherrystudio": ["cherrystudio"],
    "deepseek": ["dsh"],
    "minimax": ["mcode"],
    "lmstudio": ["lmstudio"],
    "unsloth": ["unsloth"],
    "muse": ["muse"],
    "qoder": ["qoder"],
    "mistral": ["vibe"],
}
SIMPLE_ICONS = {"zedindustries": ["zed"], "warp": ["warp"]}


def drawing(svg):
    """What is inside the <svg>, without its title and clip paths (they only repeat the frame)."""
    if 'viewBox="0 0 24 24"' not in svg:
        raise ValueError("expected a 24 x 24 drawing")
    body = re.search(r"<svg[^>]*>(.*)</svg>", svg, re.S).group(1)
    body = re.sub(r"<title>.*?</title>|<defs>.*?</defs>", "", body, flags=re.S)
    body = re.sub(r"</?g[^>]*>", "", body)
    # only plain shapes may reach the page
    if set(re.findall(r"<(\w+)", body)) != {"path"} or re.search(r"\bon\w+=|href|url\(", body):
        raise ValueError("unexpected content in the drawing")
    return body.replace("></path>", "/>").strip()


def fetch(url):
    # curl instead of urllib: python.org's Python on macOS has no certificates of its own
    cmd = ["curl", "-fsSL", "--max-time", "30", "-A", "generic-client", url]
    return subprocess.run(cmd, check=True, capture_output=True, text=True).stdout


def main():
    urls = {n: LOBE.format(n) for n in LOBE_ICONS} | {n: SIMPLE.format(n) for n in SIMPLE_ICONS}
    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        symbols = {n: drawing(svg) for n, svg in zip(urls, pool.map(fetch, urls.values()))}
    use = {a: n for n, agents in (LOBE_ICONS | SIMPLE_ICONS).items() for a in agents}
    lines = ",\n".join(f"  {json.dumps(k)}: {json.dumps(v)}" for k, v in sorted(symbols.items()))
    OUT.write_text(
        "// Written by scripts/make-logos.py. The logos belong to their owners; the drawings come from\n"
        "// Lobe Icons (MIT, Copyright (c) 2023 LobeHub) and Simple Icons (CC0). See NOTICE.\n"
        f"const LOGOS = {{\n{lines}\n}};\n"
        "// Tokscale agent id -> its logo above\n"
        f"const LOGO_OF = {json.dumps(use, sort_keys=True)};\n"
    )
    print(f"{OUT.name}: {len(symbols)} logos for {len(use)} agents, {OUT.stat().st_size // 1024} KB")


if __name__ == "__main__":
    main()
