"use strict";
const invoke = window.__TAURI__.core.invoke;
const $ = (s) => document.querySelector(s);
const $$ = (s) => [...document.querySelectorAll(s)];

const THEMES = [
  ["black", "Black"], ["darkgreen", "Dark Green"], ["navy", "Navy"],
  ["darkgray", "Dark Gray"], ["cafecaramel", "Cafe Caramel"],
  ["lightgray", "Light Gray"], ["slateblue", "Slate Blue"],
  ["beigepink", "Beige Pink"], ["lavender", "Lavender"], ["white", "Clean White"],
];

const I18N = {
  en: {
    modelFolder: "GGUF folder", pickFolder: "Folder…", scanNow: "Scan now",
    autoScan: "Auto scan on start", models: "Models", searchModels: "Search models",
    showHidden: "Show hidden", dblClickHint: "Double-click a model to run it right away.",
    tabBasic: "Basic", tabCommon: "Common", tabPresets: "Presets · Recommend",
    tabAdvanced: "Advanced · Command", noModel: "No model selected",
    useCommon: "Use common settings for all models",
    commonHint: "Saved once, applied to every model run while this is on.",
    modelPresets: "Presets for this model", presetNamePh: "Preset name (e.g. long context)",
    savePreset: "Save current as preset", recommend: "Recommended",
    recStandard: "Standard", recSpeed: "Speed", recStability: "Stability",
    recHint: "Based on model size and RAM. Applying only changes the form; press Run to start.",
    runCommand: "Run command", copy: "Copy", run: "▶ Run", stop: "■ Stop server",
    programSettings: "Program settings", checkVersion: "Check version",
    backend: "Backend", backendSingle: "Single llama-server (recommended)",
    backendRouter: "llama-server Router (models-max 1)",
    apiHint: "API endpoint after run:", liveLog: "Live log", clear: "Clear",
    pickFolderTitle: "Pick a folder", up: "↑ Up", useThisFolder: "Use this folder",
    running: "RUNNING", hide: "hide", unhide: "show", apply: "Apply", runPreset: "▶ Run",
    del: "Delete", noPresets: "No presets yet. Set options, name it, save.",
    pickModelFirst: "Pick a model on the left first.",
    portBusy: (p, s) => `Port ${p} is busy. Will use free port ${s} on run.`,
    portFree: (p) => `Port ${p} is free.`,
    memEst: (e, r) => `Estimated memory ${e}${r ? " / RAM " + r : ""}`,
    memWarn: "⚠ Estimate is close to total RAM. It may swap or fail to load. (Not blocked)",
    stateLine: (o, port) => `Context ${o.context} · Parallel ${o.parallel} · Batch ${o.batch}/${o.ubatch} · GPU ${o.gpu_layers} · KV ${o.kv_k}/${o.kv_v} · Port ${port}`,
    started: (n, p) => `Started ${n} on port ${p}`,
    stopped: "Server stopped", taskScan: "Scanning GGUF folder…", taskStart: "Starting server…", taskStop: "Stopping server…", taskVersion: "Checking llama-server version…", taskFailed: "Failed: ",
    presetSaved: (n) => `Preset saved: ${n}`,
    presetNameNeeded: "Type a preset name first.",
    copied: "Copied",
    foundModels: (n, d) => `${n} model(s) in ${d}`,
    noModels: "No .gguf files found. Check the folder and scan again.",
    versionFail: "Could not run it. Check the llama-server path.",
    bookmarks: "Setting bookmarks",
    bookmarkHint: "Click a bookmark to run that model with those settings right away.",
    noBookmarks: "No bookmarks yet. Save a preset for a model and it appears here.",
    llamaFolder: "llama-server folder",
    llamaFound: (p) => `Found: ${p}`,
    llamaNotFound: (d) => `No llama-server in ${d} or its sub-folders. Pick the folder that contains it, or type the file path below.`,
    mini: "Mini", expand: "Expand", alwaysOnTop: "Always on top",
    miniStop: "■ Stop", miniStopped: "Stopped",
    miniNoBookmarks: "No bookmarks yet. Expand and save a preset for a model first.",
    miniHint: "Click a bookmark to start · drag to move · double-click to expand",
  },
  ko: {
    modelFolder: "GGUF 폴더", pickFolder: "폴더 선택", scanNow: "지금 스캔",
    autoScan: "시작 시 자동 스캔", models: "모델", searchModels: "모델 검색",
    showHidden: "숨긴 모델 표시", dblClickHint: "모델을 더블클릭하면 바로 실행됩니다.",
    tabBasic: "기본", tabCommon: "공통설정", tabPresets: "설정팩·추천값",
    tabAdvanced: "기본설정·실행명령", noModel: "선택된 모델 없음",
    useCommon: "전체 모델 공통 설정 사용",
    commonHint: "한 번 저장하면 켜져 있는 동안 모든 모델 실행에 적용됩니다.",
    modelPresets: "이 모델의 프리셋", presetNamePh: "프리셋 이름 (예: 긴 컨텍스트)",
    savePreset: "현재값 프리셋으로 저장", recommend: "추천값",
    recStandard: "표준", recSpeed: "속도", recStability: "안정성",
    recHint: "모델 크기와 RAM 기준입니다. 적용은 폼만 바꾸고, 실행은 Run을 눌러야 합니다.",
    runCommand: "실제 실행 명령", copy: "복사", run: "▶ 실행", stop: "■ 서버 중지",
    programSettings: "프로그램 설정", checkVersion: "버전 확인",
    backend: "백엔드", backendSingle: "단일 llama-server (권장)",
    backendRouter: "llama-server Router (models-max 1)",
    apiHint: "실행 후 API 주소:", liveLog: "실시간 로그", clear: "지우기",
    pickFolderTitle: "폴더 선택", up: "↑ 위로", useThisFolder: "이 폴더 사용",
    running: "실행 중", hide: "숨기기", unhide: "보이기", apply: "적용", runPreset: "▶ 실행",
    del: "삭제", noPresets: "프리셋이 없습니다. 옵션을 정하고 이름 붙여 저장하세요.",
    pickModelFirst: "왼쪽에서 모델을 먼저 고르세요.",
    portBusy: (p, s) => `${p} 포트는 사용 중입니다. 실행 시 빈 포트 ${s}로 바꿉니다.`,
    portFree: (p) => `${p} 포트 비어 있습니다.`,
    memEst: (e, r) => `예상 메모리 ${e}${r ? " / RAM " + r : ""}`,
    memWarn: "⚠ 예상 사용량이 전체 RAM에 가깝습니다. 스왑이 걸리거나 로드에 실패할 수 있습니다. (막지는 않습니다)",
    stateLine: (o, port) => `Context ${o.context} · Parallel ${o.parallel} · Batch ${o.batch}/${o.ubatch} · GPU ${o.gpu_layers} · KV ${o.kv_k}/${o.kv_v} · Port ${port}`,
    started: (n, p) => `${n} 실행 시작 (포트 ${p})`,
    stopped: "서버 중지됨", taskScan: "GGUF 폴더 스캔 중…", taskStart: "서버 시작 중…", taskStop: "서버 중지 중…", taskVersion: "llama-server 버전 확인 중…", taskFailed: "실패: ",
    presetSaved: (n) => `프리셋 저장: ${n}`,
    presetNameNeeded: "프리셋 이름을 먼저 입력하세요.",
    copied: "복사됨",
    foundModels: (n, d) => `${d} 에서 모델 ${n}개`,
    noModels: ".gguf 파일이 없습니다. 폴더를 확인하고 다시 스캔하세요.",
    versionFail: "실행할 수 없습니다. llama-server 경로를 확인하세요.",
    bookmarks: "설정 북마크",
    bookmarkHint: "북마크를 클릭하면 그 모델이 그 설정으로 바로 실행됩니다.",
    noBookmarks: "북마크가 없습니다. 모델 프리셋을 저장하면 여기에 나옵니다.",
    llamaFolder: "llama-server 폴더",
    llamaFound: (p) => `찾음: ${p}`,
    llamaNotFound: (d) => `${d} 와 하위 폴더에 llama-server가 없습니다. 실행 파일이 든 폴더를 고르거나 아래에 파일 경로를 직접 입력하세요.`,
    mini: "미니", expand: "펼치기", alwaysOnTop: "항상 위",
    miniStop: "■ 정지", miniStopped: "정지됨",
    miniNoBookmarks: "북마크가 없습니다. 펼치기에서 모델 프리셋을 먼저 저장하세요.",
    miniHint: "북마크 클릭이 시작 · 끌어서 이동 · 더블클릭하면 펼치기",
  },
};

