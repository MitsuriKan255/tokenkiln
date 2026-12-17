#!/usr/bin/env python3
"""Smoke test: the bundled Tokscale program can read the logs of several coding agents.

    python3 scripts/smoke_read.py

Builds a throwaway home folder with tiny made-up logs for Claude Code, Codex CLI and
Gemini CLI, runs the Tokscale program the app bundles (see fetch_tokscale.py) against
it with `clients` and `graph`, and checks that every agent was read and has tokens.
Offline, stdlib only. Exits 1 with a clear message if any agent is not read.
"""
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import fetch_tokscale  # noqa: E402

# Prefixes of environment variables that could point Tokscale at the real machine's data.
ENV_DROP = ("TOKSCALE_", "CODEX_HOME", "CLAUDE_CONFIG_DIR", "GEMINI_CLI_HOME", "XDG_", "APPDATA", "LOCALAPPDATA")
DAY = "2026-12-01"


def write_jsonl(path, rows):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text("".join(json.dumps(r) + "\n" for r in rows), encoding="utf-8")


def make_claude(home):
    rows = []
    for i in range(2):
        rows.append({
            "type": "assistant",
            "timestamp": f"{DAY}T09:0{i}:00.000Z",
            "sessionId": "11111111-1111-4111-8111-111111111111",
            "requestId": f"req_{i}",
            "message": {
                "id": f"msg_{i}",
                "model": "claude-sonnet-4-5",
                "usage": {"input_tokens": 100 + i, "output_tokens": 50, "cache_creation_input_tokens": 10, "cache_read_input_tokens": 20},
            },
        })
    write_jsonl(home / ".claude" / "projects" / "-tmp-demo" / "11111111-1111-4111-8111-111111111111.jsonl", rows)


def make_codex(home):
    def token_count(sec, inp, out):
        usage = {"input_tokens": inp, "cached_input_tokens": 0, "output_tokens": out, "reasoning_output_tokens": 0}
        return {"timestamp": f"{DAY}T10:00:{sec:02d}Z", "type": "event_msg",
                "payload": {"type": "token_count", "info": {"total_token_usage": usage, "last_token_usage": usage}}}

    uid = "22222222-2222-4222-8222-222222222222"
    rows = [
        {"timestamp": f"{DAY}T10:00:00Z", "type": "session_meta", "payload": {"id": uid, "timestamp": f"{DAY}T10:00:00Z", "cwd": "/tmp/demo"}},
        {"timestamp": f"{DAY}T10:00:01Z", "type": "turn_context", "payload": {"model": "gpt-5"}},
        token_count(2, 200, 30),
    ]
    write_jsonl(home / ".codex" / "sessions" / "2026" / "12" / "01" / f"rollout-2026-12-01T10-00-00-{uid}.jsonl", rows)


def make_gemini(home):
    messages = [{
        "id": f"m{i}",
        "timestamp": f"{DAY}T11:0{i}:00.000Z",
        "type": "gemini",
        "model": "gemini-2.5-pro",
        "tokens": {"input": 300, "output": 40, "cached": 0, "thoughts": 5, "tool": 0, "total": 345},
    } for i in range(2)]
    session = {"sessionId": "gem-1", "projectHash": "abc123", "startTime": f"{DAY}T11:00:00.000Z",
               "lastUpdated": f"{DAY}T11:05:00.000Z", "messages": messages}
    path = home / ".gemini" / "tmp" / "abc123" / "chats" / "session-2026-12-01T11-00-gem1.json"
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(session), encoding="utf-8")


AGENTS = {"claude": make_claude, "codex": make_codex, "gemini": make_gemini}


def child_env(home, config):
    env = {k: v for k, v in os.environ.items() if not k.upper().startswith(ENV_DROP)}
    # Tokscale finds the home from HOME (Unix) or USERPROFILE (Windows); point both at the temp home.
    env["HOME"] = str(home)
    env["USERPROFILE"] = str(home)
    env["TOKSCALE_CONFIG_DIR"] = str(config)
    return env


def run(binary, args, home, env):
    cmd = [str(binary), *args, "--offline", "--no-spinner", "--home", str(home)]
    res = subprocess.run(cmd, capture_output=True, text=True, env=env, cwd=str(home), timeout=120)
    if res.returncode != 0:
        raise SystemExit(f"FAIL: `tokscale {' '.join(args)}` exited {res.returncode}\n{res.stderr.strip()}")
    try:
        return json.loads(res.stdout)
    except ValueError:
        raise SystemExit(f"FAIL: `tokscale {' '.join(args)}` did not print JSON:\n{res.stdout[:500]}")


def main():
    binary = fetch_tokscale.out_path(fetch_tokscale.host_target())
    if not binary.exists():
        raise SystemExit(f"FAIL: {binary} is missing; run scripts/fetch_tokscale.py first")

    tmp = pathlib.Path(tempfile.mkdtemp(prefix="tokscale-smoke-")).resolve()
    try:
        home, config = tmp / "home", tmp / "config"
        home.mkdir()
        config.mkdir()
        # the price lists the app ships, as Tokenkiln puts them in Tokscale's cache on a new computer
        prices = binary.parent / "pricing"
        if not prices.is_dir():
            raise SystemExit(f"FAIL: {prices} is missing; run scripts/fetch_tokscale.py first")
        shutil.copytree(prices, config / "cache")
        for make in AGENTS.values():
            make(home)
        env = child_env(home, config)

        clients = {c["client"]: c for c in run(binary, ["clients", "--json"], home, env).get("clients", [])}
        graph = run(binary, ["graph"], home, env)
        tokens, cost = {}, {}
        for day in graph.get("contributions", []):
            for c in day.get("clients", []):
                cost[c["client"]] = cost.get(c["client"], 0) + (c.get("cost") or 0)
                t = c.get("tokens", 0)
                if isinstance(t, dict):
                    t = sum(v for v in t.values() if isinstance(v, (int, float)))
                tokens[c["client"]] = tokens.get(c["client"], 0) + t

        failures = []
        for agent in AGENTS:
            count = clients.get(agent, {}).get("messageCount", 0)
            total = tokens.get(agent, 0)
            print(f"{agent:8} messages={count} tokens={total} cost=${cost.get(agent, 0):.6f}")
            if count <= 0:
                failures.append(f"{agent}: `clients` found no messages")
            if total <= 0:
                failures.append(f"{agent}: `graph` shows no tokens")
            if cost.get(agent, 0) <= 0:
                failures.append(f"{agent}: `graph` shows no cost with the bundled prices")
        if failures:
            raise SystemExit("FAIL: Tokscale could not read sample logs:\n  " + "\n  ".join(failures))
        print("OK: every sample agent was read and priced by the bundled Tokscale")
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
