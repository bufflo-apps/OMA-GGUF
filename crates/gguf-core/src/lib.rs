//! OMA-GGUF core: gguf scanning, filename parsing, presets,
//! llama-server argument building, recommendations, port/memory checks.
//! No GUI dependency so it can be unit-tested anywhere (Linux/Windows).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::TcpListener;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Model {
    pub name: String,
    pub file_name: String,
    pub path: String,
    pub size_bytes: u64,
    pub quant: String,
    pub arch: String,
    pub alias: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Options {
    pub context: u32,
    pub parallel: u32,
    pub batch: u32,
    pub ubatch: u32,
    pub gpu_layers: String, // "auto" or number as text
    pub cpu_moe: u32,
    pub kv_k: String,
    pub kv_v: String,
    pub flash_attn: String, // auto/on/off
    pub threads: u32,       // 0 = auto (omit flag)
    pub load_mode: String,  // mmap / none / mlock
    pub port: u32,          // 0 = use global port
    pub split_mode: String, // "" / layer / row / none
    pub memory_fit: String, // on/off/""
    pub fit_target_mib: u32,
    pub fit_min_ctx: u32,
    pub extra_args: String,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            context: 32768,
            parallel: 1,
            batch: 512,
            ubatch: 128,
            gpu_layers: "auto".into(),
            cpu_moe: 0,
            kv_k: "q8_0".into(),
            kv_v: "q8_0".into(),
            flash_attn: "auto".into(),
            threads: 0,
            load_mode: "mmap".into(),
            port: 0,
            split_mode: String::new(),
            memory_fit: "on".into(),
            fit_target_mib: 2048,
            fit_min_ctx: 4096,
            extra_args: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Preset {
    pub name: String,
    pub options: Options,
}

/// Everything persisted to disk (settings.json in the app data folder).
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Store {
    pub model_dir: String,
    pub recent_dirs: Vec<String>,
    pub auto_scan: bool,
    pub show_hidden: bool,
    pub hidden: Vec<String>, // model paths
    pub llama_server: String,
    /// folder containing llama-server (searched for the executable)
    pub llama_server_dir: String,
    pub llama_swap: String,
    pub backend: String, // single / router / swap
    pub host: String,
    pub port: u32,
    pub theme: String,
    pub lang: String,
    pub use_common: bool,
    pub common: Options,
    /// model path -> presets for that model
    pub presets: HashMap<String, Vec<Preset>>,
    /// model path -> last used options for that model
    pub last_options: HashMap<String, Options>,
    pub selected_model: String,
    // v3 mini window (missing in old settings.json -> defaults below)
    pub mini: bool,
    #[serde(default = "default_true")]
    pub mini_always_on_top: bool,
    pub mini_x: Option<i32>,
    pub mini_y: Option<i32>,
    pub mini_w: Option<f64>,
    pub mini_h: Option<f64>,
    pub normal_x: Option<i32>,
    pub normal_y: Option<i32>,
    pub normal_w: Option<f64>,
    pub normal_h: Option<f64>,
}

fn default_true() -> bool { true }

/// Mini window size from the normal window size: narrow bookmark column,
/// tall enough for the tree + stop button, clamped to a usable range.
pub fn mini_size(normal_w: f64, normal_h: f64) -> (f64, f64) {
    ((normal_w * 0.28).clamp(320.0, 400.0).round(), (normal_h * 0.55).clamp(380.0, 600.0).round())
}

impl Store {
    pub fn new_default() -> Self {
        Store {
            auto_scan: true,
            backend: "single".into(),
            host: "127.0.0.1".into(),
            port: 8081,
            theme: "black".into(),
            lang: "en".into(),
            mini_always_on_top: true,
            common: Options::default(),
            ..Default::default()
        }
    }
    pub fn load(path: &Path) -> Store {
        match std::fs::read_to_string(path) {
            Ok(t) => serde_json::from_str(&t).unwrap_or_else(|_| Store::new_default()),
            Err(_) => Store::new_default(),
        }
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // write to temp then rename so a crash cannot corrupt the store
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self).unwrap_or_default())?;
        std::fs::rename(&tmp, path)
    }
    /// Add or replace a preset (same model + same name replaces).
    pub fn upsert_preset(&mut self, model_path: &str, preset: Preset) {
        let list = self.presets.entry(model_path.to_string()).or_default();
        if let Some(slot) = list.iter_mut().find(|p| p.name == preset.name) {
            *slot = preset;
        } else {
            list.push(preset);
        }
    }
    pub fn delete_preset(&mut self, model_path: &str, name: &str) {
        if let Some(list) = self.presets.get_mut(model_path) {
            list.retain(|p| p.name != name);
        }
    }
}