const FIELDS = [
  // [key, label, type, choices?]
  ["context", "Context", "number"],
  ["parallel", "Parallel", "number"],
  ["batch", "Batch", "number"],
  ["ubatch", "UBatch", "number"],
  ["gpu_layers", "GPU Layers", "text"],
  ["cpu_moe", "CPU MoE", "number"],
  ["kv_k", "KV K", "select", ["f16", "q8_0", "q5_1", "q5_0", "q4_1", "q4_0", "iq4_nl", "f32"]],
  ["kv_v", "KV V", "select", ["f16", "q8_0", "q5_1", "q5_0", "q4_1", "q4_0", "iq4_nl", "f32"]],
  ["flash_attn", "Flash Attn", "select", ["auto", "on", "off"]],
  ["threads", "Threads (0=auto)", "number"],
  ["load_mode", "Load Mode", "select", ["mmap", "none", "mlock"]],
  ["port", "Port (0=global)", "number"],
];
const ADV_FIELDS = [
  ["split_mode", "Split Mode", "select", ["", "layer", "row", "none"]],
  ["memory_fit", "Memory Fit", "select", ["on", "off", ""]],
  ["fit_target_mib", "Fit target (MiB)", "number"],
  ["fit_min_ctx", "Fit min Context", "number"],
  ["extra_args", "Extra Args", "text"],
];

