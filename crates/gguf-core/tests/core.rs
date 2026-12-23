use gguf_core::*;

fn tmp(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("bufflogguf-test-{}-{}", std::process::id(), name));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn quant_and_arch_parsing() {
    assert_eq!(parse_quant("EXAONE-3.5-7.8B-Instruct-Q4_K_M.gguf"), "Q4_K_M");
    assert_eq!(parse_quant("gemma-4-E4B-it-qat-UD-Q4_K_XL.gguf"), "Q4_K_XL");
    assert_eq!(parse_quant("Qwen3.8-4B-Q5_K_M.gguf"), "Q5_K_M");
    assert_eq!(parse_quant("model-Q8_0.gguf"), "Q8_0");
    assert_eq!(parse_quant("plain.gguf"), "");
    assert_eq!(guess_arch("EXAONE-3.5-7.8B-Instruct-Q4_K_M.gguf"), "exaone");
    assert_eq!(guess_arch("Qwen3.8-2B-Q4_K_M.gguf"), "qwen35");
    assert_eq!(make_alias("EXAONE-3.5-7.8B-Instruct-Q4_K_M.gguf"), "exaone-3.5-7.8b-instruct-q4_k_m");
    assert_eq!(pretty_name("EXAONE-3.5-7.8B-Instruct-Q4_K_M.gguf"), "EXAONE 3.5 7.8B Instruct");
}

#[test]
fn scan_finds_gguf_recursively() {
    let d = tmp("scan");
    std::fs::write(d.join("a-Q4_K_M.gguf"), vec![0u8; 100]).unwrap();
    std::fs::write(d.join("note.txt"), b"x").unwrap();
    let sub = d.join("sub");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::write(sub.join("b-Q8_0.GGUF"), vec![0u8; 50]).unwrap();
    let models = scan_models(&d);
    assert_eq!(models.len(), 2);
    assert!(models.iter().any(|m| m.quant == "Q4_K_M" && m.size_bytes == 100));
    assert!(models.iter().any(|m| m.quant == "Q8_0"));
    assert_eq!(scan_models(&d.join("missing")).len(), 0);
}

#[test]
fn preset_store_roundtrip() {
    let d = tmp("store");
    let path = d.join("settings.json");
    let mut s = Store::new_default();
    s.model_dir = "/mnt/data/models".into();
    let mut o = Options::default();
    o.context = 65536;
    s.upsert_preset("/m/a.gguf", Preset { name: "long".into(), options: o.clone() });
    s.upsert_preset("/m/a.gguf", Preset { name: "fast".into(), options: Options::default() });
    // same name replaces, does not duplicate
    o.context = 8192;
    s.upsert_preset("/m/a.gguf", Preset { name: "long".into(), options: o });
    assert_eq!(s.presets["/m/a.gguf"].len(), 2);
    s.save(&path).unwrap();
    let loaded = Store::load(&path);
    assert_eq!(loaded.model_dir, "/mnt/data/models");
    assert_eq!(loaded.presets["/m/a.gguf"].iter().find(|p| p.name == "long").unwrap().options.context, 8192);
    let mut s2 = loaded;
    s2.delete_preset("/m/a.gguf", "fast");
    assert_eq!(s2.presets["/m/a.gguf"].len(), 1);
    // corrupt file falls back to defaults, never panics
    std::fs::write(&path, "{broken").unwrap();
    assert_eq!(Store::load(&path).port, 8081);
}

#[test]
fn args_building() {
    let mut o = Options::default();
    o.context = 32768;
    o.extra_args = "--no-warmup --chat-template \"my template\"".into();
    let args = build_args("/mnt/data/models/a b.gguf", "a-alias", &o, "0.0.0.0", 8081);
    let joined = args.join(" ");
    assert!(joined.contains("-m /mnt/data/models/a b.gguf"));
    assert!(joined.contains("--alias a-alias"));
    assert!(joined.contains("-c 32768"));
    assert!(joined.contains("--cache-type-k q8_0"));
    assert!(joined.contains("--fit on"));
    assert!(args.contains(&"my template".to_string()));
    // gpu auto and threads 0 are omitted
    assert!(!args.contains(&"-ngl".to_string()));
    assert!(!args.contains(&"-t".to_string()));
    o.gpu_layers = "99".into();
    o.threads = 8;
    o.load_mode = "none".into();
    let args2 = build_args("/m.gguf", "x", &o, "127.0.0.1", 8080);
    assert!(args2.windows(2).any(|w| w == ["-ngl", "99"]));
    assert!(args2.contains(&"--no-mmap".to_string()));
    let cmd = command_string("/opt/llama server/llama-server", &args2);
    assert!(cmd.contains("llama-server"));
    let router = build_router_args("/mnt/data/models", &o, "0.0.0.0", 8081);
    assert!(router.windows(2).any(|w| w == ["--models-max", "1"]));
}