/// Quantization tag from a gguf file name, e.g. Q4_K_M, Q8_0, IQ3_XS, F16.
pub fn parse_quant(file_name: &str) -> String {
    let upper = file_name.to_uppercase();
    // longest-first so Q4_K_M wins over Q4_K, UD-Q4_K_XL style included
    let known = [
        "Q2_K", "Q3_K_S", "Q3_K_M", "Q3_K_L", "Q4_0", "Q4_1", "Q4_K_S", "Q4_K_M",
        "Q4_K_XL", "Q5_0", "Q5_1", "Q5_K_S", "Q5_K_M", "Q6_K", "Q8_0", "Q8_1",
        "IQ1_S", "IQ1_M", "IQ2_XXS", "IQ2_XS", "IQ2_S", "IQ2_M", "IQ3_XXS",
        "IQ3_XS", "IQ3_S", "IQ3_M", "IQ4_XS", "IQ4_NL", "BF16", "F16", "F32",
        "MXFP4", "Q4_K", "Q5_K", "Q3_K",
    ];
    let mut best: Option<&str> = None;
    for q in known {
        if upper.contains(q) && best.map_or(true, |b| q.len() > b.len()) {
            best = Some(q);
        }
    }
    best.unwrap_or("").to_string()
}

/// Architecture guess from the file name (display only, never used to run).
pub fn guess_arch(file_name: &str) -> String {
    let l = file_name.to_lowercase();
    for (key, arch) in [
        ("exaone-4", "exaone4"), ("exaone", "exaone"), ("qwen3.8", "qwen35"),
        ("qwen3", "qwen3"), ("qwen2", "qwen2"), ("qwen", "qwen"),
        ("gemma-4", "gemma4"), ("gemma-3", "gemma3"), ("gemma", "gemma"),
        ("llama-3", "llama3"), ("llama-4", "llama4"), ("llama", "llama"),
        ("mistral", "mistral"), ("mixtral", "mixtral"), ("phi-", "phi"),
        ("deepseek", "deepseek"), ("command-r", "command-r"), ("yi-", "yi"),
        ("solar", "solar"), ("hermes", "hermes"), ("glm", "glm"),
        ("kimi", "kimi"), ("gpt-oss", "gpt-oss"), ("granite", "granite"),
    ] {
        if l.contains(key) {
            return arch.to_string();
        }
    }
    String::new()
}

/// API alias: lowercase slug of the file stem, e.g. exaone-3.5-7.8b-instruct-q4_k_m
pub fn make_alias(file_name: &str) -> String {
    let stem = file_name.strip_suffix(".gguf").or_else(|| file_name.strip_suffix(".GGUF")).unwrap_or(file_name);
    let mut out = String::new();
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
}

/// Pretty display name: file stem without quant tag, dashes to spaces.
pub fn pretty_name(file_name: &str) -> String {
    let stem = file_name.strip_suffix(".gguf").or_else(|| file_name.strip_suffix(".GGUF")).unwrap_or(file_name);
    let quant = parse_quant(file_name);
    let mut s = stem.to_string();
    if !quant.is_empty() {
        // remove the quant token (any case) and a preceding separator
        let upper = s.to_uppercase();
        if let Some(pos) = upper.rfind(&quant) {
            s.truncate(pos);
        }
    }
    s.trim_end_matches(['-', '_', ' ']).replace(['-', '_'], " ")
}

/// Recursively scan a folder for .gguf files (depth limited, symlinks not followed).
pub fn scan_models(dir: &Path) -> Vec<Model> {
    let mut out = Vec::new();
    fn walk(dir: &Path, depth: u32, out: &mut Vec<Model>) {
        if depth > 4 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        let mut items: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
        items.sort();
        for p in items {
            let Ok(md) = std::fs::symlink_metadata(&p) else { continue };
            if md.file_type().is_symlink() {
                continue;
            }
            if md.is_dir() {
                walk(&p, depth + 1, out);
            } else if p.extension().map_or(false, |e| e.eq_ignore_ascii_case("gguf")) {
                let file_name = p.file_name().unwrap_or_default().to_string_lossy().to_string();
                out.push(Model {
                    name: pretty_name(&file_name),
                    quant: parse_quant(&file_name),
                    arch: guess_arch(&file_name),
                    alias: make_alias(&file_name),
                    file_name,
                    path: p.to_string_lossy().to_string(),
                    size_bytes: md.len(),
                });
            }
        }
    }
    walk(dir, 0, &mut out);
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

/// Sub-folders of a path, for the simple folder picker.
pub fn list_subdirs(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                out.push(p.to_string_lossy().to_string());
            }
        }
    }
    out.sort();
    out
}