let store = null;
let models = [];
let selected = null; // model object
let options = null;  // current form options
let status = { running: false, model_path: "", port: 0 };
let logCursor = 0;
let ramBytes = 0;
let runningBookmark = null; // {model_path, preset_name} started from the tree

const t = () => I18N[store.lang] || I18N.en;
const fmtGB = (b) => (b / 1e9).toFixed(1) + " GB";

function toast(msg) {
  const el = $("#toast");
  el.textContent = msg;
  el.classList.remove("hidden");
  clearTimeout(toast._h);
  toast._h = setTimeout(() => el.classList.add("hidden"), 3200);
}

// --- common progress status window: task name, current item, real % or indeterminate ---
function progEnsure() {
  if (document.getElementById("progOverlay")) return;
  const d = document.createElement("div");
  d.id = "progOverlay"; d.hidden = true;
  d.innerHTML = '<div class="prog-card" role="status" aria-live="polite">' +
    '<div class="prog-title" id="progTitle"></div>' +
    '<div class="prog-item" id="progItem"></div>' +
    '<div class="prog-track"><div class="prog-fill indet" id="progFill"></div></div>' +
    '<div class="prog-meta"><span id="progPct"></span><span id="progCount"></span></div></div>';
  document.body.appendChild(d);
}
function progShow(title, item, total) {
  progEnsure();
  document.getElementById("progTitle").textContent = title || "";
  const it = document.getElementById("progItem");
  it.textContent = item || ""; it.title = item || "";
  const fill = document.getElementById("progFill");
  fill.className = "prog-fill indet"; fill.style.width = "";
  document.getElementById("progPct").textContent = "";
  document.getElementById("progCount").textContent = total ? `0 / ${total}` : "";
  document.getElementById("progOverlay").hidden = false;
}
function progUpdate(done, total, item) {
  progEnsure();
  if (item !== undefined) {
    const it = document.getElementById("progItem");
    it.textContent = item || ""; it.title = item || "";
  }
  const fill = document.getElementById("progFill");
  if (total > 0) {
    const pct = Math.min(100, Math.round(done * 100 / total));
    fill.className = "prog-fill"; fill.style.width = pct + "%";
    document.getElementById("progPct").textContent = pct + "%";
    document.getElementById("progCount").textContent = `${done} / ${total}`;
  } else {
    fill.className = "prog-fill indet"; fill.style.width = "";
    document.getElementById("progPct").textContent = "";
    document.getElementById("progCount").textContent = "";
  }
}
function progHide() {
  const d = document.getElementById("progOverlay");
  if (d) d.hidden = true;
}


let saveTimer = null;
function save() {
  clearTimeout(saveTimer);
  saveTimer = setTimeout(() => invoke("save_store", { store }), 250);
}
async function flushSave() {
  if (saveTimer) {
    clearTimeout(saveTimer);
    saveTimer = null;
    await invoke("save_store", { store });
  }
}

function buildForm(container, fields, prefix) {
  container.innerHTML = "";
  for (const [key, label, type, choices] of fields) {
    const lab = document.createElement("label");
    lab.className = "field";
    const span = document.createElement("span");
    span.textContent = label;
    lab.appendChild(span);
    let input;
    if (type === "select") {
      input = document.createElement("select");
      for (const c of choices) {
        const opt = document.createElement("option");
        opt.value = c; opt.textContent = c === "" ? "(default)" : c;
        input.appendChild(opt);
      }
    } else {
      input = document.createElement("input");
      input.type = type;
      if (type === "number") input.min = "0";
    }
    input.id = `${prefix}-${key}`;
    input.dataset.key = key;
    input.addEventListener("change", () => { readForm(); refreshSide(); });
    input.addEventListener("input", () => { readForm(); refreshSide(); });
    lab.appendChild(input);
    container.appendChild(lab);
  }
}

