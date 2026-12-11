// Tokenkiln: reads what your AI coding agents spent through Tokscale and hands it to the UI.
// Only aggregated numbers leave this file: no paths, project names or chat text.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent, Wry};
use tauri_plugin_updater::UpdaterExt;

/// Tokscale ships inside Tokenkiln, next to its own program (scripts/fetch_tokscale.py pins the
/// exact release), so nothing is downloaded from npm and Node.js is not needed.
#[cfg(not(windows))]
const TOKSCALE: &str = "tokscale";
#[cfg(windows)]
const TOKSCALE: &str = "tokscale.exe";

fn home() -> PathBuf {
    let var = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    std::env::var_os(var)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// A command that never flashes a console window on Windows.
/// On Linux it also drops the library paths an AppImage sets for itself,
/// so other programs (Tokscale, xdg-open) load their own libraries.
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

/// The Tokscale program bundled next to Tokenkiln's own (Contents/MacOS on macOS, the install
/// folder on Windows, usr/bin in the AppImage and the .deb).
fn tokscale_path() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let path = exe.with_file_name(TOKSCALE);
    if path.is_file() {
        Ok(path)
    } else {
        Err("Tokscale is missing from this copy of Tokenkiln. Install Tokenkiln again.".into())
    }
}

fn tokscale(args: &[&str]) -> Result<Value, String> {
    let out = quiet(&tokscale_path()?)
        .args(args)
        .args(["--offline", "--no-spinner"])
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
    serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("Tokscale {} returned invalid JSON: {e}", args[0]))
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
    v.get(k)
        .and_then(Value::as_array)
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}
fn round4(x: f64) -> f64 {
    (x * 10000.0).round() / 10000.0
}

/// All tokens of one hourly entry.
fn hour_tokens(h: &Value) -> i64 {
    ["input", "output", "cacheRead", "cacheWrite", "reasoning"]
        .iter()
        .map(|k| int(h, k))
        .sum()
}

/// All tokens of one client entry (input, output, cache and reasoning).
fn client_tokens(cl: &Value) -> i64 {
    cl.get("tokens")
        .and_then(Value::as_object)
        .map(|t| t.values().filter_map(Value::as_f64).sum::<f64>() as i64)
        .unwrap_or(0)
}

/// Tokens Tokscale found in local Codex logs for one day.
fn local_codex_tokens(day: &Value) -> i64 {
    arr(day, "clients")
        .iter()
        .filter(|cl| s(cl, "client") == "codex")
        .map(client_tokens)
        .sum()
}

/// Days with cost per "client:model", plus hourly cost for the today view.
/// `cloud` holds Codex account tokens per day; what local logs lack shows up as `cloud.codex`.
fn build(graph: &Value, hourly: &Value, cloud: Option<&BTreeMap<String, i64>>) -> Value {
    let contributions = arr(graph, "contributions");
    let mut days: Vec<Value> = contributions
        .iter()
        .map(|c| {
            let (mut by_model, mut tokens_by) = (Map::new(), Map::new());
            for cl in arr(c, "clients") {
                let key = format!("{}:{}", s(cl, "client"), s(cl, "modelId"));
                let prev = by_model.get(&key).and_then(Value::as_f64).unwrap_or(0.0);
                by_model.insert(key, json!(round4(prev + num(cl, "cost"))));
                let client = s(cl, "client").to_string();
                let prev = tokens_by.get(&client).and_then(Value::as_i64).unwrap_or(0);
                tokens_by.insert(client, json!(prev + client_tokens(cl)));
            }
            let t = c.get("totals").cloned().unwrap_or(Value::Null);
            json!({
                "date": s(c, "date"), "cost": round4(num(&t, "cost")),
                "tokens": int(&t, "tokens"), "messages": int(&t, "messages"),
                "activeMs": int(c, "activeTimeMs"), "byModel": by_model,
                "tokensBy": tokens_by,
            })
        })
        .collect();
    if let Some(cloud) = cloud {
        for (date, &total) in cloud {
            match contributions.iter().position(|c| s(c, "date") == date) {
                Some(i) => {
                    let extra = total - local_codex_tokens(&contributions[i]);
                    if extra > 0 {
                        days[i]["cloud"] = json!({ "codex": extra });
                        days[i]["tokens"] = json!(int(&days[i], "tokens") + extra);
                    }
                }
                None if total > 0 => days.push(json!({
                    "date": date, "cost": 0, "tokens": total, "messages": 0,
                    "activeMs": 0, "byModel": {}, "tokensBy": {}, "cloud": { "codex": total },
                })),
                None => {}
            }
        }
        days.sort_by(|a, b| s(a, "date").cmp(s(b, "date")));
    }
    let hours: Vec<Value> = arr(hourly, "entries")
        .iter()
        .map(|h| {
            json!({
                "t": s(h, "hour"), "cost": round4(num(h, "cost")), "msgs": int(h, "messageCount"),
                "tok": hour_tokens(h),
                "clients": h.get("clients").cloned().unwrap_or(json!([])),
            })
        })
        .collect();
    let meta = graph.get("meta").cloned().unwrap_or(Value::Null);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    json!({
        "generated": now,
        "version": s(&meta, "version"),
        "range": meta.get("dateRange").cloned().unwrap_or(Value::Null),
        "days": days, "hours": hours,
    })
}