#[test]
fn recommend_and_estimate() {
    // 4.4GB model, 27GB RAM: standard keeps a big context
    let o = recommend(4_400_000_000, 27_000_000_000, "standard");
    assert!(o.context >= 32768);
    let speed = recommend(4_400_000_000, 27_000_000_000, "speed");
    assert_eq!(speed.ubatch, 256);
    let stable = recommend(4_400_000_000, 27_000_000_000, "stability");
    assert!(stable.context <= 16384);
    // huge model, small RAM: small context
    let small = recommend(30_000_000_000, 16_000_000_000, "standard");
    assert_eq!(small.context, 8192);
    let est = estimate_memory_bytes(4_400_000_000, &Options::default());
    assert!(est > 4_400_000_000 && est < 12_000_000_000);
}

#[test]
fn port_checks() {
    let free = find_free_port(18081).expect("a free port");
    assert!(port_free(free));
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let busy = listener.local_addr().unwrap().port() as u32;
    assert!(!port_free(busy));
    assert_ne!(find_free_port(busy), Some(busy));
    assert!(!port_free(0));
}

#[test]
fn find_llama_server_in_folder() {
    let d = tmp("llama-dir");
    // empty folder: not found
    assert_eq!(find_llama_server(&d), None);
    assert_eq!(find_llama_server(&d.join("missing")), None);
    // one level down (build output style)
    let bin = d.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(bin.join(default_server_name()), b"x").unwrap();
    assert_eq!(find_llama_server(&d), Some(bin.join(default_server_name())));
    // the folder itself wins over sub-folders
    std::fs::write(d.join(default_server_name()), b"x").unwrap();
    assert_eq!(find_llama_server(&d), Some(d.join(default_server_name())));
    // pointing straight at the file also works
    assert_eq!(
        find_llama_server(&d.join(default_server_name())),
        Some(d.join(default_server_name()))
    );
    // a different file is not accepted
    let other = d.join("llama-cli");
    std::fs::write(&other, b"x").unwrap();
    assert_eq!(find_llama_server(&other), None);
    // old settings.json without llama_server_dir still loads
    let path = d.join("settings.json");
    std::fs::write(&path, "{\"llama_server\":\"/opt/llama/llama-server\"}").unwrap();
    let loaded = Store::load(&path);
    assert_eq!(loaded.llama_server, "/opt/llama/llama-server");
    assert_eq!(loaded.llama_server_dir, "");
}

#[test]
fn mini_store_defaults_and_size() {
    // old settings.json (v2, no mini fields) still loads, pin defaults on
    let d = tmp("mini-store");
    let path = d.join("settings.json");
    std::fs::write(&path, "{\"llama_server\":\"/opt/llama/llama-server\",\"port\":8081}").unwrap();
    let loaded = Store::load(&path);
    assert_eq!(loaded.llama_server, "/opt/llama/llama-server");
    assert!(!loaded.mini);
    assert!(loaded.mini_always_on_top);
    assert_eq!(loaded.mini_x, None);
    assert_eq!(loaded.normal_w, None);
    // mini state round-trips
    let mut s = Store::new_default();
    s.mini = true;
    s.mini_always_on_top = false;
    s.mini_x = Some(120);
    s.mini_y = Some(80);
    s.normal_w = Some(1440.0);
    s.normal_h = Some(920.0);
    s.save(&path).unwrap();
    let again = Store::load(&path);
    assert!(again.mini);
    assert!(!again.mini_always_on_top);
    assert_eq!(again.mini_x, Some(120));
    assert_eq!(again.normal_w, Some(1440.0));
    // mini size is clamped to a narrow bookmark column
    assert_eq!(mini_size(1440.0, 920.0), (400.0, 506.0));
    assert_eq!(mini_size(980.0, 640.0), (320.0, 380.0));
    assert_eq!(mini_size(4000.0, 3000.0), (400.0, 600.0));
}
