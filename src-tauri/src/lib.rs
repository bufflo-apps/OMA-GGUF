use gguf_core::*;
use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{LogicalPosition, LogicalSize, Manager};

struct Server {
    child: Option<Child>,
    model_path: String,
    alias: String,
    backend: String,
    port: u32,
}

struct State {
    store: Store,
    dir: PathBuf,
    server: Server,
    logs: Arc<Mutex<Vec<String>>>,
    last_pos_save_ms: u128,
}

impl State {
    fn store_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }
    fn save(&self) {
        let _ = self.store.save(&self.store_path());
    }
    fn log(&self, line: String) {
        push_log(&self.logs, line);
    }
}

fn push_log(logs: &Arc<Mutex<Vec<String>>>, line: String) {
    if let Ok(mut v) = logs.lock() {
        v.push(line);
        if v.len() > 2000 {
            let drop = v.len() - 2000;
            v.drain(..drop);
        }
    }
}

fn data_dir() -> PathBuf {
    // Linux: ~/.local/share/bufflogguf, Windows: %APPDATA%\bufflogguf
    #[cfg(windows)]
    {
        if let Ok(appdata) = std::env::var("APPDATA") {
            return PathBuf::from(appdata).join("bufflogguf");
        }
    }
    #[cfg(not(windows))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return PathBuf::from(xdg).join("bufflogguf");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local/share/bufflogguf");
        }
    }
    PathBuf::from(".bufflogguf")
}

#[derive(Serialize)]
struct InitInfo {
    store: Store,
    ram_bytes: u64,
    os: String,
    data_dir: String,
}

#[tauri::command]
fn get_init(state: tauri::State<Mutex<State>>) -> InitInfo {
    let st = state.lock().unwrap();
    InitInfo {
        store: st.store.clone(),
        ram_bytes: total_ram_bytes(),
        os: std::env::consts::OS.to_string(),
        data_dir: st.dir.to_string_lossy().to_string(),
    }
}

#[tauri::command]
fn save_store(state: tauri::State<Mutex<State>>, store: Store) {
    let mut st = state.lock().unwrap();
    // mini window state is owned by set_mini_mode / the move handler;
    // a whole-store save from the page must not roll it back
    let keep = (
        st.store.mini, st.store.mini_always_on_top,
        st.store.mini_x, st.store.mini_y, st.store.mini_w, st.store.mini_h,
        st.store.normal_x, st.store.normal_y, st.store.normal_w, st.store.normal_h,
    );
    st.store = store;
    (st.store.mini, st.store.mini_always_on_top,
     st.store.mini_x, st.store.mini_y, st.store.mini_w, st.store.mini_h,
     st.store.normal_x, st.store.normal_y, st.store.normal_w, st.store.normal_h) = keep;
    st.save();
}

// ---------- v3 mini window: bookmark tree only, no title bar ----------
fn apply_mini(window: &tauri::WebviewWindow, st: &Store) {
    let _ = window.set_decorations(false);
    let (dw, dh) = mini_size(st.normal_w.unwrap_or(1440.0), st.normal_h.unwrap_or(920.0));
    let _ = window.set_min_size(Some(LogicalSize::new(300.0, 340.0)));
    let _ = window.set_size(LogicalSize::new(st.mini_w.unwrap_or(dw), st.mini_h.unwrap_or(dh)));
    if let (Some(x), Some(y)) = (st.mini_x, st.mini_y) {
        let _ = window.set_position(LogicalPosition::new(x as f64, y as f64));
    }
    let _ = window.set_always_on_top(st.mini_always_on_top);
}

fn apply_normal(window: &tauri::WebviewWindow, st: &Store) {
    let _ = window.set_decorations(true);
    let _ = window.set_always_on_top(false);
    let _ = window.set_min_size(Some(LogicalSize::new(320.0, 240.0)));
    let _ = window.set_size(LogicalSize::new(
        st.normal_w.unwrap_or(1440.0),
        st.normal_h.unwrap_or(920.0),
    ));
    if let (Some(x), Some(y)) = (st.normal_x, st.normal_y) {
        let _ = window.set_position(LogicalPosition::new(x as f64, y as f64));
    }
    let _ = window.set_min_size(Some(LogicalSize::new(980.0, 640.0)));
}

/// Current window position/size in logical units.
fn window_geometry(window: &tauri::WebviewWindow) -> Option<(i32, i32, f64, f64)> {
    let scale = window.scale_factor().unwrap_or(1.0);
    let pos = window.outer_position().ok()?;
    let size = window.inner_size().ok()?;
    Some((
        (pos.x as f64 / scale).round() as i32,
        (pos.y as f64 / scale).round() as i32,
        size.width as f64 / scale,
        size.height as f64 / scale,
    ))
}

