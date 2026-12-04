# WhisperVie

Ứng dụng desktop viết bằng **Rust** (`eframe`/`egui`) giúp chuyển đổi video/audio (`.mp4`, `.mkv`, `.mov`, `.mp3`, `.wav`, `.m4a`, `.flac`...) sang phụ đề **`.srt`** chuẩn khớp giờ và dịch đa ngôn ngữ **100% Local Offline**, tự động tương thích mọi phần cứng **CPU / NVIDIA CUDA / AMD & Intel Vulkan**.

- **Bản phát hành siêu nhẹ (Lite Portable)**: chỉ gồm 1 file chạy `whisper-vie.exe` (~6 MB, nén `.zip` ~3 MB, không mở cửa sổ terminal), **không đóng gói sẵn model AI nặng**. Mở app lên bạn tự chọn và tải đúng model/engine mình muốn.
- **Chạy gọn trong 1 thư mục duy nhất**: không ghi file rác ra `%APPDATA%` hay Registry; mọi cấu hình, engine và model nằm trọn trong thư mục chứa app.

---

## Tính năng nổi bật

- **Tương thích mọi CPU & GPU (`Tự động`, `Chỉ GPU`, `CPU + GPU`, `Chỉ CPU`)**:
  - Tự động phát hiện CPU, GPU NVIDIA (CUDA + dung lượng VRAM), GPU AMD/Intel (Vulkan) hoặc máy chỉ có CPU.
  - Tự tải đúng Engine phù hợp phần cứng và tự cân bằng số `GPU Layers` cho máy VRAM nhỏ (4–6 GB).
- **Speech-to-Text Local (`whisper.cpp`)**:
  - Hỗ trợ 2 model tùy chọn tải trong app: `large-v3-turbo` (~874 MB, nhanh gấp 6–8x) và `large-v2 Sync` (~1.08 GB, bám giờ ổn định khi có nhạc nền).
  - Tích hợp **Silero VAD** (tùy chọn), **DTW Word Alignment** (`--dtw`) và **Smart SRT Segmenter** ngắt câu tự nhiên.
- **Dịch phụ đề Local bằng Tencent Hy-MT2 (`llama.cpp`)**:
  - Tùy chọn tải `Hy-MT2 1.8B` (~1.1 GB, mặc định) hoặc `Hy-MT2 7B` (~4.5 GB, chất lượng cao) — hoặc tắt dịch để chỉ xuất bản gốc.
  - Hỗ trợ **12 ngôn ngữ đích** (`VI`, `EN`, `ZH`, `JA`, `KO`, `FR`, `DE`, `ES`, `RU`, `TH`, `ID`, `PT`), xuất đồng thời `<tên_file>.orig.srt` và từng file `<tên_file>.<mã>.srt` (tùy chọn thêm file song ngữ `-bi.srt`).
- **Tùy biến giao diện**:
  - **3 chế độ màu**: `Dark`, `Dark OLED` (`#000`), `Light`.
  - **9 ngôn ngữ giao diện**: Tiếng Việt, English, 中文 (简体), 日本語, 한국어, Français, Deutsch, Español, Русский.

---

## Cách 1: Dành cho người dùng tải về (Không cần cài môi trường code)