function fillForm(prefix, opts) {
  for (const el of $$(`[id^="${prefix}-"]`)) {
    const key = el.dataset.key;
    if (key in opts) el.value = opts[key];
  }
}

function readForm() {
  const target = store.use_common ? store.common : options;
  for (const el of $$("#basicOpts [data-key], #advOpts [data-key]")) {
    const key = el.dataset.key;
    target[key] = el.type === "number" ? (parseInt(el.value, 10) || 0) : el.value;
  }
  for (const el of $$("#commonOpts [data-key]")) {
    const key = el.dataset.key;
    store.common[key] = el.type === "number" ? (parseInt(el.value, 10) || 0) : el.value;
  }
  if (selected && !store.use_common) {
    store.last_options[selected.path] = { ...options };
  }
  save();
}

function effectiveOptions() {
  return store.use_common ? store.common : options;
}

function applyI18n() {
  document.documentElement.lang = store.lang;
  for (const el of $$("[data-i18n]")) el.textContent = t()[el.dataset.i18n] || el.textContent;
  for (const el of $$("[data-i18n-ph]")) el.placeholder = t()[el.dataset.i18nPh] || el.placeholder;
  $("#langBtn").textContent = store.lang === "ko" ? "English" : "한국어";
}

function renderChips() {
  const box = $("#dirChips");
  box.innerHTML = "";
  for (const d of store.recent_dirs.slice(0, 12)) {
    const b = document.createElement("button");
    b.className = "chip";
    b.textContent = d;
    b.title = d;
    b.onclick = () => { $("#modelDir").value = d; scan(); };
    box.appendChild(b);
  }
}

function renderModels() {
  const q = $("#search").value.toLowerCase();
  const list = $("#modelList");
  list.innerHTML = "";
  let shown = 0;
  for (const m of models) {
    const hidden = store.hidden.includes(m.path);
    if (hidden && !store.show_hidden) continue;
    if (q && !(m.name + " " + m.file_name).toLowerCase().includes(q)) continue;
    shown++;
    const div = document.createElement("div");
    div.className = "model"
      + (selected && selected.path === m.path ? " selected" : "")
      + (status.running && status.model_path === m.path ? " running" : "");
    const hideBtn = document.createElement("button");
    hideBtn.className = "hideBtn";
    hideBtn.textContent = hidden ? t().unhide : t().hide;
    hideBtn.onclick = (e) => {
      e.stopPropagation();
      store.hidden = hidden ? store.hidden.filter((p) => p !== m.path) : [...store.hidden, m.path];
      save(); renderModels();
    };
    const name = document.createElement("div");
    name.className = "mname";
    name.textContent = m.name;
    if (status.running && status.model_path === m.path) {
      const badge = document.createElement("span");
      badge.className = "badge";
      badge.textContent = t().running;
      name.appendChild(badge);
    }
    const file = document.createElement("div");
    file.className = "mfile"; file.textContent = m.file_name;
    const meta = document.createElement("div");
    meta.className = "mmeta";
    meta.textContent = [fmtGB(m.size_bytes), m.quant, m.arch].filter(Boolean).join(" · ");
    div.append(hideBtn, name, file, meta);
    div.onclick = () => selectModel(m);
    div.ondblclick = () => { selectModel(m); run(); };
    list.appendChild(div);
  }
  $("#modelCount").textContent = `${shown}/${models.length}`;
}

function pseudoModel(path) {
  const file = path.split(/[\\/]/).filter(Boolean).pop() || path;
  const stem = file.replace(/\.gguf$/i, "");
  return {
    name: stem.replace(/[-_]+/g, " "), file_name: file, path,
    size_bytes: 0, quant: "", arch: "",
    alias: stem.toLowerCase().replace(/[^a-z0-9._-]+/g, "-").replace(/^-+|-+$/g, ""),
  };
}

function bookmarkModels() {
  const byPath = new Map(models.map((m) => [m.path, m]));
  const out = [];
  for (const m of models) {
    if ((store.presets[m.path] || []).length) out.push(m);
  }
  for (const path of Object.keys(store.presets)) {
    if (!byPath.has(path) && (store.presets[path] || []).length) out.push(pseudoModel(path));
  }
  return out;
}

