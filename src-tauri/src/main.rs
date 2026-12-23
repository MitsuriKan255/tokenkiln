// Tokenkiln: reads what your AI coding agents spent through Tokscale and hands it to the UI.
// Only aggregated numbers leave this file: no paths, project names or chat text.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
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

/// Collects what a pipe says without ever waiting on it for good: see `output_within`.
fn drain<R: std::io::Read + Send + 'static>(pipe: Option<R>) -> std::sync::mpsc::Receiver<Vec<u8>> {
    let (tx, rx) = std::sync::mpsc::channel();
    if let Some(mut pipe) = pipe {
        std::thread::spawn(move || {
            let mut buf = [0u8; 65536];
            while let Ok(n) = pipe.read(&mut buf) {
                if n == 0 || tx.send(buf[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
    }
    rx
}

/// `Command::output` with a time limit, so a program that hangs cannot leave the window on
/// "Updating…" for good. A background process the program left behind may keep its output open
/// after it ends: once the program is done, half a second of silence counts as the end.
fn output_within(cmd: &mut Command, limit: Duration) -> std::io::Result<Output> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let (out, err) = (drain(child.stdout.take()), drain(child.stderr.take()));
    let deadline = Instant::now() + limit;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(20)),
            other => {
                let _ = child.kill();
                let _ = child.wait();
                other?;
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    format!("it did not answer in {} seconds", limit.as_secs()),
                ));
            }
        }
    };
    let collect = |rx: std::sync::mpsc::Receiver<Vec<u8>>| {
        let mut all = Vec::new();
        while let Ok(chunk) = rx.recv_timeout(Duration::from_millis(500)) {
            all.extend(chunk);
        }
        all
    };
    Ok(Output {
        status,
        stdout: collect(out),
        stderr: collect(err),
    })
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

/* ---------- the user's shell variables (macOS and Linux) ---------- */

/// Apps opened from the Dock, Finder or a desktop launcher do not get the variables people set in
/// their shell startup files, such as CODEX_HOME or CLAUDE_CONFIG_DIR, which move an agent's logs.
/// Tokscale needs them to find those logs, so they are read once from the user's login shell.
#[cfg_attr(not(unix), allow(dead_code))] // used on macOS and Linux only
const ENV_MARK: &str = "__TOKENKILN_ENV__";

/// Variables that describe the shell session itself, not where an agent keeps its data.
#[cfg_attr(not(unix), allow(dead_code))] // used on macOS and Linux only
fn session_var(k: &str) -> bool {
    matches!(
        k,
        "PWD" | "OLDPWD" | "SHLVL" | "_" | "TERM" | "COLUMNS" | "LINES" | "PS1" | "PS2" | "PROMPT"
    ) || [
        "TERM_",
        "TMUX",
        "DYLD_",
        "LD_",
        "ZSH",
        "P9K",
        "POWERLEVEL",
        "ITERM",
        "VSCODE_",
    ]
    .iter()
    .any(|p| k.starts_with(p))
}

/// The `env -0` dump printed after the marker; whatever the startup files printed before is ignored.
#[cfg_attr(not(unix), allow(dead_code))] // used on macOS and Linux only
fn parse_env_dump(out: &[u8]) -> Vec<(String, String)> {
    let text = String::from_utf8_lossy(out);
    let Some(i) = text.rfind(ENV_MARK) else {
        return Vec::new();
    };
    text[i + ENV_MARK.len()..]
        .trim_start_matches('\n')
        .split('\0')
        .filter_map(|e| e.split_once('='))
        .filter(|(k, _)| !k.is_empty() && !k.contains(char::is_whitespace))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// The shell's variables this process lacks, plus PATH with the shell's extra folders appended.
#[cfg_attr(not(unix), allow(dead_code))] // used on macOS and Linux only
fn missing_env(
    shell: &[(String, String)],
    current: &dyn Fn(&str) -> Option<String>,
) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = shell
        .iter()
        .filter(|(k, _)| k != "PATH" && !session_var(k) && current(k).is_none())
        .cloned()
        .collect();
    if let Some((_, shell_path)) = shell.iter().find(|(k, _)| k == "PATH") {
        let mine = current("PATH").unwrap_or_default();
        let mut dirs: Vec<&str> = mine.split(':').filter(|d| !d.is_empty()).collect();
        for d in shell_path.split(':') {
            if !d.is_empty() && !dirs.contains(&d) {
                dirs.push(d);
            }
        }
        out.push(("PATH".into(), dirs.join(":")));
    }
    out
}