1. Vào mục [**Releases**](https://github.com/sswizzz/WhisperVie/releases) và tải file **`WhisperVie-v0.1.0-windows-x64-lite.zip`** (hoặc tải trực tiếp **`whisper-vie.exe`**).
2. Giải nén vào **1 thư mục riêng** trên máy (ví dụ `D:\Tools\WhisperVie\`), sau đó chạy **`whisper-vie.exe`**.
3. Chọn Engine & Model AI muốn tải ngay trong app:
   - **Cách nhanh**: bấm nút **Cài đặt AI** trên thanh tiêu đề để app tự tải **FFmpeg** (nếu máy chưa có), **Whisper Engine**, **Silero VAD**, **Llama.cpp Engine** và bộ model mặc định.
   - **Cách tự chọn từng phần**: vào **Cài đặt → Speech-to-Text** và **Cài đặt → Translation** để tải riêng từng model bạn cần (`large-v3-turbo`, `large-v2 Sync`, `Hy-MT2 1.8B`, `Hy-MT2 7B`), hoặc bấm **Xóa** bất kỳ lúc nào để giải phóng dung lượng ổ cứng.
   - *(Mẹo)* Nếu chỉ cần xuất phụ đề ngôn ngữ gốc `.orig.srt`, bạn chỉ cần **Whisper Engine** + 1 model Whisper + **FFmpeg** (không cần tải Llama.cpp và Hy-MT2).
4. Kéo thả video/audio vào ứng dụng, chọn **Ngôn ngữ gốc**, **Dịch phụ đề**, **Ngôn ngữ đích** rồi bấm **Tạo SRT**.
5. Có thể sửa trực tiếp từng câu phụ đề trong tab **Phụ đề** và bấm **Lưu SRT**.

> **Lưu ý trên Windows**: Lần đầu chạy file `.exe` chưa ký số, Windows SmartScreen có thể hiện cảnh báo; chọn **More info → Run anyway** để tiếp tục.

---

## Cách 2: Dành cho lập trình viên (Clone về tự build)

### Yêu cầu môi trường
- **Rust** (`stable`, edition 2021): cài qua [rustup.rs](https://rustup.rs/).
- **Windows Build Toolchain**:
  - Dùng `x86_64-pc-windows-msvc` (Visual Studio Build Tools C++), **hoặc**
  - Dùng `x86_64-pc-windows-gnu` kèm **MinGW-w64** (`gcc`, `ld`, `dlltool`).

### Clone và Build
```powershell
git clone https://github.com/sswizzz/WhisperVie.git
cd WhisperVie

# Chạy toàn bộ unit test
cargo test

# Build bản Release tối ưu dung lượng (tại target/release/whisper-vie.exe)
cargo build --release
```

> **Lưu ý khi dùng toolchain MinGW64 (`gnu`)**: Nếu đường dẫn thư mục chứa ký tự Unicode có dấu (ví dụ `OneDrive\Tài liệu\...`), `ld.exe`/`dlltool.exe` của MinGW có thể báo lỗi path. Hãy trỏ `CARGO_TARGET_DIR` sang một đường dẫn ASCII tạm khi build rồi xóa sau khi xong:
> ```powershell
> $env:CARGO_TARGET_DIR = "$env:TEMP\whispervie-target"
> cargo build --release
> Copy-Item "$env:TEMP\whispervie-target\release\whisper-vie.exe" ".\whisper-vie.exe" -Force
> Remove-Item "$env:TEMP\whispervie-target" -Recurse -Force
> ```

Sau khi chạy `whisper-vie.exe` từ thư mục project, app vẫn giữ nguyên kiến trúc portable (tải các engine và model vào `assets/` trong cùng thư mục).

---

## Cấu trúc thư mục Portable (sau khi tải model)

```text
WhisperVie/
├── whisper-vie.exe        # Ứng dụng chính (Windows GUI)
├── config.json            # Tự tạo khi đổi cài đặt
└── assets/
    ├── bin/               # ffmpeg.exe, whisper-cli.exe (+ CUDA DLL nếu dùng NVIDIA)
    ├── llama/             # llama-server.exe (+ DLL CUDA / Vulkan)
    ├── models/            # Silero VAD, model Whisper (.bin) và Hy-MT2 (.gguf)
    └── temp/              # File WAV/JSON tạm (tự dọn sau mỗi video)
```

Mọi dữ liệu đều nằm gọn trong thư mục `WhisperVie` — khi muốn gỡ bỏ, chỉ cần xóa thư mục này.


---

## Giấy phép (License)

Dự án được phát hành theo giấy phép **[PolyForm Noncommercial License 1.0.0](LICENSE)** (`PolyForm-Noncommercial-1.0.0`).

- **Được phép:** Sử dụng, nghiên cứu, sửa đổi và chia sẻ miễn phí cho mục đích cá nhân, học tập, nghiên cứu hoặc phi lợi nhuận.
- **Không được phép:** Sử dụng cho mục đích thương mại, bán lại, đóng gói kinh doanh, cung cấp dịch vụ thu phí (SaaS) hoặc kiếm tiền dựa trên dự án khi chưa có sự đồng ý bằng văn bản từ tác giả.

```text
Required Notice: Copyright 2026 SswiZz (https://github.com/sswizzz/WhisperVie)
```

*Lưu ý: Các thư viện và mô hình AI bên thứ ba đi kèm giữ nguyên giấy phép gốc của từng dự án.*