function renderBookmarkTree(box, mini) {
  box.innerHTML = "";
  let any = false;
  for (const m of bookmarkModels()) {
    const presets = store.presets[m.path] || [];
    if (!presets.length) continue;
    if (!mini && store.hidden.includes(m.path) && !store.show_hidden) continue;
    any = true;
    const node = document.createElement("div");
    node.className = "bm-model";
    const head = document.createElement("div");
    head.className = "bm-head" + (selected && selected.path === m.path ? " selected" : "");
    head.textContent = "▾ " + m.name;
    head.title = m.path;
    if (mini) head.setAttribute("data-tauri-drag-region", "");
    else head.onclick = () => selectModel(m);
    node.appendChild(head);
    presets.forEach((preset, i) => {
      const last = i === presets.length - 1;
      const isRunning = status.running && runningBookmark
        && runningBookmark.model_path === m.path
        && runningBookmark.preset_name === preset.name;
      const item = document.createElement("div");
      item.className = "bm-item" + (isRunning ? " running" : "");
      item.title = `${m.name} · ${preset.name} — ctx ${preset.options.context} · b ${preset.options.batch}/${preset.options.ubatch} · kv ${preset.options.kv_k}`;
      const branch = document.createElement("span");
      branch.className = "bm-branch";
      branch.textContent = last ? "└─" : "├─";
      const label = document.createElement("span");
      label.className = "bm-label";
      label.textContent = "🔖 " + preset.name;
      item.append(branch, label);
      if (isRunning) {
        const badge = document.createElement("span");
        badge.className = "badge";
        badge.textContent = t().running;
        item.appendChild(badge);
      }
      item.onclick = () => runBookmark(m, preset);
      node.appendChild(item);
    });
    box.appendChild(node);
  }
  if (!any) {
    box.innerHTML = `<div class="muted small">${mini ? t().miniNoBookmarks : t().noBookmarks}</div>`;
  }
}

function renderBookmarks() {
  renderBookmarkTree($("#bookmarkTree"), false);
  renderBookmarkTree($("#miniBookmarkTree"), true);
}

async function runBookmark(m, preset) {
  selectModel(m);
  options = { ...preset.options };
  if (store.use_common) store.common = { ...preset.options };
  fillForm("basic", effectiveOptions());
  fillForm("adv", effectiveOptions());
  fillForm("common", store.common);
  readForm();
  runningBookmark = { model_path: m.path, preset_name: preset.name };
  renderBookmarks();
  await run();
  if (!status.running) runningBookmark = null;
  renderBookmarks();
}

function selectModel(m) {
  selected = m;
  store.selected_model = m.path;
  options = { ...(store.last_options[m.path] || store.common) };
  fillForm("basic", effectiveOptions());
  fillForm("adv", effectiveOptions());
  $("#selectedName").textContent = `${m.name} — ${m.file_name} · ${fmtGB(m.size_bytes)}`;
  save();
  renderModels();
  renderPresets();
  renderBookmarks();
  refreshSide();
}

function renderPresets() {
  const box = $("#presetList");
  box.innerHTML = "";
  const list = selected ? (store.presets[selected.path] || []) : [];
  if (!list.length) {
    box.innerHTML = `<div class="muted small">${t().noPresets}</div>`;
    return;
  }
  for (const p of list) {
    const div = document.createElement("div");
    div.className = "preset";
    const name = document.createElement("span");
    name.className = "pname"; name.textContent = p.name;
    const meta = document.createElement("span");
    meta.className = "pmeta";
    meta.textContent = `ctx ${p.options.context} · b ${p.options.batch}/${p.options.ubatch} · kv ${p.options.kv_k}`;
    const apply = document.createElement("button");
    apply.textContent = t().apply;
    apply.onclick = () => {
      options = { ...p.options };
      if (store.use_common) store.common = { ...p.options };
      fillForm("basic", effectiveOptions());
      fillForm("adv", effectiveOptions());
      fillForm("common", store.common);
      readForm(); refreshSide();
    };
    const runBtn = document.createElement("button");
    runBtn.className = "primary";
    runBtn.textContent = t().runPreset;
    runBtn.onclick = () => { apply.onclick(); run(); };
    const del = document.createElement("button");
    del.textContent = t().del;
    del.onclick = () => {
      store.presets[selected.path] = list.filter((x) => x.name !== p.name);
      save(); renderPresets(); renderBookmarks();
    };
    div.append(name, meta, apply, runBtn, del);
    box.appendChild(div);
  }
}