#[tauri::command]
fn set_mini_mode(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Mutex<State>>,
    mini: bool,
) -> Store {
    let mut st = state.lock().unwrap();
    // remember the geometry of the mode we are leaving
    if let Some((x, y, w, h)) = window_geometry(&window) {
        if st.store.mini {
            st.store.mini_x = Some(x);
            st.store.mini_y = Some(y);
            st.store.mini_w = Some(w);
            st.store.mini_h = Some(h);
        } else {
            st.store.normal_x = Some(x);
            st.store.normal_y = Some(y);
            st.store.normal_w = Some(w);
            st.store.normal_h = Some(h);
        }
    }
    st.store.mini = mini;
    let store = st.store.clone();
    st.save();
    drop(st);
    if mini {
        apply_mini(&window, &store);
    } else {
        apply_normal(&window, &store);
    }
    store
}

#[tauri::command]
fn set_mini_always_on_top(
    window: tauri::WebviewWindow,
    state: tauri::State<'_, Mutex<State>>,
    enabled: bool,
) -> Store {
    let mut st = state.lock().unwrap();
    st.store.mini_always_on_top = enabled;
    let store = st.store.clone();
    st.save();
    drop(st);
    if store.mini {
        let _ = window.set_always_on_top(enabled);
    }
    store
}

#[tauri::command]
fn scan(dir: String) -> Vec<Model> {
    scan_models(std::path::Path::new(&dir))
}

#[tauri::command]
fn subdirs(dir: String) -> Vec<String> {
    list_subdirs(std::path::Path::new(&dir))
}

#[tauri::command]
fn home_dir() -> String {
    #[cfg(windows)]
    {
        std::env::var("USERPROFILE").unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        std::env::var("HOME").unwrap_or_default()
    }
}

/// Run `<program> --version` (fallback --help) and return the first lines.
#[tauri::command]
fn check_version(program: String) -> Result<String, String> {
    if program.trim().is_empty() {
        return Err("empty path".into());
    }
    for flag in ["--version", "--help"] {
        match Command::new(&program).arg(flag).output() {
            Ok(out) => {
                let text = format!(
                    "{}{}",
                    String::from_utf8_lossy(&out.stdout),
                    String::from_utf8_lossy(&out.stderr)
                );
                let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty()).take(3).collect();
                if !lines.is_empty() {
                    return Ok(lines.join("\n"));
                }
            }
            Err(e) => return Err(format!("cannot run: {e}")),
        }
    }
    Err("no version output".into())
}

/// Find llama-server inside a folder (folder itself, then one level down).
#[tauri::command]
fn find_llama_server_in_dir(dir: String) -> Result<String, String> {
    let path = std::path::Path::new(dir.trim());
    if dir.trim().is_empty() {
        return Err("empty folder".into());
    }
    if !path.exists() {
        return Err(format!("folder not found: {}", dir.trim()));
    }
    find_llama_server(path)
        .map(|p| p.to_string_lossy().to_string())
        .ok_or_else(|| format!("no {} in {} or its sub-folders", default_server_name(), dir.trim()))
}

#[derive(Serialize)]
struct PortInfo {
    free: bool,
    suggested: Option<u32>,
}

#[tauri::command]
fn check_port(port: u32) -> PortInfo {
    PortInfo { free: port_free(port), suggested: find_free_port(port) }
}

#[derive(Serialize)]
struct Estimate {
    estimate_bytes: u64,
    ram_bytes: u64,
    over_ram: bool,
}

#[tauri::command]
fn estimate(model_size_bytes: u64, options: Options) -> Estimate {
    let est = estimate_memory_bytes(model_size_bytes, &options);
    let ram = total_ram_bytes();
    Estimate { estimate_bytes: est, ram_bytes: ram, over_ram: ram > 0 && est > ram * 9 / 10 }
}

#[tauri::command]
fn recommend_options(model_size_bytes: u64, mode: String) -> Options {
    recommend(model_size_bytes, total_ram_bytes(), &mode)
}

#[tauri::command]
fn preview_command(program: String, model_path: String, alias: String, options: Options, host: String, port: u32, backend: String, models_dir: String) -> String {
    let args = if backend == "router" {
        build_router_args(&models_dir, &options, &host, port)
    } else {
        build_args(&model_path, &alias, &options, &host, port)
    };
    command_string(if program.is_empty() { default_server_name() } else { &program }, &args)
}

#[derive(Serialize, Clone)]
struct ServerStatus {
    running: bool,
    model_path: String,
    alias: String,
    backend: String,
    port: u32,
}

fn status_of(st: &mut State) -> ServerStatus {
    let mut running = false;
    if let Some(child) = st.server.child.as_mut() {
        match child.try_wait() {
            Ok(Some(status)) => {
                st.log(format!("[app] server exited: {status}"));
                st.server.child = None;
            }
            Ok(None) => running = true,
            Err(_) => st.server.child = None,
        }
    }
    ServerStatus {
        running,
        model_path: st.server.model_path.clone(),
        alias: st.server.alias.clone(),
        backend: st.server.backend.clone(),
        port: st.server.port,
    }
}

#[tauri::command]
fn server_status(state: tauri::State<Mutex<State>>) -> ServerStatus {
    let mut st = state.lock().unwrap();
    status_of(&mut st)
}

