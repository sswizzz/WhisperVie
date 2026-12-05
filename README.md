**English** | [Tiếng Việt](README.vi.md)

# WhisperVie

A desktop application written in **Rust** (`eframe`/`egui`) for converting video and audio files (`.mp4`, `.mkv`, `.mov`, `.mp3`, `.wav`, `.m4a`, `.flac`, etc.) into accurately timed **`.srt`** subtitles with **100% local offline** multilingual translation, automatically adapting to **CPU / NVIDIA CUDA / AMD & Intel Vulkan** hardware.

- **Lite Portable Release**: Ships as a single `whisper-vie.exe` binary (~6 MB, ~3 MB `.zip`, no console window), **without bundling heavy AI models**. Launch the app and download only the engines and models you need.
- **Single-Folder Portable Architecture**: Leaves nothing in `%APPDATA%` or the Windows Registry; all configuration, engines, and models live inside the application folder.

---

## Key Features

- **Universal CPU & GPU Compatibility (`Auto`, `GPU Only`, `CPU + GPU`, `CPU Only`)**:
  - Automatically detects your CPU, NVIDIA GPU (CUDA + VRAM size), AMD/Intel GPU (Vulkan), or CPU-only environment.
  - Downloads the matching engine binary for your hardware and automatically balances `GPU Layers` on lower-VRAM GPUs (4–6 GB).
- **Local Speech-to-Text (`whisper.cpp`)**:
  - Supports two selectable in-app models: `large-v3-turbo` (~874 MB, 6–8x faster) and `large-v2 Sync` (~1.08 GB, steady timing alignment even over background music).
  - Includes optional **Silero VAD**, **DTW Word Alignment** (`--dtw`), and a **Smart SRT Segmenter** for natural line and sentence breaks.
- **Local Subtitle Translation with Tencent Hy-MT2 (`llama.cpp`)**:
  - Choose between `Hy-MT2 1.8B` (~1.1 GB, default) and `Hy-MT2 7B` (~4.5 GB, higher quality) — or disable translation to export original subtitles only.
  - Supports **12 target languages** (`VI`, `EN`, `ZH`, `JA`, `KO`, `FR`, `DE`, `ES`, `RU`, `TH`, `ID`, `PT`), outputting `<filename>.orig.srt` alongside `<filename>.<code>.srt` (plus optional bilingual `.<lang>-bi.srt` files).
- **Customizable UI**:
  - **3 themes**: `Dark`, `Dark OLED` (`#000`), and `Light`.
  - **9 UI languages** selectable in **Settings → Appearance**: Tiếng Việt, English, 中文 (简体), 日本語, 한국어, Français, Deutsch, Español, Русский.

---

## Option 1: End-User Portable Guide (No Dev Setup Required)

1. Go to [**Releases**](https://github.com/sswizzz/WhisperVie/releases) and download **`WhisperVie-v0.1.1-windows-x64-lite.zip`** (or download **`whisper-vie.exe`** directly).
2. Extract it into **its own dedicated folder** (for example `D:\Tools\WhisperVie\`) and run **`whisper-vie.exe`**.
3. Download the AI engines and models right inside the app:
   - **Quick setup**: Click **Install AI** on the header bar to automatically download **FFmpeg** (if not already on your system), **Whisper Engine**, **Silero VAD**, **Llama.cpp Engine**, and the default models.
   - **Pick individual components**: Open **Settings → Speech-to-Text** and **Settings → Translation** to download only the models you want (`large-v3-turbo`, `large-v2 Sync`, `Hy-MT2 1.8B`, `Hy-MT2 7B`), or click **Delete** anytime to free up disk space.
   - *(Tip)* If you only need original-language `.orig.srt` subtitles, you only need **FFmpeg**, **Whisper Engine**, and one Whisper model (no `llama.cpp` or Hy-MT2 download required).
4. Drag and drop video/audio files into the app, choose the **Source Language**, **Translation** option, and **Target Languages**, then click **Generate SRT**.
5. You can edit any subtitle cue directly in the **Subtitles** tab and click **Save SRT**.

> **Windows Note**: On first launch of an unsigned `.exe`, Windows SmartScreen may show a warning; click **More info → Run anyway** to proceed.

---

## Option 2: Build from Source

### Prerequisites
- **Rust** (`stable`, edition 2021): install via [rustup.rs](https://rustup.rs/).
- **Windows Build Toolchain**:
  - `x86_64-pc-windows-msvc` (Visual Studio C++ Build Tools), **or**
  - `x86_64-pc-windows-gnu` with **MinGW-w64** (`gcc`, `ld`, `dlltool`).

### Clone & Build
```powershell
git clone https://github.com/sswizzz/WhisperVie.git
cd WhisperVie

# Run all unit tests
cargo test

# Build size-optimized Release binary (target/release/whisper-vie.exe)
cargo build --release
```

> **Tip for Windows MinGW64 (`gnu`) toolchain**: If your workspace path contains non-ASCII/accented Unicode characters (e.g., `OneDrive\Tài liệu\...`), MinGW's `ld.exe`/`dlltool.exe` may fail on the path. Point `CARGO_TARGET_DIR` to a temporary ASCII path while building and clean it up afterward:
> ```powershell
> $env:CARGO_TARGET_DIR = "$env:TEMP\whispervie-target"
> cargo build --release
> Copy-Item "$env:TEMP\whispervie-target\release\whisper-vie.exe" ".\whisper-vie.exe" -Force
> Remove-Item "$env:TEMP\whispervie-target" -Recurse -Force
> ```

Running `whisper-vie.exe` from the project directory preserves the same portable layout (engines and models are downloaded into `assets/` next to the executable).

---

## Portable Directory Structure (After Downloading Models)

```text
WhisperVie/
├── whisper-vie.exe        # Main Windows GUI executable
├── config.json            # Auto-created when settings are modified
└── assets/
    ├── bin/               # ffmpeg.exe, whisper-cli.exe (+ CUDA DLLs on NVIDIA)
    ├── llama/             # llama-server.exe (+ CUDA / Vulkan DLLs)
    ├── models/            # Silero VAD, Whisper models (.bin), and Hy-MT2 (.gguf)
    └── temp/              # Temporary WAV/JSON files (auto-cleaned after each job)
```

Everything stays self-contained inside the `WhisperVie` folder — to uninstall, simply delete the folder.

---

## License

This project is licensed under the [GNU Affero General Public License v3.0 (AGPL-3.0)](LICENSE).