async function refreshSide() {
  const o = effectiveOptions();
  const port = o.port > 0 ? o.port : store.port;
  $("#stateBox").textContent = selected ? t().stateLine(o, port) : "";
  $("#apiUrl").value = `http://${store.host === "0.0.0.0" ? "127.0.0.1" : store.host}:${port}/v1`;
  if (selected) {
    const est = await invoke("estimate", { modelSizeBytes: selected.size_bytes, options: o });
    $("#memBox").innerHTML = "";
    const line = document.createElement("div");
    line.textContent = t().memEst(fmtGB(est.estimate_bytes), est.ram_bytes ? fmtGB(est.ram_bytes) : "");
    $("#memBox").appendChild(line);
    if (est.over_ram) {
      const warn = document.createElement("div");
      warn.className = "warn";
      warn.textContent = t().memWarn;
      $("#memBox").appendChild(warn);
    }
    $("#cmdPreview").value = await invoke("preview_command", {
      program: store.llama_server, modelPath: selected.path, alias: selected.alias,
      options: o, host: store.host, port, backend: store.backend,
      modelsDir: store.model_dir,
    });
  }
  const pi = await invoke("check_port", { port });
  $("#portMsg").textContent = pi.free ? t().portFree(port) : t().portBusy(port, pi.suggested ?? "?");
}

async function scan(silent = false) {
  const dir = $("#modelDir").value.trim();
  if (!dir) return;
  store.model_dir = dir;
  store.recent_dirs = [dir, ...store.recent_dirs.filter((d) => d !== dir)].slice(0, 12);
  save(); renderChips();
  progShow(t().taskScan, dir);
  try {
    models = await invoke("scan", { dir });
  } catch (e) {
    toast(t().taskFailed + e);
    return;
  } finally { progHide(); }
  renderModels();
  renderBookmarks();
  if (!silent) toast(models.length ? t().foundModels(models.length, dir) : t().noModels);
  const prev = models.find((m) => m.path === store.selected_model) || models[0];
  if (prev && !selected) selectModel(prev);
  else if (selected) renderModels();
}

async function run() {
  if (!selected) { toast(t().pickModelFirst); return; }
  readForm();
  const o = { ...effectiveOptions() };
  let port = o.port > 0 ? o.port : store.port;
  progShow(t().taskStart, selected.name);
  try {
    const pi = await invoke("check_port", { port });
    if (!pi.free && pi.suggested) port = pi.suggested;
    status = await invoke("start_server", {
      program: store.llama_server, modelPath: selected.path, alias: selected.alias,
      options: o, host: store.host, port, backend: store.backend,
      modelsDir: store.model_dir,
    });
    toast(t().started(selected.name, port));
  } catch (e) {
    toast(t().taskFailed + e);
  } finally { progHide(); }
  renderStatus(); renderModels(); refreshSide();
}

async function stop() {
  progShow(t().taskStop, status.alias || "");
  try {
    status = await invoke("stop_server");
  } catch (e) {
    toast(t().taskFailed + e);
    return;
  } finally { progHide(); }
  runningBookmark = null;
  toast(t().stopped);
  renderStatus(); renderModels(); renderBookmarks();
}

function renderStatus() {
  $("#stopBtn").disabled = !status.running;
  $("#runState").textContent = status.running
    ? `${t().running}: ${status.alias} · :${status.port}` : "";
  $("#miniStopBtn").disabled = !status.running;
  $("#miniStatus").textContent = status.running
    ? `${t().running}: ${status.alias} · :${status.port}` : t().miniStopped;
}

// ---------- v3 mini window: bookmark tree + start/stop only ----------
function applyMiniUI() {
  document.body.classList.toggle("mini", !!store.mini);
  $("#miniView").hidden = !store.mini;
  $("#pinBtn").classList.toggle("active", !!store.mini_always_on_top);
  $("#pinBtn").title = t().alwaysOnTop;
  $("#expandBtn").title = t().expand;
  renderBookmarks();
  renderStatus();
}
async function setMini(mini) {
  await flushSave();
  store = await invoke("set_mini_mode", { mini });
  applyMiniUI();
  if (mini && !models.length && store.model_dir) await scan(true);
}