fn push_opt(args: &mut Vec<String>, flag: &str, value: &str) {
    if !value.is_empty() {
        args.push(flag.into());
        args.push(value.into());
    }
}

/// Build llama-server arguments for the single-model backend.
pub fn build_args(model_path: &str, alias: &str, o: &Options, host: &str, port: u32) -> Vec<String> {
    let mut a: Vec<String> = vec!["-m".into(), model_path.into()];
    push_opt(&mut a, "--alias", alias);
    a.push("--host".into());
    a.push(host.into());
    a.push("--port".into());
    a.push(port.to_string());
    a.push("-c".into());
    a.push(o.context.to_string());
    a.push("--parallel".into());
    a.push(o.parallel.max(1).to_string());
    a.push("-b".into());
    a.push(o.batch.to_string());
    a.push("-ub".into());
    a.push(o.ubatch.to_string());
    if !o.gpu_layers.is_empty() && o.gpu_layers != "auto" {
        a.push("-ngl".into());
        a.push(o.gpu_layers.clone());
    }
    if o.cpu_moe > 0 {
        a.push("--cpu-moe".into());
        a.push(o.cpu_moe.to_string());
    }
    push_opt(&mut a, "--cache-type-k", &o.kv_k);
    push_opt(&mut a, "--cache-type-v", &o.kv_v);
    if !o.flash_attn.is_empty() && o.flash_attn != "auto" {
        a.push("--flash-attn".into());
        a.push(o.flash_attn.clone());
    }
    if o.threads > 0 {
        a.push("-t".into());
        a.push(o.threads.to_string());
    }
    match o.load_mode.as_str() {
        "none" => a.push("--no-mmap".into()),
        "mlock" => a.push("--mlock".into()),
        _ => {} // mmap is the default
    }
    push_opt(&mut a, "--split-mode", &o.split_mode);
    if o.memory_fit == "on" {
        a.push("--fit".into());
        a.push("on".into());
        if o.fit_target_mib > 0 {
            a.push("--fit-target".into());
            a.push(o.fit_target_mib.to_string());
        }
        if o.fit_min_ctx > 0 {
            a.push("--fit-ctx".into());
            a.push(o.fit_min_ctx.to_string());
        }
    } else if o.memory_fit == "off" {
        a.push("--fit".into());
        a.push("off".into());
    }
    for tok in split_extra_args(&o.extra_args) {
        a.push(tok);
    }
    a
}

/// Router backend arguments (llama.cpp official router, one model at a time).
pub fn build_router_args(models_dir: &str, o: &Options, host: &str, port: u32) -> Vec<String> {
    let mut a: Vec<String> = vec![
        "--models-dir".into(), models_dir.into(),
        "--models-max".into(), "1".into(),
        "--host".into(), host.into(),
        "--port".into(), port.to_string(),
        "-c".into(), o.context.to_string(),
        "--parallel".into(), o.parallel.max(1).to_string(),
    ];
    push_opt(&mut a, "--cache-type-k", &o.kv_k);
    push_opt(&mut a, "--cache-type-v", &o.kv_v);
    for tok in split_extra_args(&o.extra_args) {
        a.push(tok);
    }
    a
}