/// Antigravity keeps its usage inside its running language servers, so Tokscale copies it into
/// its own cache first. It only talks to those servers on 127.0.0.1, and only runs for people
/// who use Antigravity (the folders below in ~/.gemini are where Tokscale looks for its data).
/// Antigravity has to be open for new usage to be copied; what was copied before stays.
fn sync_antigravity() {
    let gemini = home().join(".gemini");
    let uses_antigravity = ["antigravity", "antigravity-ide", "antigravity-backup"]
        .iter()
        .any(|d| gemini.join(d).is_dir());
    if !uses_antigravity {
        return;
    }
    if let Ok(path) = tokscale_path() {
        let _ = quiet(&path)
            .args(["antigravity", "sync", "--no-spinner"])
            .current_dir(home())
            .output();
    }
}

/* ---------- Codex account usage (cloud work) ---------- */

/// Files and folders where Codex may live, per OS.
fn codex_name() -> &'static str {
    if cfg!(windows) {
        "codex.exe"
    } else {
        "codex"
    }
}

fn codex_app_files() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        let bundle = "ChatGPT.app/Contents/Resources/codex-cli/bin/codex";
        vec![
            PathBuf::from("/Applications").join(bundle),
            home().join("Applications").join(bundle),
            PathBuf::from("/Applications/Codex.app/Contents/Resources/codex"),
        ]
    } else {
        Vec::new()
    }
}

/// Extra folders after PATH (GUI apps on macOS get a minimal PATH).
fn codex_extra_dirs() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        vec![
            PathBuf::from("/opt/homebrew/bin"),
            PathBuf::from("/usr/local/bin"),
            home().join(".local/bin"),
        ]
    } else if cfg!(target_os = "linux") {
        vec![home().join(".local/bin"), PathBuf::from("/usr/local/bin")]
    } else {
        Vec::new()
    }
}

fn find_in_dirs(dirs: &[PathBuf], name: &str) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(name)).find(|p| p.is_file())
}

/// The Codex CLI of the Microsoft Store app (app\Codex.exe is only the GUI launcher).
#[cfg(windows)]
fn store_codex() -> Option<PathBuf> {
    let out = quiet(Path::new("powershell.exe"))
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-AppxPackage -Name OpenAI.Codex).InstallLocation",
        ])
        .output()
        .ok()?;
    let dir = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if dir.is_empty() {
        return None;
    }
    Some(PathBuf::from(dir).join(r"app\resources\codex.exe")).filter(|p| p.is_file())
}
#[cfg(not(windows))]
fn store_codex() -> Option<PathBuf> {
    None
}

fn find_codex() -> Option<PathBuf> {
    if let Some(p) = codex_app_files().into_iter().find(|p| p.is_file()) {
        return Some(p);
    }
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect())
        .unwrap_or_default();
    dirs.extend(codex_extra_dirs());
    find_in_dirs(&dirs, codex_name()).or_else(store_codex)
}

