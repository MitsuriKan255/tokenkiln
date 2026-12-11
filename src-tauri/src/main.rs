// Tokenkiln: reads what your AI coding agents spent through Tokscale and hands it to the UI.
// Only aggregated numbers leave this file: no paths, project names or chat text.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::UpdaterExt;

#[cfg(not(windows))]
const NPX: &str = "npx";
#[cfg(windows)]
const NPX: &str = "npx.cmd";

#[cfg(target_os = "macos")]
const NO_NODE: &str = "Node.js was not found. Install it from nodejs.org or with Homebrew.";
#[cfg(target_os = "linux")]
const NO_NODE: &str = "Node.js was not found. Install it from nodejs.org or your package manager, then open Tokenkiln again.";
#[cfg(windows)]
const NO_NODE: &str = "Node.js was not found. Install it from nodejs.org and open Tokenkiln again.";

fn home() -> PathBuf {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var).map(PathBuf::from).unwrap_or_else(|| PathBuf::from("/"))
}

/// Node versions installed with nvm, newest first.
#[cfg(not(windows))]
fn nvm_dirs() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::fs::read_dir(home().join(".nvm/versions/node"))
        .map(|rd| rd.flatten().map(|e| e.path().join("bin")).collect())
        .unwrap_or_default();
    v.sort();
    v.reverse();
    v
}

/// Apps opened from Finder get a minimal PATH, so look for `npx`
/// in the usual places (Homebrew, /usr/local and nvm).
#[cfg(target_os = "macos")]
fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = vec![
        "/opt/homebrew/bin".into(),
        "/usr/local/bin".into(),
        "/usr/bin".into(),
        "/bin".into(),
    ];
    dirs.extend(nvm_dirs());
    dirs
}

/// Apps opened from the desktop get the session PATH, not the one your shell
/// profile sets up, so add the usual per-user Node.js installs too
/// (nvm, Volta, fnm, asdf, npm's user prefix) and the system folders.
#[cfg(target_os = "linux")]
fn search_dirs() -> Vec<PathBuf> {
    let h = home();
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(nvm_dirs());
    for d in [
        ".volta/bin",
        ".local/share/fnm/aliases/default/bin",
        ".asdf/shims",
        ".local/bin",
        ".npm-global/bin",
    ] {
        dirs.push(h.join(d));
    }
    for d in ["/usr/local/bin", "/usr/bin", "/bin", "/snap/bin"] {
        dirs.push(d.into());
    }
    dirs
}

/// Windows apps get the full user PATH, but add the default Node.js
/// install folders (installer, npm globals, nvm-windows) in case it is missing.
#[cfg(windows)]
fn search_dirs() -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    let var = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if let Some(p) = var("ProgramFiles") {
        dirs.push(p.join("nodejs"));
    }
    if let Some(p) = var("APPDATA") {
        dirs.push(p.join("npm"));
    }
    if let Some(p) = var("NVM_SYMLINK") {
        dirs.push(p);
    }
    if let Some(p) = var("LOCALAPPDATA") {
        dirs.push(p.join("Volta").join("bin"));
    }
    dirs
}

/// A command that never flashes a console window on Windows.
/// On Linux it also drops the library paths an AppImage sets for itself,
/// so system programs (Node.js, xdg-open) load their own libraries.
fn quiet(program: &std::path::Path) -> Command {
    #[allow(unused_mut)]
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("APPIMAGE").is_some() {
            for k in [
                "LD_LIBRARY_PATH",
                "LD_PRELOAD",
                "GIO_MODULE_DIR",
                "GDK_PIXBUF_MODULE_FILE",
                "GTK_PATH",
                "GTK_EXE_PREFIX",
                "GTK_DATA_PREFIX",
                "PYTHONHOME",
                "PYTHONPATH",
                "PERLLIB",
            ] {
                cmd.env_remove(k);
            }
        }
    }
    cmd
}

fn tokscale(args: &[&str]) -> Result<Value, String> {
    let dirs = search_dirs();
    let npx = dirs.iter().map(|d| d.join(NPX)).find(|p| p.is_file()).ok_or(NO_NODE)?;
    let path = std::env::join_paths(&dirs).map_err(|e| e.to_string())?;
    let out = quiet(&npx)
        .args(["--yes", "tokscale@latest"])
        .args(args)
        .args(["--offline", "--no-spinner"])
        .env("PATH", path)
        .current_dir(home())
        .output()
        .map_err(|e| format!("Could not run Tokscale: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Tokscale {} failed: {}",
            args[0],
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("Tokscale {} returned invalid JSON: {e}", args[0]))
}

fn num(v: &Value, k: &str) -> f64 {
    v.get(k).and_then(Value::as_f64).unwrap_or(0.0)
}
fn int(v: &Value, k: &str) -> i64 {
    v.get(k)
        .and_then(|x| x.as_i64().or_else(|| x.as_f64().map(|f| f as i64)))
        .unwrap_or(0)
}
fn s<'a>(v: &'a Value, k: &str) -> &'a str {
    v.get(k).and_then(Value::as_str).unwrap_or("")
}
fn arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k).and_then(Value::as_array).map(|a| a.as_slice()).unwrap_or(&[])
}
fn round4(x: f64) -> f64 {
    (x * 10000.0).round() / 10000.0
}