async function poll() {
  try {
    const prev = `${status.running}|${status.model_path}`;
    status = await invoke("server_status");
    renderStatus();
    if (`${status.running}|${status.model_path}` !== prev) {
      if (!status.running) runningBookmark = null;
      renderModels();
      renderBookmarks();
    }
    const [lines, cursor] = await invoke("get_logs", { since: logCursor });
    if (lines.length) {
      const log = $("#log");
      const atBottom = log.scrollTop + log.clientHeight >= log.scrollHeight - 30;
      log.textContent += lines.join("\n") + "\n";
      if (log.textContent.length > 200000) log.textContent = log.textContent.slice(-150000);
      if (atBottom) log.scrollTop = log.scrollHeight;
    }
    logCursor = cursor;
  } catch (_) { /* backend busy; next tick */ }
}

// folder picker
let pickerDir = "";
let pickerTarget = "model"; // "model" | "llama"
async function openPicker(start, target = "model") {
  pickerTarget = target;
  pickerDir = start || store.model_dir || await invoke("home_dir");
  $("#picker").classList.remove("hidden");
  await renderPicker();
}
async function renderPicker() {
  $("#pickerPath").value = pickerDir;
  const dirs = await invoke("subdirs", { dir: pickerDir });
  const box = $("#pickerList");
  box.innerHTML = "";
  for (const d of dirs) {
    const b = document.createElement("button");
    b.textContent = "📁 " + d.split(/[\\/]/).filter(Boolean).pop();
    b.title = d;
    b.onclick = () => { pickerDir = d; renderPicker(); };
    box.appendChild(b);
  }
}
function parentDir(p) {
  const trimmed = p.replace(/[\\/]+$/, "");
  const idx = Math.max(trimmed.lastIndexOf("/"), trimmed.lastIndexOf("\\"));
  return idx > 0 ? trimmed.slice(0, idx) : trimmed;
}

async function applyLlamaDir(dir) {
  const folder = (dir || "").trim();
  store.llama_server_dir = folder;
  save();
  if (!folder) { $("#llamaDirMsg").textContent = ""; return; }
  try {
    const found = await invoke("find_llama_server_in_dir", { dir: folder });
    store.llama_server = found;
    $("#llamaServer").value = found;
    $("#llamaDirMsg").textContent = t().llamaFound(found);
    save(); refreshSide();
  } catch (_) {
    $("#llamaDirMsg").textContent = t().llamaNotFound(folder);
  }
}

