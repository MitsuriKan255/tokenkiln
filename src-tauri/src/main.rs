// Tokenkiln: reads what your AI coding agents spent through Tokscale and hands it to the UI.
// Only aggregated numbers leave this file: no paths, project names or chat text.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Map, Value};
use std::path::PathBuf;
use std::process::Command;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, WindowEvent, Wry};
use tauri_plugin_updater::UpdaterExt;

/// The Tokscale release this version of Tokenkiln was tested with. A fixed version means a new
/// npm release never runs on your computer before it has been checked here; bump it on purpose.
const TOKSCALE: &str = "tokscale@4.25.0";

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
    std::env::var_os(var)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}

/// "v22.11.0" → [22, 11, 0], so versions sort by number and not as text (v9 < v22).
#[cfg(not(windows))]
fn version_key(name: &str) -> Vec<u64> {
    name.trim_start_matches('v')
        .split('.')
        .map(|p| p.parse().unwrap_or(0))
        .collect()
}

/// Node versions installed with nvm, newest first.
#[cfg(not(windows))]
fn nvm_dirs() -> Vec<PathBuf> {
    nvm_dirs_in(&home().join(".nvm/versions/node"))
}

#[cfg(not(windows))]
fn nvm_dirs_in(root: &std::path::Path) -> Vec<PathBuf> {
    let mut names: Vec<String> = std::fs::read_dir(root)
        .map(|rd| {
            rd.flatten()
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort_by_key(|n| std::cmp::Reverse(version_key(n)));
    names
        .into_iter()
        .map(|n| root.join(n).join("bin"))
        .collect()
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
    let npx = dirs
        .iter()
        .map(|d| d.join(NPX))
        .find(|p| p.is_file())
        .ok_or(NO_NODE)?;
    let path = std::env::join_paths(&dirs).map_err(|e| e.to_string())?;
    let out = quiet(&npx)
        .args(["--yes", TOKSCALE])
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

fn read_all() -> Result<Value, String> {
    // both reads at once: it takes as long as the slower one
    let (graph, hourly) = std::thread::scope(|sc| {
        let g = sc.spawn(|| tokscale(&["graph"]));
        let h = sc.spawn(|| tokscale(&["hourly", "--json"]));
        (
            g.join()
                .unwrap_or_else(|_| Err("reader thread crashed".into())),
            h.join()
                .unwrap_or_else(|_| Err("reader thread crashed".into())),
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
    tauri::async_runtime::spawn_blocking(read_all)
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
        let hourly = json!({"entries":[{"hour":"2026-12-01 10:00","cost":1.23456,"messageCount":4,"clients":["claude"]}]});
        let out = build(&graph, &hourly);
        assert_eq!(out["days"][0]["byModel"]["codex:m2"], 2.0);
        assert_eq!(out["days"][0]["byModel"]["claude:m1"], 1.0);
        assert_eq!(out["days"][0]["activeMs"], 60000);
        assert_eq!(out["hours"][0]["cost"], 1.2346);
        assert_eq!(out["hours"][0]["clients"][0], "claude");
        assert_eq!(out["range"]["start"], "2026-12-01");
    }

    #[cfg(not(windows))]
    #[test]
    fn nvm_versions_sort_by_number_newest_first() {
        assert!(version_key("v22.1.0") > version_key("v9.11.2"));
        assert!(version_key("v20.10.0") > version_key("v20.9.0"));
        let root = std::env::temp_dir().join(format!("tokenkiln-nvm-{}", std::process::id()));
        for v in ["v9.11.2", "v22.1.0", "v18.20.4", "v20.10.0"] {
            std::fs::create_dir_all(root.join(v).join("bin")).unwrap();
        }
        let got: Vec<String> = nvm_dirs_in(&root)
            .iter()
            .map(|p| {
                p.parent()
                    .unwrap()
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(got, ["v22.1.0", "v20.10.0", "v18.20.4", "v9.11.2"]);
        assert!(
            nvm_dirs_in(&root).is_empty(),
            "a missing nvm folder is not an error"
        );
    }

    #[test]
    fn tokscale_version_is_pinned() {
        let v = TOKSCALE.strip_prefix("tokscale@").expect("package name");
        assert_eq!(
            v.split('.').count(),
            3,
            "an exact x.y.z version, not a tag like latest"
        );
        assert!(v.split('.').all(|p| p.parse::<u32>().is_ok()));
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