#[cfg(unix)]
fn read_shell_env() -> Vec<(String, String)> {
    let shell = std::env::var("SHELL")
        .ok()
        .filter(|s| Path::new(s).is_absolute() && Path::new(s).is_file())
        .unwrap_or_else(|| "/bin/sh".into());
    let script = format!("printf '\\n{ENV_MARK}\\n'; exec /usr/bin/env -0");
    let mut cmd = Command::new(&shell);
    cmd.args(["-ilc", &script]).current_dir(home());
    // a startup file that waits for input or starts tmux must not hold Tokenkiln up
    output_within(&mut cmd, Duration::from_secs(5))
        .map(|o| parse_env_dump(&o.stdout))
        .unwrap_or_default()
}

/// Extra variables for every Tokscale run (none on Windows, where apps get the user's variables).
fn agent_env() -> &'static [(String, String)] {
    static ENV: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    ENV.get_or_init(|| {
        #[cfg(unix)]
        {
            missing_env(&read_shell_env(), &|k| std::env::var(k).ok())
        }
        #[cfg(not(unix))]
        {
            Vec::new()
        }
    })
}

/// PATH as Tokscale sees it: this process's, plus the shell's folders on macOS and Linux.
fn agent_path() -> Option<std::ffi::OsString> {
    agent_env()
        .iter()
        .find(|(k, _)| k == "PATH")
        .map(|(_, v)| v.into())
        .or_else(|| std::env::var_os("PATH"))
}

/// A variable as Tokscale will see it: the process's own, else the one read from the user's shell.
fn agent_var(key: &str) -> Option<String> {
    std::env::var(key).ok().or_else(|| {
        agent_env()
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
    })
}

/* ---------- model prices ---------- */

/// Tokscale's price lists. It knows only Claude's prices by heart and Tokenkiln runs it offline,
/// so the app ships these lists (scripts/fetch_tokscale.py) and puts them where Tokscale reads them.
const PRICING: [&str; 3] = [
    "pricing-litellm.json",
    "pricing-models-dev.json",
    "pricing-openrouter.json",
];

/// Tokscale's cache folder: `get_config_dir()/cache` in Tokscale's paths.rs.
fn tokscale_cache_dir(var: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    if let Some(dir) = var("TOKSCALE_CONFIG_DIR").filter(|d| !d.is_empty()) {
        return Some(PathBuf::from(dir).join("cache"));
    }
    let config = if cfg!(target_os = "macos") {
        home().join(".config")
    } else if cfg!(windows) {
        PathBuf::from(var("APPDATA")?)
    } else {
        var("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|d| d.is_absolute())
            .unwrap_or_else(|| home().join(".config"))
    };
    Some(config.join("tokscale").join("cache"))
}

/// When Tokscale fetched a price list: the "timestamp" that opens the file.
fn pricing_stamp(path: &Path) -> Option<u64> {
    use std::io::Read;
    let mut head = [0u8; 64];
    let n = std::fs::File::open(path).ok()?.read(&mut head).ok()?;
    let text = String::from_utf8_lossy(&head[..n]);
    let rest = text.strip_prefix("{\"timestamp\":")?;
    let end = rest.find(|c: char| !c.is_ascii_digit())?;
    rest[..end].parse().ok()
}

/// Copies each bundled price list into Tokscale's cache when the cache has none or an older one.
/// Lists that Tokscale fetched itself and are newer stay as they are. Returns how many were copied.
fn seed_pricing(bundled: &Path, cache: &Path) -> usize {
    let mut copied = 0;
    for name in PRICING {
        let src = bundled.join(name);
        let Some(new) = pricing_stamp(&src) else {
            continue;
        };
        let dst = cache.join(name);
        if pricing_stamp(&dst).is_some_and(|old| old >= new) {
            continue;
        }
        let tmp = cache.join(format!("{name}.tokenkiln"));
        let ok = std::fs::create_dir_all(cache).is_ok()
            && std::fs::copy(&src, &tmp).is_ok()
            && std::fs::rename(&tmp, &dst).is_ok();
        if ok {
            copied += 1;
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    }
    copied
}

/// When the oldest of Tokscale's price lists was fetched, in seconds. None when one is missing.
fn prices_stamp(cache: &Path) -> Option<u64> {
    PRICING
        .iter()
        .map(|name| pricing_stamp(&cache.join(name)))
        .min()?
}

/// Has Tokscale download the public price lists again (LiteLLM, OpenRouter and models.dev).
/// The interface asks for it once a week while the setting is on, or when you press the button.
/// Nothing about the usage is sent, and a list that cannot be downloaded stays as it was.
#[tauri::command]
async fn update_prices() -> Result<Option<u64>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        let mut cmd = tokscale_cmd()?;
        cmd.args(["pricing", "refresh", "--no-spinner"]);
        let out = output_within(&mut cmd, Duration::from_secs(120));
        if !out.is_ok_and(|o| o.status.success()) {
            return Err(
                "Could not download every price list. The previous ones stay in use.".into(),
            );
        }
        Ok(tokscale_cache_dir(&agent_var).and_then(|c| prices_stamp(&c)))
    })
    .await
    .map_err(|e| e.to_string())?
}