/// Codex tokens per day for the whole account, including work done in the cloud.
/// This goes over the internet through the user's own Codex and its sign-in, and is only called
/// when the Codex cloud setting is on.
fn codex_account() -> Result<BTreeMap<String, i64>, String> {
    let codex = find_codex().ok_or("Codex was not found on this computer.")?;
    let mut paths: Vec<PathBuf> = codex.parent().map(Path::to_path_buf).into_iter().collect();
    if let Some(p) = std::env::var_os("PATH") {
        paths.extend(std::env::split_paths(&p));
    }
    let path = std::env::join_paths(paths).map_err(|e| e.to_string())?;
    let out = quiet(&tokscale_path()?)
        .args(["codex", "activity", "--json", "--no-spinner"])
        .current_dir(home())
        .env("PATH", path)
        .output()
        .map_err(|e| format!("Could not run Tokscale: {e}"))?;
    let v: Value = serde_json::from_slice(&out.stdout)
        .map_err(|_| "Codex account usage is not available right now.".to_string())?;
    let a = v.get("codexAccountActivity").unwrap_or(&Value::Null);
    if s(a, "status") != "available" {
        let msg = s(a, "message");
        return Err(if msg.is_empty() { s(a, "status") } else { msg }.to_string());
    }
    Ok(arr(a, "dailyUsageBuckets")
        .iter()
        .filter(|b| int(b, "tokens") > 0)
        .map(|b| (s(b, "startDate").to_string(), int(b, "tokens")))
        .collect())
}

const CACHE_MS: u64 = 15 * 60 * 1000;

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn cache_is_fresh(fetched_ms: u64, now_ms: u64) -> bool {
    fetched_ms <= now_ms && now_ms - fetched_ms < CACHE_MS
}

fn read_cache(path: &Path) -> Option<(u64, BTreeMap<String, i64>)> {
    let v: Value = serde_json::from_slice(&std::fs::read(path).ok()?).ok()?;
    let days = v
        .get("days")?
        .as_object()?
        .iter()
        .filter_map(|(k, x)| Some((k.clone(), x.as_i64()?)))
        .collect();
    Some((v.get("fetched")?.as_u64()?, days))
}

fn write_cache(path: &Path, fetched: u64, days: &BTreeMap<String, i64>) {
    let _ = std::fs::write(
        path,
        json!({ "fetched": fetched, "days": days }).to_string(),
    );
}

/// Account tokens plus a status for the UI. The network is touched at most every 15 minutes,
/// and when it fails the last numbers stay.
fn codex_cloud(cache: Option<PathBuf>) -> (Option<BTreeMap<String, i64>>, Value) {
    let old = cache.as_deref().and_then(read_cache);
    let now = now_ms();
    if let Some((fetched, days)) = &old {
        if cache_is_fresh(*fetched, now) {
            let status = json!({ "state": "ok", "fetched": fetched, "message": null });
            return (Some(days.clone()), status);
        }
    }
    match codex_account() {
        Ok(days) => {
            if let Some(p) = &cache {
                write_cache(p, now, &days);
            }
            let status = json!({ "state": "ok", "fetched": now, "message": null });
            (Some(days), status)
        }
        Err(message) => match old {
            Some((fetched, days)) => {
                let status = json!({ "state": "stale", "fetched": fetched, "message": message });
                (Some(days), status)
            }
            None => (
                None,
                json!({ "state": "error", "fetched": null, "message": message }),
            ),
        },
    }
}

fn read_all(codex: bool, cache: Option<PathBuf>) -> Result<Value, String> {
    sync_antigravity();
    // all reads at once: it takes as long as the slowest one
    let (graph, hourly, cloud) = std::thread::scope(|sc| {
        let g = sc.spawn(|| tokscale(&["graph"]));
        let h = sc.spawn(|| tokscale(&["hourly", "--json"]));
        let c = sc.spawn(|| {
            if codex {
                codex_cloud(cache)
            } else {
                (None, json!({ "state": "off" }))
            }
        });
        (
            g.join()
                .unwrap_or_else(|_| Err("reader thread crashed".into())),
            h.join()
                .unwrap_or_else(|_| Err("reader thread crashed".into())),
            c.join()
                .unwrap_or_else(|_| (None, json!({ "state": "error", "fetched": null, "message": "reader thread crashed" }))),
        )
    });
    let (graph, hourly) = (graph?, hourly?);
    let mut out = build(&graph, &hourly, cloud.0.as_ref());
    if arr(&out, "days").is_empty() {
        return Err("Tokscale found no recorded usage yet.".into());
    }
    out["codexCloud"] = cloud.1;
    Ok(out)
}

#[tauri::command]
async fn load_usage(app: AppHandle, codex_cloud: Option<bool>) -> Result<Value, String> {
    let codex = codex_cloud.unwrap_or(false);
    let cache = codex
        .then(|| app.path().app_cache_dir().ok())
        .flatten()
        .and_then(|d| {
            std::fs::create_dir_all(&d).ok()?;
            Some(d.join("codex-account.json"))
        });
    tauri::async_runtime::spawn_blocking(move || read_all(codex, cache))
        .await
        .map_err(|e| e.to_string())?
}