/// Split extra args respecting simple single/double quotes.
pub fn split_extra_args(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for c in s.chars() {
        match quote {
            Some(q) => {
                if c == q {
                    quote = None;
                } else {
                    cur.push(c);
                }
            }
            None => {
                if c == '"' || c == '\'' {
                    quote = Some(c);
                } else if c.is_whitespace() {
                    if !cur.is_empty() {
                        out.push(std::mem::take(&mut cur));
                    }
                } else {
                    cur.push(c);
                }
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// Human-readable command line (quoted for display/copy only).
pub fn command_string(program: &str, args: &[String]) -> String {
    let mut parts = vec![quote(program)];
    parts.extend(args.iter().map(|a| quote(a)));
    parts.join(" ")
}

fn quote(s: &str) -> String {
    if s.is_empty() || s.chars().any(|c| c.is_whitespace() || "\"'".contains(c)) {
        #[cfg(windows)]
        {
            format!("\"{}\"", s.replace('"', "\\\""))
        }
        #[cfg(not(windows))]
        {
            format!("'{}'", s.replace('\'', "'\\''"))
        }
    } else {
        s.to_string()
    }
}

/// Recommended options by mode: "standard" | "speed" | "stability".
/// Based on model size and total RAM (0 = unknown).
pub fn recommend(model_size_bytes: u64, ram_bytes: u64, mode: &str) -> Options {
    let gb = model_size_bytes as f64 / 1e9;
    let ram_gb = if ram_bytes > 0 { ram_bytes as f64 / 1e9 } else { 32.0 };
    let mut o = Options::default();
    // context that leaves room for weights + KV cache
    let headroom = ram_gb - gb;
    o.context = if headroom > 24.0 {
        65536
    } else if headroom > 10.0 {
        32768
    } else if headroom > 4.0 {
        16384
    } else {
        8192
    };
    match mode {
        "speed" => {
            o.batch = 1024;
            o.ubatch = 256;
            o.flash_attn = "on".into();
            o.kv_k = "q8_0".into();
            o.kv_v = "q8_0".into();
            o.context = o.context.min(32768);
        }
        "stability" => {
            o.batch = 256;
            o.ubatch = 64;
            o.flash_attn = "auto".into();
            o.kv_k = "q8_0".into();
            o.kv_v = "q8_0".into();
            o.context = o.context.min(16384);
            o.memory_fit = "on".into();
        }
        _ => {
            // standard: balance
            o.batch = 512;
            o.ubatch = 128;
        }
    }
    o
}

/// Rough memory estimate: weights + KV cache + overhead.
/// KV per token is estimated from model size class; this is a warning
/// aid only and never blocks a run.
pub fn estimate_memory_bytes(model_size_bytes: u64, o: &Options) -> u64 {
    let kv_bytes_per_token: u64 = match o.kv_k.as_str() {
        "f32" => 256 * 1024,
        "f16" => 128 * 1024,
        "q8_0" => 64 * 1024,
        "q5_1" | "q5_0" => 40 * 1024,
        "q4_1" | "q4_0" | "iq4_nl" => 32 * 1024,
        _ => 64 * 1024,
    };
    // scale a little with model size class (bigger model = more layers)
    let class_factor = if model_size_bytes > 20_000_000_000 {
        2.0
    } else if model_size_bytes > 8_000_000_000 {
        1.5
    } else {
        1.0
    };
    let kv = (o.context as f64 * o.parallel.max(1) as f64 * kv_bytes_per_token as f64 * class_factor) as u64;
    model_size_bytes + kv + 512 * 1024 * 1024
}

pub fn port_free(port: u32) -> bool {
    if port == 0 || port > 65535 {
        return false;
    }
    TcpListener::bind(("127.0.0.1", port as u16)).is_ok()
}

/// First free port at or after `start` (checks up to 200 ports).
pub fn find_free_port(start: u32) -> Option<u32> {
    (start..start.saturating_add(200)).find(|&p| port_free(p))
}

/// Total physical RAM. Linux: /proc/meminfo. Windows: not measured (0).
pub fn total_ram_bytes() -> u64 {
    #[cfg(target_os = "linux")]
    {
        if let Ok(t) = std::fs::read_to_string("/proc/meminfo") {
            for line in t.lines() {
                if let Some(rest) = line.strip_prefix("MemTotal:") {
                    if let Some(kb) = rest.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()) {
                        return kb * 1024;
                    }
                }
            }
        }
        0
    }
    #[cfg(not(target_os = "linux"))]
    {
        0
    }
}

/// Default llama-server file name for this OS.
pub fn default_server_name() -> &'static str {
    if cfg!(windows) { "llama-server.exe" } else { "llama-server" }
}

/// Find the llama-server executable inside a folder: the folder itself
/// first, then one level of sub-folders (e.g. build/bin, bin, Release).
/// Both file names are accepted so a folder copied from the other OS
/// still resolves; the OS-native name wins. Returns None when the
/// folder does not exist or contains no llama-server.
pub fn find_llama_server(dir: &Path) -> Option<PathBuf> {
    if dir.is_file() {
        let name = dir.file_name()?.to_string_lossy().to_lowercase();
        if name == "llama-server" || name == "llama-server.exe" {
            return Some(dir.to_path_buf());
        }
        return None;
    }
    if !dir.is_dir() {
        return None;
    }
    let names: [&str; 2] = if cfg!(windows) {
        ["llama-server.exe", "llama-server"]
    } else {
        ["llama-server", "llama-server.exe"]
    };
    let check = |folder: &Path| -> Option<PathBuf> {
        for n in names {
            let p = folder.join(n);
            if p.is_file() {
                return Some(p);
            }
        }
        None
    };
    if let Some(p) = check(dir) {
        return Some(p);
    }
    // one level down, common build output folders first
    let mut subs: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                subs.push(p);
            }
        }
    }
    subs.sort_by_key(|p| {
        let name = p.file_name().unwrap_or_default().to_string_lossy().to_lowercase();
        let rank = match name.as_str() {
            "bin" => 0,
            "build" => 1,
            "release" => 2,
            "x64" => 3,
            _ => 4,
        };
        (rank, name)
    });
    for sub in subs {
        if let Some(p) = check(&sub) {
            return Some(p);
        }
    }
    None
}