fn kill_child(child: &mut Child) {
    // graceful first, then force; OS-specific
    #[cfg(windows)]
    {
        let _ = Command::new("taskkill").args(["/PID", &child.id().to_string(), "/T", "/F"]).output();
    }
    #[cfg(not(windows))]
    {
        let _ = Command::new("kill").args(["-TERM", &child.id().to_string()]).output();
        for _ in 0..30 {
            if matches!(child.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let _ = child.kill();
    }
    let _ = child.wait();
}

#[tauri::command]
fn stop_server(state: tauri::State<Mutex<State>>) -> ServerStatus {
    let mut st = state.lock().unwrap();
    if let Some(mut child) = st.server.child.take() {
        st.log("[app] stopping server".into());
        kill_child(&mut child);
        st.log("[app] server stopped".into());
    }
    status_of(&mut st)
}

#[tauri::command]
fn start_server(
    state: tauri::State<Mutex<State>>,
    program: String,
    model_path: String,
    alias: String,
    options: Options,
    host: String,
    port: u32,
    backend: String,
    models_dir: String,
) -> Result<ServerStatus, String> {
    let mut st = state.lock().unwrap();
    // one-click switch: stop whatever is running first
    if let Some(mut child) = st.server.child.take() {
        st.log("[app] stopping previous server".into());
        kill_child(&mut child);
    }
    let prog = if program.trim().is_empty() {
        default_server_name().to_string()
    } else {
        program.clone()
    };
    let args = if backend == "router" {
        build_router_args(&models_dir, &options, &host, port)
    } else {
        if !std::path::Path::new(&model_path).exists() {
            return Err(format!("model file not found: {model_path}"));
        }
        build_args(&model_path, &alias, &options, &host, port)
    };
    st.log(format!("[app] run: {}", command_string(&prog, &args)));
    let mut cmd = Command::new(&prog);
    cmd.args(&args).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().map_err(|e| format!("cannot start {prog}: {e}"))?;
    let logs = st.logs.clone();
    if let Some(out) = child.stdout.take() {
        let logs2 = logs.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(out).lines().map_while(Result::ok) {
                push_log(&logs2, line);
            }
        });
    }
    if let Some(err) = child.stderr.take() {
        let logs2 = logs.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(err).lines().map_while(Result::ok) {
                push_log(&logs2, line);
            }
        });
    }
    st.server = Server { child: Some(child), model_path, alias, backend, port };
    Ok(status_of(&mut st))
}

#[tauri::command]
fn get_logs(state: tauri::State<Mutex<State>>, since: usize) -> (Vec<String>, usize) {
    let st = state.lock().unwrap();
    let v = st.logs.lock().unwrap();
    if since >= v.len() {
        return (Vec::new(), v.len());
    }
    (v[since..].to_vec(), v.len())
}

#[tauri::command]
fn clear_logs(state: tauri::State<Mutex<State>>) {
    let st = state.lock().unwrap();
    st.logs.lock().unwrap().clear();
}

pub fn run() {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    let store = Store::load(&dir.join("settings.json"));
    let state = State {
        store,
        dir,
        server: Server { child: None, model_path: String::new(), alias: String::new(), backend: String::new(), port: 0 },
        logs: Arc::new(Mutex::new(Vec::new())),
        last_pos_save_ms: 0,
    };
    let initial_store = state.store.clone();
    tauri::Builder::default()
        .manage(Mutex::new(state))
        .invoke_handler(tauri::generate_handler![
            get_init,
            save_store,
            scan,
            subdirs,
            home_dir,
            check_version,
            find_llama_server_in_dir,
            check_port,
            estimate,
            recommend_options,
            preview_command,
            server_status,
            start_server,
            stop_server,
            get_logs,
            clear_logs,
            set_mini_mode,
            set_mini_always_on_top
        ])
        .setup(move |app| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_title("OMA-GGUF");
                // restore saved mini/normal window state
                if initial_store.mini {
                    apply_mini(&window, &initial_store);
                } else if initial_store.normal_w.is_some() {
                    apply_normal(&window, &initial_store);
                }
                // remember where the window was dragged to (throttled)
                let handle = app.handle().clone();
                let win = window.clone();
                window.on_window_event(move |event| {
                    let moved = matches!(event, tauri::WindowEvent::Moved(_));
                    let resized = matches!(event, tauri::WindowEvent::Resized(_));
                    if !moved && !resized {
                        return;
                    }
                    let now_ms = std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    let state = handle.state::<Mutex<State>>();
                    let mut st = state.lock().unwrap();
                    if now_ms.saturating_sub(st.last_pos_save_ms) < 500 {
                        return;
                    }
                    if let Some((x, y, w, h)) = window_geometry(&win) {
                        if st.store.mini {
                            st.store.mini_x = Some(x);
                            st.store.mini_y = Some(y);
                            st.store.mini_w = Some(w);
                            st.store.mini_h = Some(h);
                        } else {
                            st.store.normal_x = Some(x);
                            st.store.normal_y = Some(y);
                            st.store.normal_w = Some(w);
                            st.store.normal_h = Some(h);
                        }
                        st.last_pos_save_ms = now_ms;
                        st.save();
                    }
                });
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running OMA-GGUF");
}