async function init() {
  const info = await invoke("get_init");
  store = info.store;
  ramBytes = info.ram_bytes;
  if (!store.theme) store.theme = "black";
  if (!store.lang) store.lang = "en";
  options = { ...store.common };

  const themeSel = $("#themeSel");
  for (const [value, label] of THEMES) {
    const opt = document.createElement("option");
    opt.value = value; opt.textContent = label;
    themeSel.appendChild(opt);
  }
  themeSel.value = store.theme;
  document.documentElement.dataset.theme = store.theme;
  themeSel.onchange = () => {
    store.theme = themeSel.value;
    document.documentElement.dataset.theme = store.theme;
    save();
  };
  $("#langBtn").onclick = () => {
    store.lang = store.lang === "ko" ? "en" : "ko";
    save(); applyI18n(); renderModels(); renderPresets(); applyMiniUI(); refreshSide(); renderStatus();
  };

  buildForm($("#basicOpts"), FIELDS, "basic");
  buildForm($("#commonOpts"), FIELDS, "common");
  buildForm($("#advOpts"), ADV_FIELDS, "adv");
  fillForm("basic", options);
  fillForm("common", store.common);
  fillForm("adv", options);

  $("#modelDir").value = store.model_dir || "";
  $("#autoScan").checked = !!store.auto_scan;
  $("#showHidden").checked = !!store.show_hidden;
  $("#useCommon").checked = !!store.use_common;
  $("#llamaServer").value = store.llama_server || "";
  $("#llamaServerDir").value = store.llama_server_dir || "";
  $("#backend").value = store.backend || "single";
  $("#host").value = store.host || "127.0.0.1";
  $("#port").value = store.port || 8081;

  $("#scanBtn").onclick = scan;
  $("#modelDir").addEventListener("keydown", (e) => { if (e.key === "Enter") scan(); });
  $("#autoScan").onchange = (e) => { store.auto_scan = e.target.checked; save(); };
  $("#showHidden").onchange = (e) => { store.show_hidden = e.target.checked; save(); renderModels(); };
  $("#search").oninput = renderModels;
  $("#useCommon").onchange = (e) => {
    store.use_common = e.target.checked;
    save();
    fillForm("basic", effectiveOptions());
    fillForm("adv", effectiveOptions());
    refreshSide();
  };
  $("#llamaServerDir").onchange = (e) => applyLlamaDir(e.target.value);
  $("#pickLlamaDir").onclick = () => openPicker($("#llamaServerDir").value.trim(), "llama");
  $("#llamaServer").onchange = (e) => { store.llama_server = e.target.value.trim(); save(); refreshSide(); };
  $("#backend").onchange = (e) => { store.backend = e.target.value; save(); refreshSide(); };
  $("#host").onchange = (e) => { store.host = e.target.value.trim() || "127.0.0.1"; save(); refreshSide(); };
  $("#port").onchange = (e) => { store.port = parseInt(e.target.value, 10) || 8081; save(); refreshSide(); };
  $("#checkVersion").onclick = async () => {
    $("#versionOut").textContent = "…";
    progShow(t().taskVersion, store.llama_server || "llama-server");
    try {
      $("#versionOut").textContent = await invoke("check_version", { program: store.llama_server || "llama-server" });
      toast($("#versionOut").textContent);
    } catch (_) {
      $("#versionOut").textContent = t().versionFail;
      toast(t().taskFailed + t().versionFail);
    } finally { progHide(); }
  };
  $("#runBtn").onclick = run;
  $("#stopBtn").onclick = stop;
  $("#miniBtn").onclick = () => setMini(true);
  $("#expandBtn").onclick = (e) => { e.stopPropagation(); setMini(false); };
  $("#pinBtn").onclick = async (e) => {
    e.stopPropagation();
    await flushSave();
    store = await invoke("set_mini_always_on_top", { enabled: !store.mini_always_on_top });
    applyMiniUI();
  };
  $("#miniStopBtn").onclick = stop;
  $("#miniView").addEventListener("dblclick", (e) => {
    if (e.target.closest("button, .bm-item")) return;
    setMini(false);
  });
  $("#clearLog").onclick = async () => { await invoke("clear_logs"); $("#log").textContent = ""; logCursor = 0; };
  $("#copyCmd").onclick = () => { navigator.clipboard.writeText($("#cmdPreview").value); toast(t().copied); };
  $("#copyApi").onclick = () => { navigator.clipboard.writeText($("#apiUrl").value); toast(t().copied); };
  $("#savePreset").onclick = () => {
    if (!selected) { toast(t().pickModelFirst); return; }
    const name = $("#presetName").value.trim();
    if (!name) { toast(t().presetNameNeeded); return; }
    readForm();
    const list = store.presets[selected.path] || [];
    const existing = list.find((p) => p.name === name);
    if (existing) existing.options = { ...effectiveOptions() };
    else list.push({ name, options: { ...effectiveOptions() } });
    store.presets[selected.path] = list;
    save(); renderPresets(); renderBookmarks();
    toast(t().presetSaved(name));
  };
  for (const b of $$("[data-rec]")) {
    b.onclick = async () => {
      if (!selected) { toast(t().pickModelFirst); return; }
      const rec = await invoke("recommend_options", { modelSizeBytes: selected.size_bytes, mode: b.dataset.rec });
      options = rec;
      if (store.use_common) store.common = { ...rec };
      fillForm("basic", effectiveOptions());
      fillForm("adv", effectiveOptions());
      fillForm("common", store.common);
      readForm(); refreshSide();
    };
  }
  for (const tab of $$("#tabs .tab")) {
    tab.onclick = () => {
      $$("#tabs .tab").forEach((x) => x.classList.toggle("active", x === tab));
      for (const page of $$(".tabpage")) page.classList.toggle("hidden", page.id !== "tab-" + tab.dataset.tab);
    };
  }
  $("#pickDir").onclick = () => openPicker($("#modelDir").value.trim());
  $("#pickerClose").onclick = () => $("#picker").classList.add("hidden");
  $("#pickerUp").onclick = () => { pickerDir = parentDir(pickerDir); renderPicker(); };
  $("#pickerPath").addEventListener("keydown", (e) => {
    if (e.key === "Enter") { pickerDir = e.target.value.trim(); renderPicker(); }
  });
  $("#pickerUse").onclick = () => {
    const chosen = $("#pickerPath").value.trim() || pickerDir;
    $("#picker").classList.add("hidden");
    if (pickerTarget === "llama") {
      $("#llamaServerDir").value = chosen;
      applyLlamaDir(chosen);
    } else {
      $("#modelDir").value = chosen;
      scan();
    }
  };

  applyI18n();
  applyMiniUI();
  renderChips();
  renderStatus();
  refreshSide();
  if ((store.auto_scan || store.mini) && store.model_dir) await scan(!!store.mini);
  setInterval(poll, 1000);
  poll();
}

init();