/// Asks GitHub Releases (the endpoint in tauri.conf.json) whether a newer version exists.
#[tauri::command]
async fn check_update(app: AppHandle) -> Result<Value, String> {
    let current = app.package_info().version.to_string();
    let update = app
        .updater()
        .map_err(|e| e.to_string())?
        .check()
        .await
        .map_err(|e| e.to_string())?;
    Ok(match update {
        Some(u) => {
            json!({ "available": true, "current": current, "version": u.version, "notes": u.body })
        }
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

/* ---------- CSV export ---------- */

/// One spreadsheet cell. Text that a spreadsheet would run as a formula (=, +, -, @) gets a
/// leading apostrophe, and cells with commas, quotes or line breaks are quoted.
fn csv_cell(v: &str) -> String {
    let v = if v.starts_with(['=', '+', '-', '@', '\t', '\r']) {
        format!("'{v}")
    } else {
        v.to_string()
    };
    if v.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v
    }
}

/// Every day as rows of date, agent, model and cost in US dollars, oldest first.
fn usage_csv(days: &[Value]) -> String {
    let mut days: Vec<&Value> = days.iter().collect();
    days.sort_by(|a, b| s(a, "date").cmp(s(b, "date")));
    let mut out = String::from("date,agent,model,cost_usd\n");
    for d in days {
        let Some(models) = d.get("byModel").and_then(Value::as_object) else {
            continue;
        };
        let mut keys: Vec<&String> = models.keys().collect();
        keys.sort();
        for k in keys {
            let (agent, model) = k.split_once(':').unwrap_or((k, ""));
            let cost = models[k].as_f64().unwrap_or(0.0);
            out += &format!(
                "{},{},{},{:.4}\n",
                csv_cell(s(d, "date")),
                csv_cell(agent),
                csv_cell(model),
                cost
            );
        }
    }
    out
}

/// Saves the CSV in the Downloads folder and returns its file name.
#[tauri::command]
fn export_csv(app: AppHandle, days: Vec<Value>, today: String) -> Result<String, String> {
    if today.len() != 10 || !today.chars().all(|c| c.is_ascii_digit() || c == '-') {
        return Err("Invalid date.".into());
    }
    let dir = app.path().download_dir().unwrap_or_else(|_| home());
    let base = format!("Tokenkiln usage {today}");
    let name = (1..1000)
        .map(|n| {
            if n == 1 {
                format!("{base}.csv")
            } else {
                format!("{base} ({n}).csv")
            }
        })
        .find(|n| !dir.join(n).exists())
        .ok_or("Too many exports with the same name in Downloads.")?;
    std::fs::write(dir.join(&name), usage_csv(&days))
        .map_err(|e| format!("Could not save the file: {e}"))?;
    Ok(name)
}

/* ---------- menu bar / system tray ---------- */

const TRAY: &str = "today";

/// The "Today: $12.34" line of the tray menu, kept to update it.
#[derive(Default)]
struct TrayState(Mutex<Option<MenuItem<Wry>>>);

fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.unminimize();
        let _ = w.show();
        let _ = w.set_focus();
    }
}

/// The tray needs libayatana-appindicator on Linux; without it, building the icon would crash.
#[cfg(target_os = "linux")]
fn tray_supported() -> bool {
    let mut dirs: Vec<PathBuf> = [
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/usr/lib64",
        "/usr/lib",
        "/lib",
    ]
    .iter()
    .map(PathBuf::from)
    .collect();
    if let Some(appdir) = std::env::var_os("APPDIR") {
        dirs.push(PathBuf::from(appdir).join("usr/lib"));
    }
    dirs.iter().any(|d| {
        ["libayatana-appindicator3.so.1", "libappindicator3.so.1"]
            .iter()
            .any(|f| d.join(f).exists())
    })
}
#[cfg(not(target_os = "linux"))]
fn tray_supported() -> bool {
    true
}