/// The bundled Tokscale, with the user's shell variables.
fn tokscale_cmd() -> Result<Command, String> {
    let mut cmd = quiet(&tokscale_path()?);
    cmd.envs(agent_env().iter().map(|(k, v)| (k, v)))
        .current_dir(home());
    Ok(cmd)
}

fn tokscale(args: &[&str]) -> Result<Value, String> {
    // the first reading of years of logs can take minutes on a slow disk
    let mut cmd = tokscale_cmd()?;
    cmd.args(args).args(["--offline", "--no-spinner"]);
    let out = output_within(&mut cmd, Duration::from_secs(600))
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

/// Days since 1970-01-01 for a "YYYY-MM-DD" date (days_from_civil), to tell neighbouring days apart.
fn day_number(date: &str) -> Option<i64> {
    let mut it = date.splitn(3, '-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (it.next()??, it.next()??, it.next()??);
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

/// Account tokens that the local Codex logs lack, per day.
/// The account cuts days in its own time zone, so work near midnight can land a day earlier or later
/// than in the local logs: a surplus on one day is first set against a shortfall on the next or the
/// previous day, and only what is left counts as cloud usage.
fn cloud_extra(
    account: &BTreeMap<String, i64>,
    local: &BTreeMap<String, i64>,
) -> BTreeMap<String, i64> {
    let dates: std::collections::BTreeSet<&String> = account.keys().chain(local.keys()).collect();
    let dates: Vec<&String> = dates.into_iter().collect();
    let mut diff: Vec<i64> = dates
        .iter()
        .map(|d| account.get(*d).copied().unwrap_or(0) - local.get(*d).copied().unwrap_or(0))
        .collect();
    for i in 1..dates.len() {
        let next_day = match (day_number(dates[i - 1]), day_number(dates[i])) {
            (Some(a), Some(b)) => b - a == 1,
            _ => false,
        };
        if next_day && (diff[i - 1] > 0) != (diff[i] > 0) && diff[i - 1] != 0 && diff[i] != 0 {
            let m = diff[i - 1].abs().min(diff[i].abs());
            diff[i - 1] -= m * diff[i - 1].signum();
            diff[i] -= m * diff[i].signum();
        }
    }
    dates
        .into_iter()
        .zip(diff)
        .filter(|(d, x)| *x > 0 && account.contains_key(*d))
        .map(|(d, x)| (d.clone(), x))
        .collect()
}

/// Days with cost per "client:model", plus hourly cost for the today view.
/// `cloud` holds Codex account tokens per day; what local logs lack shows up as `cloud.codex`.
fn build(graph: &Value, hourly: &Value, cloud: Option<&BTreeMap<String, i64>>) -> Value {
    let contributions = arr(graph, "contributions");
    let mut days: Vec<Value> = contributions
        .iter()
        .map(|c| {
            let (mut by_model, mut tokens_by, mut tok_by_model) =
                (Map::new(), Map::new(), Map::new());
            for cl in arr(c, "clients") {
                let key = format!("{}:{}", s(cl, "client"), s(cl, "modelId"));
                let prev = by_model.get(&key).and_then(Value::as_f64).unwrap_or(0.0);
                by_model.insert(key.clone(), json!(round4(prev + num(cl, "cost"))));
                let prev = tok_by_model.get(&key).and_then(Value::as_i64).unwrap_or(0);
                tok_by_model.insert(key, json!(prev + client_tokens(cl)));
                let client = s(cl, "client").to_string();
                let prev = tokens_by.get(&client).and_then(Value::as_i64).unwrap_or(0);
                tokens_by.insert(client, json!(prev + client_tokens(cl)));
            }
            let t = c.get("totals").cloned().unwrap_or(Value::Null);
            json!({
                "date": s(c, "date"), "cost": round4(num(&t, "cost")),
                "tokens": int(&t, "tokens"), "messages": int(&t, "messages"),
                "activeMs": int(c, "activeTimeMs"), "byModel": by_model,
                "tokensBy": tokens_by, "tokByModel": tok_by_model,
            })
        })
        .collect();
    if let Some(cloud) = cloud {
        let local: BTreeMap<String, i64> = contributions
            .iter()
            .map(|c| (s(c, "date").to_string(), local_codex_tokens(c)))
            .collect();
        for (date, extra) in cloud_extra(cloud, &local) {
            match contributions.iter().position(|c| s(c, "date") == date) {
                Some(i) => {
                    days[i]["cloud"] = json!({ "codex": extra });
                    days[i]["tokens"] = json!(int(&days[i], "tokens") + extra);
                }
                None => days.push(json!({
                    "date": date, "cost": 0, "tokens": extra, "messages": 0,
                    "activeMs": 0, "byModel": {}, "tokensBy": {}, "tokByModel": {},
                    "cloud": { "codex": extra },
                })),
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
    if let Ok(mut cmd) = tokscale_cmd() {
        cmd.args(["antigravity", "sync", "--no-spinner"]);
        let _ = output_within(&mut cmd, Duration::from_secs(30));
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
    let mut cmd = quiet(Path::new("powershell.exe"));
    cmd.args([
        "-NoProfile",
        "-NonInteractive",
        "-Command",
        "(Get-AppxPackage -Name OpenAI.Codex).InstallLocation",
    ]);
    let out = output_within(&mut cmd, Duration::from_secs(20)).ok()?;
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
    let mut dirs: Vec<PathBuf> = agent_path()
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
    if let Some(p) = agent_path() {
        paths.extend(std::env::split_paths(&p));
    }
    let path = std::env::join_paths(paths).map_err(|e| e.to_string())?;
    let mut cmd = tokscale_cmd()?;
    cmd.args(["codex", "activity", "--json", "--no-spinner"])
        .env("PATH", path);
    let out = output_within(&mut cmd, Duration::from_secs(60))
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
    let prices = app.path().resource_dir().ok().map(|d| d.join("pricing"));
    tauri::async_runtime::spawn_blocking(move || {
        let lists = tokscale_cache_dir(&agent_var);
        if let (Some(bundled), Some(lists)) = (prices, &lists) {
            seed_pricing(&bundled, lists);
        }
        let mut out = read_all(codex, cache)?;
        out["prices"] = json!(lists.and_then(|l| prices_stamp(&l)));
        Ok(out)
    })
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
    // the new version must start by itself instead of waking this one
    #[cfg(not(target_os = "macos"))]
    if let Some(f) = instance_file() {
        let _ = std::fs::remove_file(f);
    }
    app.restart()
}

/* ---------- one Tokenkiln at a time (Windows and Linux) ---------- */

/// Closing the window leaves Tokenkiln in the system tray, so opening it again from its shortcut
/// must bring that window back, not start a second copy with a second icon. macOS does this itself.
/// The running copy listens on 127.0.0.1 and writes "<port> <key>" in this file. A new copy sends the
/// key there; only a running Tokenkiln knows the answer, so a leftover file is harmless.
#[cfg(not(target_os = "macos"))]
fn instance_file() -> Option<PathBuf> {
    let dir = if cfg!(windows) {
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
    } else {
        std::env::var_os("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .filter(|d| d.is_dir())
            .unwrap_or_else(|| home().join(".cache"))
    }
    .join("io.github.mitsurikan255.tokenkiln");
    std::fs::create_dir_all(&dir).ok()?;
    Some(dir.join("running"))
}

/// Asks the running copy to show its window. False when there is none.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn wake_running(file: &Path) -> bool {
    use std::io::{Read, Write};
    let Ok(text) = std::fs::read_to_string(file) else {
        return false;
    };
    let Some((port, key)) = text.trim().split_once(' ') else {
        return false;
    };
    let Ok(port) = port.parse::<u16>() else {
        return false;
    };
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    let Ok(mut c) = std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
        return false;
    };
    let _ = c.set_read_timeout(Some(Duration::from_secs(2)));
    let mut answer = [0u8; 9];
    c.write_all(format!("{key}\n").as_bytes()).is_ok()
        && c.read_exact(&mut answer).is_ok()
        && &answer == b"tokenkiln"
}

/// Starts answering `wake_running`, calling `show` each time another copy asks.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn answer_new_copies(file: &Path, show: impl Fn() + Send + 'static) -> std::io::Result<()> {
    use std::hash::{BuildHasher, Hasher};
    use std::io::{BufRead, BufReader, Read, Write};
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    // RandomState is seeded by the system, which is enough to tell this copy from another program
    let random = || {
        std::collections::hash_map::RandomState::new()
            .build_hasher()
            .finish()
    };
    let key = format!("{:016x}{:016x}", random(), random());
    std::fs::write(file, format!("{} {key}", listener.local_addr()?.port()))?;
    std::thread::spawn(move || {
        for mut c in listener.incoming().flatten() {
            let _ = c.set_read_timeout(Some(Duration::from_secs(2)));
            let mut line = String::new();
            let _ = BufReader::new((&c).take(64)).read_line(&mut line);
            if line.trim_end() == key {
                show();
                let _ = c.write_all(b"tokenkiln");
            }
        }
    });
    Ok(())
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

/// Every day as rows of date, agent, model, cost in US dollars and tokens, oldest first.
/// Codex cloud usage comes as model "cloud" with no cost, since the account gives no model.
fn usage_csv(days: &[Value]) -> String {
    let mut days: Vec<&Value> = days.iter().collect();
    days.sort_by(|a, b| s(a, "date").cmp(s(b, "date")));
    let mut out = String::from("date,agent,model,cost_usd,tokens\n");
    for d in days {
        let date = csv_cell(s(d, "date"));
        if let Some(models) = d.get("byModel").and_then(Value::as_object) {
            let mut keys: Vec<&String> = models.keys().collect();
            keys.sort();
            for k in keys {
                let (agent, model) = k.split_once(':').unwrap_or((k, ""));
                let cost = models[k].as_f64().unwrap_or(0.0);
                let tokens = d
                    .get("tokByModel")
                    .and_then(|t| t.get(k.as_str()))
                    .and_then(Value::as_i64)
                    .map(|t| t.to_string())
                    .unwrap_or_default();
                out += &format!(
                    "{date},{},{},{cost:.4},{tokens}\n",
                    csv_cell(agent),
                    csv_cell(model)
                );
            }
        }
        if let Some(cloud) = d.get("cloud").and_then(Value::as_object) {
            for (agent, tokens) in cloud {
                if let Some(t) = tokens.as_i64().filter(|t| *t > 0) {
                    out += &format!("{date},{},cloud,,{t}\n", csv_cell(agent));
                }
            }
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
            // elsewhere a left click opens the menu
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = e
            {
                if cfg!(windows) {
                    show_main(tray.app_handle());
                }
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
    #[cfg(not(target_os = "macos"))]
    let instance = instance_file();
    #[cfg(not(target_os = "macos"))]
    if instance.as_deref().is_some_and(wake_running) {
        return;
    }
    // read the shell's variables while the window opens, not when the first reading needs them
    std::thread::spawn(agent_env);
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(TrayState::default())
        .invoke_handler(tauri::generate_handler![
            load_usage,
            update_prices,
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
    #[cfg(not(target_os = "macos"))]
    if let Some(file) = instance {
        let handle = app.handle().clone();
        let _ = answer_new_copies(&file, move || {
            let h = handle.clone();
            let _ = handle.run_on_main_thread(move || show_main(&h));
        });
    }
    // The page's own timers stop when the window is closed for a while (macOS pauses it), which would
    // freeze today's spend in the menu bar. This clock wakes the page to refresh when it is time.
    let clock = app.handle().clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(30));
        let _ = clock.emit("tick", ());
    });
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

    #[cfg(unix)]
    #[test]
    fn output_within_never_waits_for_good() {
        let sh = |script: &str, secs| {
            let t = Instant::now();
            let out = output_within(
                Command::new("/bin/sh").args(["-c", script]),
                Duration::from_secs(secs),
            );
            (out, t.elapsed())
        };
        // a background process keeps the output open after the program ends
        let (out, took) = sh("sleep 15 & printf done", 10);
        assert_eq!(out.unwrap().stdout, b"done");
        assert!(took < Duration::from_secs(8), "waited {took:?}");
        // a program that hangs is stopped
        let (out, took) = sh("exec sleep 15", 1);
        assert_eq!(out.unwrap_err().kind(), std::io::ErrorKind::TimedOut);
        assert!(took < Duration::from_secs(8), "waited {took:?}");
        // more output than a pipe holds arrives whole, with the exit code
        let (out, _) = sh("head -c 3000000 /dev/zero; echo oops >&2; exit 3", 10);
        let out = out.unwrap();
        assert_eq!(out.stdout.len(), 3_000_000);
        assert_eq!(out.stderr, b"oops\n");
        assert_eq!(out.status.code(), Some(3));
    }

    #[test]
    fn a_second_copy_wakes_the_first() {
        let dir = std::env::temp_dir().join(format!("tokenkiln-instance-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("running");
        assert!(!wake_running(&file), "no file, no running copy");
        // left behind by a copy that is gone, with its port now used by another program
        let other = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let port = other.local_addr().unwrap().port();
        std::fs::write(&file, format!("{port} old")).unwrap();
        let t = std::thread::spawn(move || drop(other.accept()));
        assert!(!wake_running(&file));
        t.join().unwrap();
        assert!(!wake_running(&file), "nobody listens any more");

        let (tx, rx) = std::sync::mpsc::channel();
        answer_new_copies(&file, move || tx.send(()).unwrap()).unwrap();
        assert!(wake_running(&file));
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok());
        // a wrong key gets no answer and shows nothing
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, format!("{} nope", text.split(' ').next().unwrap())).unwrap();
        assert!(!wake_running(&file));
        assert!(rx.try_recv().is_err());
        std::fs::remove_dir_all(&dir).unwrap();
    }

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
        // 50 more than the local logs, less the 20 the next day is short of
        assert_eq!(d[1]["cloud"]["codex"], 30);
        assert_eq!(d[1]["tokens"], 530);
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
            "date,agent,model,cost_usd,tokens\n\
             2026-12-01,claude,opus-5,0.1235,\n\
             2026-12-02,claude,opus-5,2.2500,\n\
             2026-12-02,codex,gpt-6,1.5000,\n"
        );
    }

    #[test]
    fn csv_has_tokens_and_cloud_rows() {
        let days = vec![json!({"date":"2026-12-01","byModel":{"codex:gpt-6":1.5},
            "tokByModel":{"codex:gpt-6":1200},"cloud":{"codex":5000}})];
        assert_eq!(
            usage_csv(&days),
            "date,agent,model,cost_usd,tokens\n\
             2026-12-01,codex,gpt-6,1.5000,1200\n\
             2026-12-01,codex,cloud,,5000\n"
        );
    }

    #[test]
    fn shell_env_dump_skips_startup_noise() {
        let dump = b"Welcome!\n__TOKENKILN_ENV__\nCODEX_HOME=/data/codex\0PATH=/opt/bin:/usr/bin\0EMPTY=\0SHLVL=2\0";
        let env = parse_env_dump(dump);
        assert_eq!(env[0], ("CODEX_HOME".into(), "/data/codex".into()));
        assert_eq!(env.len(), 4);
        assert!(parse_env_dump(b"no marker here").is_empty());
    }

    #[test]
    fn only_missing_shell_variables_are_added() {
        let shell: Vec<(String, String)> = [
            ("CODEX_HOME", "/data/codex"),
            ("HOME", "/Users/x"),
            ("SHLVL", "2"),
            ("DYLD_INSERT_LIBRARIES", "/x"),
            ("PATH", "/opt/homebrew/bin:/usr/bin"),
        ]
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
        let current = |k: &str| match k {
            "HOME" => Some("/Users/x".to_string()),
            "PATH" => Some("/usr/bin:/bin".to_string()),
            _ => None,
        };
        let out = missing_env(&shell, &current);
        assert_eq!(
            out,
            vec![
                ("CODEX_HOME".to_string(), "/data/codex".to_string()),
                (
                    "PATH".to_string(),
                    "/usr/bin:/bin:/opt/homebrew/bin".to_string()
                ),
            ]
        );
    }

    /// Runs the real login shell; `cargo test -- --ignored` on a Mac or Linux machine.
    #[cfg(unix)]
    #[test]
    #[ignore]
    fn reads_the_login_shell() {
        let env = read_shell_env();
        assert!(env.iter().any(|(k, _)| k == "HOME"), "{env:?}");
        assert!(env.iter().any(|(k, _)| k == "PATH"));
    }

    #[test]
    fn bundled_prices_fill_in_but_never_replace_newer_ones() {
        let root = std::env::temp_dir().join(format!("tokenkiln-prices-{}", std::process::id()));
        let (bundled, cache) = (root.join("bundled"), root.join("config").join("cache"));
        std::fs::create_dir_all(&bundled).unwrap();
        for name in PRICING {
            std::fs::write(bundled.join(name), r#"{"timestamp":200,"data":{}}"#).unwrap();
        }
        // a new computer: no cache at all
        assert_eq!(seed_pricing(&bundled, &cache), 3);
        assert_eq!(pricing_stamp(&cache.join(PRICING[0])), Some(200));
        assert_eq!(seed_pricing(&bundled, &cache), 0);
        // the user's own Tokscale fetched newer prices for one list, and an older one for another
        std::fs::write(cache.join(PRICING[1]), r#"{"timestamp":300,"data":{}}"#).unwrap();
        std::fs::write(cache.join(PRICING[2]), r#"{"timestamp":100,"data":{}}"#).unwrap();
        assert_eq!(seed_pricing(&bundled, &cache), 1);
        assert_eq!(pricing_stamp(&cache.join(PRICING[1])), Some(300));
        assert_eq!(pricing_stamp(&cache.join(PRICING[2])), Some(200));
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn prices_are_as_old_as_the_oldest_list() {
        let dir = std::env::temp_dir().join(format!("tokenkiln-stamp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(prices_stamp(&dir), None);
        for (name, t) in PRICING.iter().zip([300, 100, 200]) {
            assert_eq!(prices_stamp(&dir), None, "a list is still missing");
            let text = format!("{{\"timestamp\":{t},\"data\":{{}}}}");
            std::fs::write(dir.join(name), text).unwrap();
        }
        assert_eq!(prices_stamp(&dir), Some(100));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn tokscale_cache_dir_follows_tokscale() {
        let set = |k: &str| match k {
            "TOKSCALE_CONFIG_DIR" => Some("/data/tk".to_string()),
            _ => None,
        };
        assert_eq!(
            tokscale_cache_dir(&set),
            Some(PathBuf::from("/data/tk").join("cache"))
        );
        let unset = |k: &str| match k {
            "TOKSCALE_CONFIG_DIR" => Some(String::new()),
            "APPDATA" => Some(r"C:\Users\x\AppData\Roaming".to_string()),
            _ => None,
        };
        let dir = tokscale_cache_dir(&unset).unwrap();
        assert!(
            dir.ends_with(Path::new("tokscale").join("cache")),
            "{dir:?}"
        );
        #[cfg(target_os = "macos")]
        assert_eq!(dir, home().join(".config/tokscale/cache"));
    }

    #[test]
    fn day_numbers_follow_the_calendar() {
        assert_eq!(day_number("1970-01-01"), Some(0));
        assert_eq!(
            day_number("2026-03-01").unwrap() - day_number("2026-02-28").unwrap(),
            1
        );
        assert_eq!(
            day_number("2025-01-01").unwrap() - day_number("2024-12-31").unwrap(),
            1
        );
        assert_eq!(day_number("nope"), None);
    }

    #[test]
    fn cloud_extra_nets_neighbouring_days() {
        let m = |v: &[(&str, i64)]| -> BTreeMap<String, i64> {
            v.iter().map(|(d, x)| (d.to_string(), *x)).collect()
        };
        // 30 tokens slipped from the 2nd into the 1st across midnight: nothing is cloud
        let account = m(&[("2026-12-01", 130), ("2026-12-02", 70)]);
        let local = m(&[("2026-12-01", 100), ("2026-12-02", 100)]);
        assert!(cloud_extra(&account, &local).is_empty());
        // a real cloud day stays whole, and days two apart are not netted
        let account = m(&[("2026-12-01", 500), ("2026-12-03", 10)]);
        let local = m(&[("2026-12-03", 60)]);
        assert_eq!(cloud_extra(&account, &local), m(&[("2026-12-01", 500)]));
        // only cloud, no local logs at all
        let account = m(&[("2026-12-05", 9)]);
        assert_eq!(cloud_extra(&account, &BTreeMap::new()), account);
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
