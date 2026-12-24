# OMA-GGUF

![OMA-Gguf screenshot](docs/screenshot.png)

One-click llama-server launcher for GGUF models. Point it at a folder,
pick a model, press Run. Linux and Windows.

- Top: GGUF folder path, folder picker, scan, recent-folder chips
- Left: models found on disk (name, file, size, quant, arch), search, hide
- Center: run options (Context, Parallel, Batch, UBatch, GPU Layers,
  CPU MoE, KV cache, Flash Attention, Threads, Load Mode, Port),
  common settings, per-model presets, recommended values, command preview
- Left, below the models: setting bookmarks as a tree (model → its presets); click a bookmark to run that model with those settings immediately
- Right: llama-server folder (the executable is found automatically inside it, one sub-folder level deep) or direct llama-server path + version check, backend (single / Router),
  Host/Port, memory estimate, API endpoint
- Bottom: live server log
- Mini mode ([Mini] button): a small title-bar-less window with only the
  model bookmark tree, running status and a Stop button. Click a bookmark
  to start, drag the body to move, pin for always-on-top, double-click or
  the expand button to return. Mini state and position are saved.
- 10 themes (Black default), English/Korean, settings and presets saved
  in the app data folder (`~/.local/share/bufflogguf` on Linux,
  `%APPDATA%\bufflogguf` on Windows)

Double-click a model to run it immediately. Running another model stops
the previous server first. If the port is busy, a free port is used.

## Build (Linux)

```bash
unzip bufflogguf-261223-v4.zip
cd bufflogguf
./build-appimage.sh --install-deps --install
```

## Build (Windows)

Install Rust (https://rustup.rs) and the Microsoft C++ Build Tools,
then in PowerShell:

```powershell
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

The installer (.exe/.msi) appears under
`src-tauri\target\release\bundle\`. On Windows, point the llama-server folder at the folder containing
`llama-server.exe` (or set the file path directly) in Program settings.

---

# OMA-GGUF (한국어)

GGUF 모델을 클릭 한 번으로 llama-server로 실행하는 런처입니다.
폴더를 지정하고, 모델을 고르고, 실행 버튼을 누르면 됩니다.
Linux와 Windows 모두 됩니다.

- 상단: GGUF 폴더 경로, 폴더 선택, 스캔, 최근 폴더 칩
- 왼쪽: 디스크에서 찾은 모델 (이름, 파일명, 크기, 양자화, 아키텍처), 검색, 숨기기
- 가운데: 실행 옵션, 공통설정, 모델별 프리셋, 추천값, 실행 명령 미리보기
- 왼쪽 모델 아래: 설정 북마크 트리 (모델 → 프리셋들). 북마크를 클릭하면 그 모델이 그 설정으로 바로 실행됩니다
- 오른쪽: llama-server 폴더 (폴더 안에서 실행 파일을 하위 폴더 한 단계까지 자동 탐색) 또는 파일 경로 직접 지정과 버전 확인, 백엔드 (단일/Router),
  Host/Port, 메모리 예상, API 주소
- 아래: 실시간 로그
- 미니 모드 ([미니] 버튼): 타이틀바 없는 작은 창에 모델 북마크 트리와
  실행 상태, 정지 버튼만 나옵니다. 북마크 클릭이 시작, 본문 드래그로
  이동, 핀으로 항상 위, 더블클릭이나 펼치기 버튼으로 복귀합니다.
  미니 상태와 위치는 저장됩니다.
- 테마 10개 (기본 블랙), 영어/한국어, 설정과 프리셋은 앱 데이터
  폴더에 저장됩니다 (Linux `~/.local/share/bufflogguf`,
  Windows `%APPDATA%\bufflogguf`)

모델을 더블클릭하면 바로 실행됩니다. 다른 모델을 실행하면 이전
서버를 먼저 중지합니다. 포트가 사용 중이면 빈 포트로 바꿉니다.

## 빌드 (Linux)

```bash
unzip bufflogguf-261223-v4.zip
cd bufflogguf
./build-appimage.sh --install-deps --install
```

## 빌드 (Windows)

Rust(https://rustup.rs)와 Microsoft C++ Build Tools를 설치한 뒤
PowerShell에서:

```powershell
cargo install tauri-cli --version "^2" --locked
cargo tauri build
```

설치 파일(.exe/.msi)은 `src-tauri\target\release\bundle\` 아래에
생깁니다. Windows에서는 프로그램 설정에서 llama-server 폴더를
`llama-server.exe`가 든 폴더로 지정하세요 (파일 경로 직접 지정도 됩니다).

## v4 (2026-12-23)

Progress status window for long work (task name, current item, real % with bar and done/total where known, indeterminate bar where not — never a fake %), plus completion and failure notifications. Existing preview/confirm flows, design, menus and features unchanged; nothing runs automatically. Previous version v3 should not be built.