/// Shows today's spend in the macOS menu bar or the Windows and Linux system tray,
/// or removes the icon when `text` is empty. `text` is already formatted by the UI ("$12.34").
#[tauri::command]
fn set_tray(
    app: AppHandle,
    state: tauri::State<'_, TrayState>,
    text: Option<String>,
) -> Result<(), String> {
    let text = text
        .filter(|t| !t.is_empty())
        .map(|t| t.chars().take(24).collect::<String>());
    let mut item = state.0.lock().map_err(|e| e.to_string())?;
    let Some(text) = text else {
        app.remove_tray_by_id(TRAY);
        *item = None;
        return Ok(());
    };
    let label = format!("Today: {text}");
    let tip = format!("Tokenkiln · today {text}");
    if let Some(tray) = app.tray_by_id(TRAY) {
        let _ = tray.set_tooltip(Some(&tip));
        #[cfg(not(windows))]
        let _ = tray.set_title(Some(&text));
        if let Some(i) = item.as_ref() {
            let _ = i.set_text(&label);
        }
        return Ok(());
    }
    if !tray_supported() {
        return Err(
            "The system tray needs libayatana-appindicator3. Install it with your package manager."
                .into(),
        );
    }
    let err = |e: tauri::Error| e.to_string();
    let today = MenuItem::with_id(&app, "today", &label, false, None::<&str>).map_err(err)?;
    let menu = Menu::with_items(
        &app,
        &[
            &today,
            &PredefinedMenuItem::separator(&app).map_err(err)?,
            &MenuItem::with_id(&app, "open", "Open Tokenkiln", true, None::<&str>).map_err(err)?,
            &MenuItem::with_id(&app, "refresh", "Refresh now", true, None::<&str>).map_err(err)?,
            &PredefinedMenuItem::separator(&app).map_err(err)?,
            &MenuItem::with_id(&app, "quit", "Quit Tokenkiln", true, None::<&str>).map_err(err)?,
        ],
    )
    .map_err(err)?;
    let mut b = TrayIconBuilder::with_id(TRAY)
        .menu(&menu)
        .tooltip(&tip)
        // on Windows a left click opens the window and a right click the menu
        .show_menu_on_left_click(!cfg!(windows))
        .on_menu_event(|app, e| match e.id().as_ref() {
            "open" => show_main(app),
            "refresh" => {
                let _ = app.emit("tray-refresh", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, e| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                show_main(tray.app_handle());
            }
        });
    #[cfg(target_os = "macos")]
    {
        // black kiln with alpha; macOS tints it for light and dark menu bars
        let icon = tauri::image::Image::new(include_bytes!("../icons/tray-template.rgba"), 36, 36);
        b = b.icon_templated(icon);
    }
    #[cfg(not(target_os = "macos"))]
    if let Some(icon) = app.default_window_icon() {
        b = b.icon(icon.clone().to_owned());
    }
    #[cfg(not(windows))]
    {
        b = b.title(&text);
    }
    b.build(&app).map_err(err)?;
    *item = Some(today);
    Ok(())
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
    let child = quiet("rundll32.exe".as_ref())
        .args(["url.dll,FileProtocolHandler", &url])
        .spawn();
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
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(TrayState::default())
        .invoke_handler(tauri::generate_handler![
            load_usage,
            check_update,
            install_update,
            open_link,
            export_csv,
            set_tray
        ])
        // with the tray icon on, closing the window keeps Tokenkiln running there
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.app_handle().tray_by_id(TRAY).is_some() {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("could not start Tokenkiln");
    app.run(|_app, _event| {
        // a click on the Dock icon brings the hidden window back
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = _event {
            show_main(_app);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_sums_cost_per_client_and_model() {
        let graph = json!({"meta":{"version":"x","dateRange":{"start":"2026-12-01","end":"2026-12-01"}},
            "contributions":[{"date":"2026-12-01","totals":{"tokens":20,"cost":3.0,"messages":5},"activeTimeMs":60000,
              "clients":[{"client":"claude","modelId":"m1","cost":1.0},{"client":"codex","modelId":"m2","cost":1.5},{"client":"codex","modelId":"m2","cost":0.5}]}]});
        let hourly = json!({"entries":[{"hour":"2026-12-01 10:00","cost":1.23456,"messageCount":4,"clients":["claude"]},
            {"hour":"2026-12-01 11:00","cost":0.5,"messageCount":1,"clients":["codex"],"input":10,"output":5,"cacheRead":100,"cacheWrite":3}]});
        let out = build(&graph, &hourly, None);
        assert_eq!(out["days"][0]["byModel"]["codex:m2"], 2.0);
        assert_eq!(out["days"][0]["byModel"]["claude:m1"], 1.0);
        assert_eq!(out["days"][0]["activeMs"], 60000);
        assert_eq!(out["hours"][0]["cost"], 1.2346);
        assert_eq!(out["hours"][0]["tok"], 0);
        assert_eq!(out["hours"][1]["tok"], 118);
        assert_eq!(out["hours"][0]["clients"][0], "claude");
        assert_eq!(out["range"]["start"], "2026-12-01");
    }

    fn cloud_graph() -> Value {
        json!({"contributions":[
            {"date":"2026-12-01","totals":{"tokens":500,"cost":1.0,"messages":2},"activeTimeMs":0,
             "clients":[{"client":"codex","modelId":"m","cost":1.0,
               "tokens":{"input":40,"output":30,"cacheRead":20,"cacheWrite":5,"reasoning":5}},
              {"client":"claude","modelId":"c","cost":0.0,"tokens":{"input":999}}]},
            {"date":"2026-12-02","totals":{"tokens":200,"cost":1.0,"messages":2},"activeTimeMs":0,
             "clients":[{"client":"codex","modelId":"m","cost":1.0,"tokens":{"input":100}}]}]})
    }

    #[test]
    fn build_merges_codex_account_tokens() {
        let cloud = BTreeMap::from([
            ("2026-12-01".to_string(), 150),
            ("2026-12-02".to_string(), 80),
            ("2026-11-30".to_string(), 7),
        ]);
        let out = build(&cloud_graph(), &json!({}), Some(&cloud));
        let d = out["days"].as_array().unwrap();
        assert_eq!(d.len(), 3);
        assert_eq!(d[0]["date"], "2026-11-30");
        assert_eq!(d[0]["cost"], 0);
        assert_eq!(d[0]["tokens"], 7);
        assert_eq!(d[0]["cloud"]["codex"], 7);
        assert_eq!(d[1]["cloud"]["codex"], 50);
        assert_eq!(d[1]["tokens"], 550);
        assert!(d[2].get("cloud").is_none());
        assert_eq!(d[1]["tokensBy"]["codex"], 100);
        assert_eq!(d[1]["tokensBy"]["claude"], 999);
        assert_eq!(d[0]["tokensBy"], json!({}));
        assert_eq!(d[2]["tokens"], 200);
    }

    #[test]
    fn find_in_dirs_checks_each_dir() {
        let base = std::env::temp_dir().join(format!("tokenkiln-test-{}", std::process::id()));
        let (a, b) = (base.join("a"), base.join("b"));
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(b.join("codex"), "x").unwrap();
        let dirs = [a.clone(), b.clone()];
        assert_eq!(find_in_dirs(&dirs, "codex"), Some(b.join("codex")));
        assert_eq!(find_in_dirs(&dirs, "missing"), None);
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn cache_freshness_and_use() {
        assert!(cache_is_fresh(1_000, 1_000));
        assert!(cache_is_fresh(1_000, 1_000 + CACHE_MS - 1));
        assert!(!cache_is_fresh(1_000, 1_000 + CACHE_MS));
        assert!(!cache_is_fresh(2_000, 1_000));
        let dir = std::env::temp_dir().join(format!("tokenkiln-cache-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("codex-account.json");
        let now = now_ms();
        write_cache(
            &file,
            now,
            &BTreeMap::from([("2026-12-01".to_string(), 42)]),
        );
        let (days, status) = codex_cloud(Some(file));
        assert_eq!(days.unwrap()["2026-12-01"], 42);
        assert_eq!(status["state"], "ok");
        assert_eq!(status["fetched"], now);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn csv_has_one_row_per_day_and_model() {
        let days = vec![
            json!({"date":"2026-12-02","byModel":{"codex:gpt-6":1.5,"claude:opus-5":2.25}}),
            json!({"date":"2026-12-01","byModel":{"claude:opus-5":0.123456}}),
            json!({"date":"2026-12-03"}),
        ];
        assert_eq!(
            usage_csv(&days),
            "date,agent,model,cost_usd\n\
             2026-12-01,claude,opus-5,0.1235\n\
             2026-12-02,claude,opus-5,2.2500\n\
             2026-12-02,codex,gpt-6,1.5000\n"
        );
    }

    #[test]
    fn csv_cells_cannot_run_as_formulas() {
        assert_eq!(csv_cell("=HYPERLINK(\"x\")"), "\"'=HYPERLINK(\"\"x\"\")\"");
        assert_eq!(csv_cell("+1"), "'+1");
        assert_eq!(csv_cell("@sum"), "'@sum");
        assert_eq!(csv_cell("a,b"), "\"a,b\"");
        assert_eq!(csv_cell("gpt-6.2"), "gpt-6.2");
    }

    #[test]
    fn open_link_rejects_unknown_urls() {
        assert!(open_link("https://example.com".into()).is_err());
        assert!(open_link("file:///etc/passwd".into()).is_err());
    }
}