/// Days with cost per "client:model", plus hourly cost for the today view.
fn build(graph: &Value, hourly: &Value) -> Value {
    let days: Vec<Value> = arr(graph, "contributions")
        .iter()
        .map(|c| {
            let mut by_model = Map::new();
            for cl in arr(c, "clients") {
                let key = format!("{}:{}", s(cl, "client"), s(cl, "modelId"));
                let prev = by_model.get(&key).and_then(Value::as_f64).unwrap_or(0.0);
                by_model.insert(key, json!(round4(prev + num(cl, "cost"))));
            }
            let t = c.get("totals").cloned().unwrap_or(Value::Null);
            json!({
                "date": s(c, "date"), "cost": round4(num(&t, "cost")),
                "tokens": int(&t, "tokens"), "messages": int(&t, "messages"),
                "activeMs": int(c, "activeTimeMs"), "byModel": by_model,
            })
        })
        .collect();
    let hours: Vec<Value> = arr(hourly, "entries")
        .iter()
        .map(|h| {
            json!({
                "t": s(h, "hour"), "cost": round4(num(h, "cost")), "msgs": int(h, "messageCount"),
                "clients": h.get("clients").cloned().unwrap_or(json!([])),
            })
        })
        .collect();
    let meta = graph.get("meta").cloned().unwrap_or(Value::Null);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    json!({
        "generated": now,
        "version": s(&meta, "version"),
        "range": meta.get("dateRange").cloned().unwrap_or(Value::Null),
        "days": days, "hours": hours,
    })
}

fn read_all() -> Result<Value, String> {
    // both reads at once: it takes as long as the slower one
    let (graph, hourly) = std::thread::scope(|sc| {
        let g = sc.spawn(|| tokscale(&["graph"]));
        let h = sc.spawn(|| tokscale(&["hourly", "--json"]));
        (
            g.join().unwrap_or_else(|_| Err("reader thread crashed".into())),
            h.join().unwrap_or_else(|_| Err("reader thread crashed".into())),
        )
    });
    let graph = graph?;
    if arr(&graph, "contributions").is_empty() {
        return Err("Tokscale found no recorded usage yet.".into());
    }
    Ok(build(&graph, &hourly?))
}

#[tauri::command]
async fn load_usage() -> Result<Value, String> {
    tauri::async_runtime::spawn_blocking(read_all).await.map_err(|e| e.to_string())?
}

/// Asks GitHub Releases (the endpoint in tauri.conf.json) whether a newer version exists.
#[tauri::command]
async fn check_update(app: AppHandle) -> Result<Value, String> {
    let current = app.package_info().version.to_string();
    let update = app.updater().map_err(|e| e.to_string())?.check().await.map_err(|e| e.to_string())?;
    Ok(match update {
        Some(u) => json!({ "available": true, "current": current, "version": u.version, "notes": u.body }),
        None => json!({ "available": false, "current": current }),
    })
}

/// Downloads the update, checks its signature against the public key, installs it and restarts.
#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?
        .ok_or("You already have the latest version.")?;
    let (emitter, mut done) = (app.clone(), 0u64);
    update
        .download_and_install(
            move |chunk, total| {
                done += chunk as u64;
                let _ = emitter.emit("update-progress", json!({ "done": done, "total": total }));
            },
            || {},
        )
        .await
        .map_err(|e| e.to_string())?;
    app.restart()
}

/// Only these pages can be opened from the app.
const LINKS: [&str; 4] = [
    "https://github.com/MitsuriKan255/tokenkiln",
    "https://github.com/MitsuriKan255/tokenkiln/releases",
    "https://ko-fi.com/mitsurikan255",
    "https://github.com/junhoyeo/tokscale",
];

#[tauri::command]
fn open_link(url: String) -> Result<(), String> {
    if !LINKS.contains(&url.as_str()) {
        return Err("This link is not allowed.".into());
    }
    #[cfg(target_os = "macos")]
    let child = quiet("/usr/bin/open".as_ref()).arg(&url).spawn();
    #[cfg(target_os = "linux")]
    let child = quiet("xdg-open".as_ref()).arg(&url).spawn();
    // hands the URL to the default browser, like a click in Explorer
    #[cfg(windows)]
    let child = quiet("rundll32.exe".as_ref()).args(["url.dll,FileProtocolHandler", &url]).spawn();
    child.map(|_| ()).map_err(|e| e.to_string())
}

fn main() {
    // WebKitGTK's DMA-BUF renderer shows a blank window on some GPUs and in virtual machines.
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
    }
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![load_usage, check_update, install_update, open_link])
        .run(tauri::generate_context!())
        .expect("could not start Tokenkiln");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_sums_cost_per_client_and_model() {
        let graph = json!({"meta":{"version":"x","dateRange":{"start":"2026-12-01","end":"2026-12-01"}},
            "contributions":[{"date":"2026-12-01","totals":{"tokens":20,"cost":3.0,"messages":5},"activeTimeMs":60000,
              "clients":[{"client":"claude","modelId":"m1","cost":1.0},{"client":"codex","modelId":"m2","cost":1.5},{"client":"codex","modelId":"m2","cost":0.5}]}]});
        let hourly = json!({"entries":[{"hour":"2026-12-01 10:00","cost":1.23456,"messageCount":4,"clients":["claude"]}]});
        let out = build(&graph, &hourly);
        assert_eq!(out["days"][0]["byModel"]["codex:m2"], 2.0);
        assert_eq!(out["days"][0]["byModel"]["claude:m1"], 1.0);
        assert_eq!(out["days"][0]["activeMs"], 60000);
        assert_eq!(out["hours"][0]["cost"], 1.2346);
        assert_eq!(out["hours"][0]["clients"][0], "claude");
        assert_eq!(out["range"]["start"], "2026-12-01");
    }

    #[test]
    fn open_link_rejects_unknown_urls() {
        assert!(open_link("https://example.com".into()).is_err());
        assert!(open_link("file:///etc/passwd".into()).is_err());
    }
}
