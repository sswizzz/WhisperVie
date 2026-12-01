use crate::core::config::{
    AppTheme, ComputeMode, HyMtModel, SourceLanguage, TargetLanguage, TranslationProvider, UiLang,
    WhisperModel,
};

pub struct Strings {
    // Header
    pub nav_settings: &'static str,
    pub nav_back: &'static str,
    pub btn_cancel: &'static str,
    pub btn_install_ai: &'static str,
    pub status_ready: &'static str,

    // Sidebar
    pub sec_stt: &'static str,
    pub sec_source_lang: &'static str,
    pub sec_translate: &'static str,
    pub sec_target_lang: &'static str,
    pub sec_export: &'static str,
    pub model_ready_suffix: &'static str,
    pub model_missing_suffix: &'static str,
    pub export_orig_only: &'static str,
    pub export_orig_plus: &'static str,

    // Home main area
    pub drop_title: &'static str,
    pub btn_pick_files: &'static str,
    pub btn_add_files: &'static str,
    pub btn_clear: &'static str,
    pub btn_stop: &'static str,
    pub btn_generate_srt: &'static str,
    pub btn_open_folder: &'static str,
    pub status_pending: &'static str,
    pub tab_subtitles: &'static str,
    pub tab_log: &'static str,
    pub btn_save_srt: &'static str,
    pub empty_subtitles_hint: &'static str,
    pub track_orig_label: &'static str,

    // Toasts / status / stages
    pub err_no_ffmpeg: &'static str,
    pub err_missing_ai: &'static str,
    pub msg_download_ok: &'static str,
    pub msg_stopped: &'static str,
    pub msg_all_failed: &'static str,
    pub msg_partial_failed: &'static str,
    pub msg_done_orig_only: &'static str,
    pub msg_done_orig_and_one: &'static str,
    pub msg_done_orig_and_many: &'static str,
    pub msg_saved_edits: &'static str,
    pub err_save_prefix: &'static str,
    pub err_delete_prefix: &'static str,
    pub msg_reset_done: &'static str,
    pub stage_init: &'static str,
    pub stage_extract: &'static str,
    pub stage_transcribe: &'static str,
    pub stage_align: &'static str,
    pub stage_translate: &'static str,

    // Settings rail & tabs
    pub settings_title: &'static str,
    pub settings_search_hint: &'static str,
    pub tab_hardware: &'static str,
    pub tab_appearance: &'static str,
    pub tab_stt: &'static str,
    pub tab_translation: &'static str,
    pub settings_tab_subtitles: &'static str,
    pub tab_about: &'static str,

    // Settings -> Hardware
    pub sec_detected_hw: &'static str,
    pub threads_unit: &'static str,
    pub backend_applied: &'static str,
    pub sec_compute_mode: &'static str,
    pub sec_resources: &'static str,
    pub slider_cpu_threads_prefix: &'static str,
    pub slider_cpu_threads_using: &'static str,
    pub slider_gpu_layers_hybrid: &'static str,

    // Settings -> Appearance
    pub sec_theme_mode: &'static str,
    pub sec_app_language: &'static str,

    // Settings -> Speech-to-Text
    pub sec_whisper_engine: &'static str,
    pub btn_download_default: &'static str,
    pub desc_whisper_engine: &'static str,
    pub desc_silero_vad: &'static str,
    pub status_installed: &'static str,
    pub status_downloaded: &'static str,
    pub btn_download: &'static str,
    pub btn_delete: &'static str,
    pub sec_stt_align: &'static str,

    // Settings -> Translation
    pub sec_hymt_engine: &'static str,
    pub desc_llama_engine: &'static str,
    pub sec_translation_cfg: &'static str,
    pub label_default_translator: &'static str,
    pub slider_gpu_layers_auto: &'static str,

    // Settings -> Subtitles
    pub sec_srt_format: &'static str,
    pub chk_bilingual_srt: &'static str,
    pub slider_max_chars: &'static str,
    pub slider_max_secs: &'static str,
    pub sec_output_dir: &'static str,
    pub output_same_as_input: &'static str,
    pub btn_open_assets: &'static str,
    pub btn_default: &'static str,
    pub btn_choose: &'static str,

    // Settings -> About
    pub about_desc: &'static str,
    pub not_found: &'static str,
    pub label_app_dir: &'static str,
    pub btn_reset_defaults: &'static str,
}

static VI: Strings = Strings {
    nav_settings: "Cài đặt",
    nav_back: "Quay lại",
    btn_cancel: "Hủy",
    btn_install_ai: "Cài đặt AI",
    status_ready: "Sẵn sàng",

    sec_stt: "SPEECH-TO-TEXT",
    sec_source_lang: "NGÔN NGỮ GỐC",
    sec_translate: "DỊCH PHỤ ĐỀ",
    sec_target_lang: "NGÔN NGỮ ĐÍCH",
    sec_export: "XUẤT FILE",
    model_ready_suffix: "sẵn sàng",
    model_missing_suffix: "chưa tải",
    export_orig_only: "Lưu bản gốc: .orig.srt",
    export_orig_plus: "Lưu: .orig.srt +",

    drop_title: "Thả video hoặc audio vào đây",
    btn_pick_files: "Chọn file",
    btn_add_files: "Thêm file",
    btn_clear: "Xóa",
    btn_stop: "Dừng",
    btn_generate_srt: "Tạo SRT",
    btn_open_folder: "Mở thư mục",
    status_pending: "Chờ",
    tab_subtitles: "Phụ đề",
    tab_log: "Nhật ký",
    btn_save_srt: "Lưu SRT",
    empty_subtitles_hint: "Phụ đề sau khi tạo sẽ hiển thị ở đây.",
    track_orig_label: "Gốc",

    err_no_ffmpeg: "Chưa tìm thấy FFmpeg.",
    err_missing_ai: "Thiếu Engine hoặc Model cần thiết. Bấm 'Cài đặt AI' hoặc vào Cài đặt.",
    msg_download_ok: "Đã tải và cài đặt thành công.",
    msg_stopped: "Đã dừng xử lý.",
    msg_all_failed: "Xử lý thất bại ({failed} file lỗi — xem Nhật ký).",
    msg_partial_failed: "Hoàn tất {succeeded} file, lỗi {failed} file.",
    msg_done_orig_only: "Đã xuất {succeeded} file .orig.srt",
    msg_done_orig_and_one: "Hoàn tất {succeeded} file (.orig.srt + .{code}.srt)",
    msg_done_orig_and_many: "Hoàn tất {succeeded} file (.orig.srt + {count} bản dịch)",
    msg_saved_edits: "Đã lưu chỉnh sửa ({label}).",
    err_save_prefix: "Lỗi lưu:",
    err_delete_prefix: "Lỗi xóa:",
    msg_reset_done: "Đã khôi phục cài đặt mặc định.",
    stage_init: "Khởi tạo...",
    stage_extract: "Tách âm thanh...",
    stage_transcribe: "Nhận diện...",
    stage_align: "Khớp giờ...",
    stage_translate: "Đang dịch...",

    settings_title: "Cài đặt",
    settings_search_hint: "Tìm trong cài đặt",
    tab_hardware: "Phần cứng",
    tab_appearance: "Giao diện",
    tab_stt: "Speech-to-Text",
    tab_translation: "Translation",
    settings_tab_subtitles: "Phụ đề & Xuất",
    tab_about: "Giới thiệu",

    sec_detected_hw: "THIẾT BỊ PHÁT HIỆN",
    threads_unit: "luồng",
    backend_applied: "Backend áp dụng",
    sec_compute_mode: "CHẾ ĐỘ TÍNH TOÁN (CPU / GPU)",
    sec_resources: "TÀI NGUYÊN (0 = TỰ ĐỘNG)",
    slider_cpu_threads_prefix: "CPU Threads",
    slider_cpu_threads_using: "hiện dùng",
    slider_gpu_layers_hybrid: "GPU Layers (chế độ CPU + GPU)",

    sec_theme_mode: "CHẾ ĐỘ GIAO DIỆN",
    sec_app_language: "NGÔN NGỮ ỨNG DỤNG",

    sec_whisper_engine: "ENGINE & MODEL WHISPER",
    btn_download_default: "Tải bộ mặc định",
    desc_whisper_engine: "Bắt buộc để chạy các model Whisper (chuyển giọng nói thành văn bản).",
    desc_silero_vad: "Tùy chọn (khuyên dùng) — lọc khoảng lặng/nhạc nền, chống lặp chữ và bám mốc giờ sát hơn.",
    status_installed: "Đã cài",
    status_downloaded: "Đã tải",
    btn_download: "Tải",
    btn_delete: "Xóa",
    sec_stt_align: "NHẬN DIỆN & CĂN CHỈNH THỜI GIAN",

    sec_hymt_engine: "ENGINE & MODEL HY-MT2 LOCAL",
    desc_llama_engine: "Bắt buộc nếu dùng dịch Local (Hy-MT2); không cần nếu chỉ xuất bản gốc.",
    sec_translation_cfg: "CẤU HÌNH DỊCH",
    label_default_translator: "Bộ dịch mặc định:",
    slider_gpu_layers_auto: "GPU Layers (0 = tự động theo VRAM)",

    sec_srt_format: "ĐỊNH DẠNG PHỤ ĐỀ SRT",
    chk_bilingual_srt: "Xuất thêm file song ngữ (.<lang>-bi.srt)",
    slider_max_chars: "Ký tự tối đa / dòng",
    slider_max_secs: "Giây tối đa / câu",
    sec_output_dir: "THƯ MỤC LƯU",
    output_same_as_input: "Cùng thư mục video/audio gốc",
    btn_open_assets: "Mở assets",
    btn_default: "Mặc định",
    btn_choose: "Chọn...",

    about_desc: "Ứng dụng Rust chuyển Video/Audio sang phụ đề .SRT đa ngôn ngữ 100% Local (CPU / GPU).",
    not_found: "Chưa có",
    label_app_dir: "Thư mục app",
    btn_reset_defaults: "Đặt lại cài đặt mặc định",
};

static EN: Strings = Strings {
    nav_settings: "Settings",
    nav_back: "Back",
    btn_cancel: "Cancel",
    btn_install_ai: "Install AI",
    status_ready: "Ready",

    sec_stt: "SPEECH-TO-TEXT",
    sec_source_lang: "SOURCE LANGUAGE",
    sec_translate: "TRANSLATION",
    sec_target_lang: "TARGET LANGUAGES",
    sec_export: "EXPORT",
    model_ready_suffix: "ready",
    model_missing_suffix: "not downloaded",
    export_orig_only: "Save original: .orig.srt",
    export_orig_plus: "Save: .orig.srt +",

    drop_title: "Drop video or audio files here",
    btn_pick_files: "Select files",
    btn_add_files: "Add files",
    btn_clear: "Clear",
    btn_stop: "Stop",
    btn_generate_srt: "Generate SRT",
    btn_open_folder: "Open folder",
    status_pending: "Queued",
    tab_subtitles: "Subtitles",
    tab_log: "Logs",
    btn_save_srt: "Save SRT",
    empty_subtitles_hint: "Generated subtitles will appear here.",
    track_orig_label: "Orig",

    err_no_ffmpeg: "FFmpeg was not found.",
    err_missing_ai: "Required Engine or Model is missing. Click 'Install AI' or open Settings.",
    msg_download_ok: "Downloaded and installed successfully.",
    msg_stopped: "Processing stopped.",
    msg_all_failed: "Processing failed ({failed} file(s) failed — check Logs).",
    msg_partial_failed: "Completed {succeeded} file(s), {failed} failed.",
    msg_done_orig_only: "Exported {succeeded} .orig.srt file(s)",
    msg_done_orig_and_one: "Completed {succeeded} file(s) (.orig.srt + .{code}.srt)",
    msg_done_orig_and_many: "Completed {succeeded} file(s) (.orig.srt + {count} translations)",
    msg_saved_edits: "Saved changes ({label}).",
    err_save_prefix: "Save failed:",
    err_delete_prefix: "Delete failed:",
    msg_reset_done: "Restored default settings.",
    stage_init: "Initializing...",
    stage_extract: "Extracting audio...",
    stage_transcribe: "Transcribing...",
    stage_align: "Aligning timing...",
    stage_translate: "Translating...",

    settings_title: "Settings",
    settings_search_hint: "Search settings",
    tab_hardware: "Hardware",
    tab_appearance: "Appearance",
    tab_stt: "Speech-to-Text",
    tab_translation: "Translation",
    settings_tab_subtitles: "Subtitles & Export",
    tab_about: "About",

    sec_detected_hw: "DETECTED HARDWARE",
    threads_unit: "threads",
    backend_applied: "Active backends",
    sec_compute_mode: "COMPUTE MODE (CPU / GPU)",
    sec_resources: "RESOURCES (0 = AUTO)",
    slider_cpu_threads_prefix: "CPU Threads",
    slider_cpu_threads_using: "in use",
    slider_gpu_layers_hybrid: "GPU Layers (CPU + GPU hybrid mode)",

    sec_theme_mode: "THEME",
    sec_app_language: "APP LANGUAGE",

    sec_whisper_engine: "WHISPER ENGINE & MODELS",
    btn_download_default: "Download defaults",
    desc_whisper_engine: "Required to run Whisper models (speech-to-text transcription).",
    desc_silero_vad: "Optional (recommended) — filters silence/music, prevents repetition and improves timing.",
    status_installed: "Installed",
    status_downloaded: "Downloaded",
    btn_download: "Download",
    btn_delete: "Delete",
    sec_stt_align: "RECOGNITION & ALIGNMENT",

    sec_hymt_engine: "HY-MT2 LOCAL ENGINE & MODELS",
    desc_llama_engine: "Required for local Hy-MT2 translation; optional if exporting original SRT only.",
    sec_translation_cfg: "TRANSLATION SETTINGS",
    label_default_translator: "Default translator:",
    slider_gpu_layers_auto: "GPU Layers (0 = auto by VRAM)",

    sec_srt_format: "SRT SUBTITLE FORMAT",
    chk_bilingual_srt: "Also export bilingual file (.<lang>-bi.srt)",
    slider_max_chars: "Max chars / line",
    slider_max_secs: "Max seconds / cue",
    sec_output_dir: "OUTPUT DIRECTORY",
    output_same_as_input: "Same folder as source media",
    btn_open_assets: "Open assets",
    btn_default: "Default",
    btn_choose: "Browse...",

    about_desc: "100% local Rust desktop app converting Video/Audio into multilingual .SRT subtitles (CPU / GPU).",
    not_found: "Not found",
    label_app_dir: "App folder",
    btn_reset_defaults: "Reset to defaults",
};

static ZH: Strings = Strings {
    nav_settings: "设置",
    nav_back: "返回",
    btn_cancel: "取消",
    btn_install_ai: "安装 AI",
    status_ready: "就绪",

    sec_stt: "语音识别",
    sec_source_lang: "源语言",
    sec_translate: "字幕翻译",
    sec_target_lang: "目标语言",
    sec_export: "导出文件",
    model_ready_suffix: "已就绪",
    model_missing_suffix: "未下载",
    export_orig_only: "仅保存原文：.orig.srt",
    export_orig_plus: "保存：.orig.srt +",

    drop_title: "将视频或音频拖放到此处",
    btn_pick_files: "选择文件",
    btn_add_files: "添加文件",
    btn_clear: "清空",
    btn_stop: "停止",
    btn_generate_srt: "生成 SRT",
    btn_open_folder: "打开文件夹",
    status_pending: "等待中",
    tab_subtitles: "字幕",
    tab_log: "日志",
    btn_save_srt: "保存 SRT",
    empty_subtitles_hint: "生成的字幕将显示在这里。",
    track_orig_label: "原文",

    err_no_ffmpeg: "未找到 FFmpeg。",
    err_missing_ai: "缺少必要的引擎或模型。请点击“安装 AI”或进入设置。",
    msg_download_ok: "下载并安装成功。",
    msg_stopped: "已停止处理。",
    msg_all_failed: "处理失败（{failed} 个文件出错 — 请查看日志）。",
    msg_partial_failed: "完成 {succeeded} 个文件，失败 {failed} 个文件。",
    msg_done_orig_only: "已导出 {succeeded} 个 .orig.srt 文件",
    msg_done_orig_and_one: "已完成 {succeeded} 个文件（.orig.srt + .{code}.srt）",
    msg_done_orig_and_many: "已完成 {succeeded} 个文件（.orig.srt + {count} 种译文）",
    msg_saved_edits: "已保存修改（{label}）。",
    err_save_prefix: "保存失败：",
    err_delete_prefix: "删除失败：",
    msg_reset_done: "已恢复默认设置。",
    stage_init: "正在初始化...",
    stage_extract: "正在提取音频...",
    stage_transcribe: "正在识别...",
    stage_align: "正在对齐时间轴...",
    stage_translate: "正在翻译...",

    settings_title: "设置",
    settings_search_hint: "搜索设置",
    tab_hardware: "硬件",
    tab_appearance: "外观",
    tab_stt: "语音识别",
    tab_translation: "本地翻译",
    settings_tab_subtitles: "字幕与导出",
    tab_about: "关于",

    sec_detected_hw: "已检测硬件",
    threads_unit: "线程",
    backend_applied: "当前后端",
    sec_compute_mode: "计算模式 (CPU / GPU)",
    sec_resources: "资源分配 (0 = 自动)",
    slider_cpu_threads_prefix: "CPU 线程数",
    slider_cpu_threads_using: "当前使用",
    slider_gpu_layers_hybrid: "GPU 层数 (CPU + GPU 混合模式)",

    sec_theme_mode: "主题模式",
    sec_app_language: "界面语言",

    sec_whisper_engine: "WHISPER 引擎与模型",
    btn_download_default: "下载默认套件",
    desc_whisper_engine: "运行 Whisper 语音识别模型所必需。",
    desc_silero_vad: "可选（推荐）— 过滤静音与背景音，减少重复并提高时间轴精度。",
    status_installed: "已安装",
    status_downloaded: "已下载",
    btn_download: "下载",
    btn_delete: "删除",
    sec_stt_align: "识别与时间轴对齐",

    sec_hymt_engine: "HY-MT2 本地引擎与模型",
    desc_llama_engine: "使用本地 Hy-MT2 翻译时必需；仅导出原文字幕时无需下载。",
    sec_translation_cfg: "翻译设置",
    label_default_translator: "默认翻译器：",
    slider_gpu_layers_auto: "GPU 层数 (0 = 按显存自动分配)",

    sec_srt_format: "SRT 字幕格式",
    chk_bilingual_srt: "同时导出双语字幕 (.<lang>-bi.srt)",
    slider_max_chars: "每行最大字符数",
    slider_max_secs: "每条最长秒数",
    sec_output_dir: "输出目录",
    output_same_as_input: "与原视频/音频同目录",
    btn_open_assets: "打开 assets",
    btn_default: "默认",
    btn_choose: "选择...",

    about_desc: "100% 本地离线运行的 Rust 桌面工具，将视频/音频转为多语言 .SRT 字幕 (CPU / GPU)。",
    not_found: "未找到",
    label_app_dir: "程序目录",
    btn_reset_defaults: "恢复默认设置",
};

static JA: Strings = Strings {
    nav_settings: "設定",
    nav_back: "戻る",
    btn_cancel: "キャンセル",
    btn_install_ai: "AI を導入",
    status_ready: "準備完了",

    sec_stt: "音声認識",
    sec_source_lang: "元の言語",
    sec_translate: "字幕翻訳",
    sec_target_lang: "翻訳先の言語",
    sec_export: "出力",
    model_ready_suffix: "準備完了",
    model_missing_suffix: "未ダウンロード",
    export_orig_only: "原文のみ保存: .orig.srt",
    export_orig_plus: "保存: .orig.srt +",

    drop_title: "動画または音声ファイルをここにドロップ",
    btn_pick_files: "ファイルを選択",
    btn_add_files: "追加",
    btn_clear: "クリア",
    btn_stop: "停止",
    btn_generate_srt: "SRT 作成",
    btn_open_folder: "フォルダを開く",
    status_pending: "待機中",
    tab_subtitles: "字幕",
    tab_log: "ログ",
    btn_save_srt: "SRT 保存",
    empty_subtitles_hint: "生成された字幕がここに表示されます。",
    track_orig_label: "原文",

    err_no_ffmpeg: "FFmpeg が見つかりません。",
    err_missing_ai: "必要なエンジンまたはモデルが不足しています。「AI を導入」または設定からダウンロードしてください。",
    msg_download_ok: "ダウンロードとインストールが完了しました。",
    msg_stopped: "処理を停止しました。",
    msg_all_failed: "処理に失敗しました（{failed} 件のエラー — ログを確認）。",
    msg_partial_failed: "{succeeded} 件完了、{failed} 件失敗。",
    msg_done_orig_only: "{succeeded} 件の .orig.srt を出力しました",
    msg_done_orig_and_one: "{succeeded} 件完了（.orig.srt + .{code}.srt）",
    msg_done_orig_and_many: "{succeeded} 件完了（.orig.srt + {count} 言語の翻訳）",
    msg_saved_edits: "編集を保存しました（{label}）。",
    err_save_prefix: "保存エラー:",
    err_delete_prefix: "削除エラー:",
    msg_reset_done: "デフォルト設定に戻しました。",
    stage_init: "初期化中...",
    stage_extract: "音声を抽出中...",
    stage_transcribe: "文字起こし中...",
    stage_align: "タイミング調整中...",
    stage_translate: "翻訳中...",

    settings_title: "設定",
    settings_search_hint: "設定を検索",
    tab_hardware: "ハードウェア",
    tab_appearance: "外観",
    tab_stt: "音声認識",
    tab_translation: "翻訳",
    settings_tab_subtitles: "字幕と出力",
    tab_about: "アプリ情報",

    sec_detected_hw: "検出されたハードウェア",
    threads_unit: "スレッド",
    backend_applied: "使用バックエンド",
    sec_compute_mode: "演算モード (CPU / GPU)",
    sec_resources: "リソース設定 (0 = 自動)",
    slider_cpu_threads_prefix: "CPU スレッド数",
    slider_cpu_threads_using: "使用中",
    slider_gpu_layers_hybrid: "GPU レイヤー数 (CPU + GPU 併用)",

    sec_theme_mode: "テーマ",
    sec_app_language: "表示言語",

    sec_whisper_engine: "WHISPER エンジン & モデル",
    btn_download_default: "標準セットを取得",
    desc_whisper_engine: "Whisper モデルの実行に必須です（音声文字起こし）。",
    desc_silero_vad: "任意（推奨）— 無音やBGMを除去し、繰り返し防止と時刻精度を向上します。",
    status_installed: "導入済み",
    status_downloaded: "取得済み",
    btn_download: "取得",
    btn_delete: "削除",
    sec_stt_align: "認識とタイミング同期",

    sec_hymt_engine: "HY-MT2 ローカルエンジン & モデル",
    desc_llama_engine: "ローカル翻訳（Hy-MT2）に必須です。原文のみ出力する場合は不要です。",
    sec_translation_cfg: "翻訳設定",
    label_default_translator: "標準の翻訳モデル:",
    slider_gpu_layers_auto: "GPU レイヤー数 (0 = VRAM に応じて自動)",

    sec_srt_format: "SRT 字幕フォーマット",
    chk_bilingual_srt: "バイリンガル字幕も出力する (.<lang>-bi.srt)",
    slider_max_chars: "1行の最大文字数",
    slider_max_secs: "1字幕の最大秒数",
    sec_output_dir: "出力先フォルダ",
    output_same_as_input: "元の動画/音声と同じフォルダ",
    btn_open_assets: "assets を開く",
    btn_default: "既定",
    btn_choose: "選択...",

    about_desc: "完全ローカル動作の Rust 製ツール。動画/音声を多言語 .SRT 字幕に変換します (CPU / GPU)。",
    not_found: "未検出",
    label_app_dir: "アプリフォルダ",
    btn_reset_defaults: "設定を初期化",
};

static KO: Strings = Strings {
    nav_settings: "설정",
    nav_back: "뒤로",
    btn_cancel: "취소",
    btn_install_ai: "AI 설치",
    status_ready: "준비됨",

    sec_stt: "음성 인식",
    sec_source_lang: "원본 언어",
    sec_translate: "자막 번역",
    sec_target_lang: "번역 언어",
    sec_export: "내보내기",
    model_ready_suffix: "준비됨",
    model_missing_suffix: "미설치",
    export_orig_only: "원본만 저장: .orig.srt",
    export_orig_plus: "저장: .orig.srt +",

    drop_title: "동영상 또는 오디오 파일을 여기에 놓으세요",
    btn_pick_files: "파일 선택",
    btn_add_files: "파일 추가",
    btn_clear: "비우기",
    btn_stop: "중지",
    btn_generate_srt: "SRT 생성",
    btn_open_folder: "폴더 열기",
    status_pending: "대기 중",
    tab_subtitles: "자막",
    tab_log: "로그",
    btn_save_srt: "SRT 저장",
    empty_subtitles_hint: "생성된 자막이 여기에 표시됩니다.",
    track_orig_label: "원본",

    err_no_ffmpeg: "FFmpeg를 찾을 수 없습니다.",
    err_missing_ai: "필수 엔진 또는 모델이 없습니다. 'AI 설치'를 누르거나 설정을 확인하세요.",
    msg_download_ok: "다운로드 및 설치가 완료되었습니다.",
    msg_stopped: "처리가 중지되었습니다.",
    msg_all_failed: "처리 실패 ({failed}개 파일 오류 — 로그 확인).",
    msg_partial_failed: "{succeeded}개 완료, {failed}개 실패.",
    msg_done_orig_only: "{succeeded}개의 .orig.srt 파일 내보내기 완료",
    msg_done_orig_and_one: "{succeeded}개 완료 (.orig.srt + .{code}.srt)",
    msg_done_orig_and_many: "{succeeded}개 완료 (.orig.srt + {count}개 번역)",
    msg_saved_edits: "변경 사항을 저장했습니다 ({label}).",
    err_save_prefix: "저장 오류:",
    err_delete_prefix: "삭제 오류:",
    msg_reset_done: "기본 설정으로 복원했습니다.",
    stage_init: "초기화 중...",
    stage_extract: "오디오 추출 중...",
    stage_transcribe: "음성 인식 중...",
    stage_align: "싱크 정렬 중...",
    stage_translate: "번역 중...",

    settings_title: "설정",
    settings_search_hint: "설정 검색",
    tab_hardware: "하드웨어",
    tab_appearance: "화면",
    tab_stt: "음성 인식",
    tab_translation: "번역",
    settings_tab_subtitles: "자막 및 출력",
    tab_about: "정보",

    sec_detected_hw: "감지된 하드웨어",
    threads_unit: "스레드",
    backend_applied: "적용된 백엔드",
    sec_compute_mode: "연산 모드 (CPU / GPU)",
    sec_resources: "리소스 (0 = 자동)",
    slider_cpu_threads_prefix: "CPU 스레드",
    slider_cpu_threads_using: "사용 중",
    slider_gpu_layers_hybrid: "GPU 레이어 (CPU + GPU 하이브리드)",

    sec_theme_mode: "테마 모드",
    sec_app_language: "앱 언어",

    sec_whisper_engine: "WHISPER 엔진 및 모델",
    btn_download_default: "기본 패키지 받기",
    desc_whisper_engine: "Whisper 모델 실행에 필수입니다 (음성을 텍스트로 변환).",
    desc_silero_vad: "선택 사항(권장) — 무음/배경음을 걸러 반복을 줄이고 싱크를 정밀하게 맞춥니다.",
    status_installed: "설치됨",
    status_downloaded: "다운로드됨",
    btn_download: "다운로드",
    btn_delete: "삭제",
    sec_stt_align: "인식 및 시간 동기화",

    sec_hymt_engine: "HY-MT2 로컬 엔진 및 모델",
    desc_llama_engine: "로컬 Hy-MT2 번역 시 필수이며, 원본만 내보낼 때는 필요하지 않습니다.",
    sec_translation_cfg: "번역 설정",
    label_default_translator: "기본 번역기:",
    slider_gpu_layers_auto: "GPU 레이어 (0 = VRAM 기준 자동)",

    sec_srt_format: "SRT 자막 형식",
    chk_bilingual_srt: "이중 언어 파일 추가 내보내기 (.<lang>-bi.srt)",
    slider_max_chars: "줄당 최대 글자 수",
    slider_max_secs: "자막당 최대 초",
    sec_output_dir: "저장 폴더",
    output_same_as_input: "원본 미디어와 같은 폴더",
    btn_open_assets: "assets 열기",
    btn_default: "기본값",
    btn_choose: "선택...",

    about_desc: "100% 로컬로 동작하는 Rust 기반 다국어 .SRT 자막 생성 앱 (CPU / GPU).",
    not_found: "없음",
    label_app_dir: "앱 폴더",
    btn_reset_defaults: "기본 설정으로 초기화",
};

static FR: Strings = Strings {
    nav_settings: "Paramètres",
    nav_back: "Retour",
    btn_cancel: "Annuler",
    btn_install_ai: "Installer l'IA",
    status_ready: "Prêt",

    sec_stt: "SPEECH-TO-TEXT",
    sec_source_lang: "LANGUE SOURCE",
    sec_translate: "TRADUCTION",
    sec_target_lang: "LANGUES CIBLES",
    sec_export: "EXPORT",
    model_ready_suffix: "prêt",
    model_missing_suffix: "non téléchargé",
    export_orig_only: "Original uniquement : .orig.srt",
    export_orig_plus: "Enregistrer : .orig.srt +",

    drop_title: "Déposez vos vidéos ou fichiers audio ici",
    btn_pick_files: "Choisir des fichiers",
    btn_add_files: "Ajouter",
    btn_clear: "Effacer",
    btn_stop: "Arrêter",
    btn_generate_srt: "Créer SRT",
    btn_open_folder: "Ouvrir le dossier",
    status_pending: "En attente",
    tab_subtitles: "Sous-titres",
    tab_log: "Journaux",
    btn_save_srt: "Enregistrer SRT",
    empty_subtitles_hint: "Les sous-titres générés s'afficheront ici.",
    track_orig_label: "Orig",

    err_no_ffmpeg: "FFmpeg introuvable.",
    err_missing_ai: "Moteur ou modèle requis manquant. Cliquez sur « Installer l'IA » ou ouvrez les Paramètres.",
    msg_download_ok: "Téléchargement et installation réussis.",
    msg_stopped: "Traitement arrêté.",
    msg_all_failed: "Échec du traitement ({failed} fichier(s) en erreur — voir Journaux).",
    msg_partial_failed: "{succeeded} réussi(s), {failed} en erreur.",
    msg_done_orig_only: "{succeeded} fichier(s) .orig.srt exporté(s)",
    msg_done_orig_and_one: "{succeeded} fichier(s) terminé(s) (.orig.srt + .{code}.srt)",
    msg_done_orig_and_many: "{succeeded} fichier(s) terminé(s) (.orig.srt + {count} traductions)",
    msg_saved_edits: "Modifications enregistrées ({label}).",
    err_save_prefix: "Erreur d'enregistrement :",
    err_delete_prefix: "Erreur de suppression :",
    msg_reset_done: "Paramètres par défaut restaurés.",
    stage_init: "Initialisation...",
    stage_extract: "Extraction audio...",
    stage_transcribe: "Transcription...",
    stage_align: "Synchronisation...",
    stage_translate: "Traduction...",

    settings_title: "Paramètres",
    settings_search_hint: "Rechercher",
    tab_hardware: "Matériel",
    tab_appearance: "Apparence",
    tab_stt: "Speech-to-Text",
    tab_translation: "Traduction",
    settings_tab_subtitles: "Sous-titres & Export",
    tab_about: "À propos",

    sec_detected_hw: "MATÉRIEL DÉTECTÉ",
    threads_unit: "threads",
    backend_applied: "Backend actif",
    sec_compute_mode: "MODE DE CALCUL (CPU / GPU)",
    sec_resources: "RESSOURCES (0 = AUTO)",
    slider_cpu_threads_prefix: "Threads CPU",
    slider_cpu_threads_using: "utilisés",
    slider_gpu_layers_hybrid: "Couches GPU (mode hybride CPU + GPU)",

    sec_theme_mode: "THÈME",
    sec_app_language: "LANGUE DE L'APPLICATION",

    sec_whisper_engine: "MOTEUR & MODÈLES WHISPER",
    btn_download_default: "Pack par défaut",
    desc_whisper_engine: "Requis pour exécuter les modèles Whisper (transcription vocale).",
    desc_silero_vad: "Optionnel (recommandé) — filtre les silences/musiques, évite les répétitions et améliore la synchro.",
    status_installed: "Installé",
    status_downloaded: "Téléchargé",
    btn_download: "Télécharger",
    btn_delete: "Supprimer",
    sec_stt_align: "RECONNAISSANCE & SYNCHRONISATION",

    sec_hymt_engine: "MOTEUR & MODÈLES HY-MT2 LOCAL",
    desc_llama_engine: "Requis pour la traduction locale (Hy-MT2) ; inutile pour l'original seul.",
    sec_translation_cfg: "CONFIGURATION DE TRADUCTION",
    label_default_translator: "Traducteur par défaut :",
    slider_gpu_layers_auto: "Couches GPU (0 = auto selon la VRAM)",

    sec_srt_format: "FORMAT DES SOUS-TITRES SRT",
    chk_bilingual_srt: "Exporter aussi un fichier bilingue (.<lang>-bi.srt)",
    slider_max_chars: "Caractères max / ligne",
    slider_max_secs: "Secondes max / sous-titre",
    sec_output_dir: "DOSSIER DE SORTIE",
    output_same_as_input: "Même dossier que le média source",
    btn_open_assets: "Ouvrir assets",
    btn_default: "Par défaut",
    btn_choose: "Choisir...",

    about_desc: "Application Rust 100 % locale pour convertir vidéo/audio en sous-titres .SRT multilingues (CPU / GPU).",
    not_found: "Introuvable",
    label_app_dir: "Dossier de l'app",
    btn_reset_defaults: "Réinitialiser par défaut",
};

static DE: Strings = Strings {
    nav_settings: "Einstellungen",
    nav_back: "Zurück",
    btn_cancel: "Abbrechen",
    btn_install_ai: "KI installieren",
    status_ready: "Bereit",

    sec_stt: "SPRACHERKENNUNG",
    sec_source_lang: "QUELLSPRACHE",
    sec_translate: "ÜBERSETZUNG",
    sec_target_lang: "ZIELSPRACHEN",
    sec_export: "EXPORT",
    model_ready_suffix: "bereit",
    model_missing_suffix: "nicht geladen",
    export_orig_only: "Nur Original: .orig.srt",
    export_orig_plus: "Speichern: .orig.srt +",

    drop_title: "Video- oder Audiodateien hierher ziehen",
    btn_pick_files: "Dateien wählen",
    btn_add_files: "Hinzufügen",
    btn_clear: "Leeren",
    btn_stop: "Stopp",
    btn_generate_srt: "SRT erstellen",
    btn_open_folder: "Ordner öffnen",
    status_pending: "Wartend",
    tab_subtitles: "Untertitel",
    tab_log: "Protokoll",
    btn_save_srt: "SRT speichern",
    empty_subtitles_hint: "Erstellte Untertitel erscheinen hier.",
    track_orig_label: "Orig",

    err_no_ffmpeg: "FFmpeg wurde nicht gefunden.",
    err_missing_ai: "Erforderliche Engine oder Modell fehlt. Klicke auf „KI installieren“ oder öffne die Einstellungen.",
    msg_download_ok: "Erfolgreich heruntergeladen und installiert.",
    msg_stopped: "Verarbeitung gestoppt.",
    msg_all_failed: "Fehlgeschlagen ({failed} Datei(en) fehlerhaft — siehe Protokoll).",
    msg_partial_failed: "{succeeded} fertig, {failed} fehlgeschlagen.",
    msg_done_orig_only: "{succeeded} .orig.srt-Datei(en) exportiert",
    msg_done_orig_and_one: "{succeeded} Datei(en) fertig (.orig.srt + .{code}.srt)",
    msg_done_orig_and_many: "{succeeded} Datei(en) fertig (.orig.srt + {count} Übersetzungen)",
    msg_saved_edits: "Änderungen gespeichert ({label}).",
    err_save_prefix: "Speicherfehler:",
    err_delete_prefix: "Löschfehler:",
    msg_reset_done: "Standardeinstellungen wiederhergestellt.",
    stage_init: "Initialisiere...",
    stage_extract: "Audio extrahieren...",
    stage_transcribe: "Transkribiere...",
    stage_align: "Timing anpassen...",
    stage_translate: "Übersetze...",

    settings_title: "Einstellungen",
    settings_search_hint: "Einstellungen suchen",
    tab_hardware: "Hardware",
    tab_appearance: "Darstellung",
    tab_stt: "Spracherkennung",
    tab_translation: "Übersetzung",
    settings_tab_subtitles: "Untertitel & Export",
    tab_about: "Über",

    sec_detected_hw: "ERKANNTE HARDWARE",
    threads_unit: "Threads",
    backend_applied: "Aktives Backend",
    sec_compute_mode: "RECHENMODUS (CPU / GPU)",
    sec_resources: "RESSOURCEN (0 = AUTO)",
    slider_cpu_threads_prefix: "CPU-Threads",
    slider_cpu_threads_using: "aktiv",
    slider_gpu_layers_hybrid: "GPU-Layer (CPU + GPU Hybrid)",

    sec_theme_mode: "DESIGN",
    sec_app_language: "APP-SPRACHE",

    sec_whisper_engine: "WHISPER-ENGINE & MODELLE",
    btn_download_default: "Standardpaket laden",
    desc_whisper_engine: "Erforderlich für Whisper-Modelle (Sprache-zu-Text).",
    desc_silero_vad: "Optional (empfohlen) — filtert Stille/Musik, vermeidet Wiederholungen und verbessert das Timing.",
    status_installed: "Installiert",
    status_downloaded: "Geladen",
    btn_download: "Laden",
    btn_delete: "Löschen",
    sec_stt_align: "ERKENNUNG & TIMING",

    sec_hymt_engine: "LOKALE HY-MT2 ENGINE & MODELLE",
    desc_llama_engine: "Erforderlich für lokale Hy-MT2-Übersetzung; nicht nötig für reinen Original-Export.",
    sec_translation_cfg: "ÜBERSETZUNGSOPTIONEN",
    label_default_translator: "Standard-Übersetzer:",
    slider_gpu_layers_auto: "GPU-Layer (0 = auto nach VRAM)",

    sec_srt_format: "SRT-UNTERTITELFORMAT",
    chk_bilingual_srt: "Zusätzlich zweisprachige Datei exportieren (.<lang>-bi.srt)",
    slider_max_chars: "Max. Zeichen / Zeile",
    slider_max_secs: "Max. Sekunden / Eintrag",
    sec_output_dir: "AUSGABEORDNER",
    output_same_as_input: "Gleicher Ordner wie Mediendatei",
    btn_open_assets: "assets öffnen",
    btn_default: "Standard",
    btn_choose: "Wählen...",

    about_desc: "100 % lokale Rust-App zur Umwandlung von Video/Audio in mehrsprachige .SRT-Untertitel (CPU / GPU).",
    not_found: "Nicht gefunden",
    label_app_dir: "App-Ordner",
    btn_reset_defaults: "Auf Standard zurücksetzen",
};

static ES: Strings = Strings {
    nav_settings: "Ajustes",
    nav_back: "Volver",
    btn_cancel: "Cancelar",
    btn_install_ai: "Instalar IA",
    status_ready: "Listo",

    sec_stt: "VOZ A TEXTO",
    sec_source_lang: "IDIOMA ORIGINAL",
    sec_translate: "TRADUCCIÓN",
    sec_target_lang: "IDIOMAS DE DESTINO",
    sec_export: "EXPORTAR",
    model_ready_suffix: "listo",
    model_missing_suffix: "no descargado",
    export_orig_only: "Solo original: .orig.srt",
    export_orig_plus: "Guardar: .orig.srt +",

    drop_title: "Suelta archivos de video o audio aquí",
    btn_pick_files: "Elegir archivos",
    btn_add_files: "Añadir",
    btn_clear: "Limpiar",
    btn_stop: "Detener",
    btn_generate_srt: "Crear SRT",
    btn_open_folder: "Abrir carpeta",
    status_pending: "En cola",
    tab_subtitles: "Subtítulos",
    tab_log: "Registro",
    btn_save_srt: "Guardar SRT",
    empty_subtitles_hint: "Los subtítulos generados aparecerán aquí.",
    track_orig_label: "Orig",

    err_no_ffmpeg: "No se encontró FFmpeg.",
    err_missing_ai: "Falta un motor o modelo necesario. Pulsa «Instalar IA» o abre Ajustes.",
    msg_download_ok: "Descargado e instalado correctamente.",
    msg_stopped: "Procesamiento detenido.",
    msg_all_failed: "Error al procesar ({failed} archivo(s) con error — revisa el Registro).",
    msg_partial_failed: "{succeeded} completado(s), {failed} con error.",
    msg_done_orig_only: "Exportado(s) {succeeded} archivo(s) .orig.srt",
    msg_done_orig_and_one: "Completado(s) {succeeded} archivo(s) (.orig.srt + .{code}.srt)",
    msg_done_orig_and_many: "Completado(s) {succeeded} archivo(s) (.orig.srt + {count} traducciones)",
    msg_saved_edits: "Cambios guardados ({label}).",
    err_save_prefix: "Error al guardar:",
    err_delete_prefix: "Error al eliminar:",
    msg_reset_done: "Ajustes predeterminados restaurados.",
    stage_init: "Iniciando...",
    stage_extract: "Extrayendo audio...",
    stage_transcribe: "Transcribiendo...",
    stage_align: "Sincronizando...",
    stage_translate: "Traduciendo...",

    settings_title: "Ajustes",
    settings_search_hint: "Buscar ajustes",
    tab_hardware: "Hardware",
    tab_appearance: "Apariencia",
    tab_stt: "Voz a texto",
    tab_translation: "Traducción",
    settings_tab_subtitles: "Subtítulos y salida",
    tab_about: "Acerca de",

    sec_detected_hw: "HARDWARE DETECTADO",
    threads_unit: "hilos",
    backend_applied: "Backend activo",
    sec_compute_mode: "MODO DE CÁLCULO (CPU / GPU)",
    sec_resources: "RECURSOS (0 = AUTO)",
    slider_cpu_threads_prefix: "Hilos de CPU",
    slider_cpu_threads_using: "en uso",
    slider_gpu_layers_hybrid: "Capas GPU (modo híbrido CPU + GPU)",

    sec_theme_mode: "TEMA",
    sec_app_language: "IDIOMA DE LA APLICACIÓN",

    sec_whisper_engine: "MOTOR Y MODELOS WHISPER",
    btn_download_default: "Descargar pack base",
    desc_whisper_engine: "Obligatorio para ejecutar modelos Whisper (voz a texto).",
    desc_silero_vad: "Opcional (recomendado) — filtra silencios/música, evita repeticiones y mejora el tiempo.",
    status_installed: "Instalado",
    status_downloaded: "Descargado",
    btn_download: "Descargar",
    btn_delete: "Eliminar",
    sec_stt_align: "RECONOCIMIENTO Y SINCRONIZACIÓN",

    sec_hymt_engine: "MOTOR Y MODELOS HY-MT2 LOCAL",
    desc_llama_engine: "Obligatorio para traducción local (Hy-MT2); innecesario si solo exportas el original.",
    sec_translation_cfg: "CONFIGURACIÓN DE TRADUCCIÓN",
    label_default_translator: "Traductor predeterminado:",
    slider_gpu_layers_auto: "Capas GPU (0 = auto según VRAM)",

    sec_srt_format: "FORMATO DE SUBTÍTULOS SRT",
    chk_bilingual_srt: "Exportar también archivo bilingüe (.<lang>-bi.srt)",
    slider_max_chars: "Caracteres máx. / línea",
    slider_max_secs: "Segundos máx. / subtítulo",
    sec_output_dir: "CARPETA DE SALIDA",
    output_same_as_input: "Misma carpeta que el archivo original",
    btn_open_assets: "Abrir assets",
    btn_default: "Por defecto",
    btn_choose: "Elegir...",

    about_desc: "Aplicación Rust 100 % local para convertir video/audio a subtítulos .SRT multilingües (CPU / GPU).",
    not_found: "No encontrado",
    label_app_dir: "Carpeta de la app",
    btn_reset_defaults: "Restablecer valores predeterminados",
};

static RU: Strings = Strings {
    nav_settings: "Настройки",
    nav_back: "Назад",
    btn_cancel: "Отмена",
    btn_install_ai: "Установить ИИ",
    status_ready: "Готово",

    sec_stt: "РАСПОЗНАВАНИЕ РЕЧИ",
    sec_source_lang: "ИСХОДНЫЙ ЯЗЫК",
    sec_translate: "ПЕРЕВОД",
    sec_target_lang: "ЯЗЫКИ ПЕРЕВОДА",
    sec_export: "ЭКСПОРТ",
    model_ready_suffix: "готов",
    model_missing_suffix: "не скачан",
    export_orig_only: "Только оригинал: .orig.srt",
    export_orig_plus: "Сохранить: .orig.srt +",

    drop_title: "Перетащите видео или аудио сюда",
    btn_pick_files: "Выбрать файлы",
    btn_add_files: "Добавить",
    btn_clear: "Очистить",
    btn_stop: "Стоп",
    btn_generate_srt: "Создать SRT",
    btn_open_folder: "Открыть папку",
    status_pending: "Ожидание",
    tab_subtitles: "Субтитры",
    tab_log: "Журнал",
    btn_save_srt: "Сохранить SRT",
    empty_subtitles_hint: "Готовые субтитры появятся здесь.",
    track_orig_label: "Ориг",

    err_no_ffmpeg: "FFmpeg не найден.",
    err_missing_ai: "Отсутствует нужный движок или модель. Нажмите «Установить ИИ» или откройте Настройки.",
    msg_download_ok: "Успешно скачано и установлено.",
    msg_stopped: "Обработка остановлена.",
    msg_all_failed: "Ошибка обработки ({failed} файл(ов) с ошибкой — см. Журнал).",
    msg_partial_failed: "Готово: {succeeded}, ошибок: {failed}.",
    msg_done_orig_only: "Экспортировано {succeeded} файл(ов) .orig.srt",
    msg_done_orig_and_one: "Готово {succeeded} файл(ов) (.orig.srt + .{code}.srt)",
    msg_done_orig_and_many: "Готово {succeeded} файл(ов) (.orig.srt + {count} переводов)",
    msg_saved_edits: "Изменения сохранены ({label}).",
    err_save_prefix: "Ошибка сохранения:",
    err_delete_prefix: "Ошибка удаления:",
    msg_reset_done: "Настройки по умолчанию восстановлены.",
    stage_init: "Инициализация...",
    stage_extract: "Извлечение аудио...",
    stage_transcribe: "Распознавание...",
    stage_align: "Синхронизация...",
    stage_translate: "Перевод...",

    settings_title: "Настройки",
    settings_search_hint: "Поиск в настройках",
    tab_hardware: "Оборудование",
    tab_appearance: "Интерфейс",
    tab_stt: "Распознавание",
    tab_translation: "Перевод",
    settings_tab_subtitles: "Субтитры и вывод",
    tab_about: "О программе",

    sec_detected_hw: "ОБНАРУЖЕННОЕ ОБОРУДОВАНИЕ",
    threads_unit: "потоков",
    backend_applied: "Активный бэкенд",
    sec_compute_mode: "РЕЖИМ ВЫЧИСЛЕНИЙ (CPU / GPU)",
    sec_resources: "РЕСУРСЫ (0 = АВТО)",
    slider_cpu_threads_prefix: "Потоки CPU",
    slider_cpu_threads_using: "используется",
    slider_gpu_layers_hybrid: "Слои GPU (гибрид CPU + GPU)",

    sec_theme_mode: "ТЕМА ОФОРМЛЕНИЯ",
    sec_app_language: "ЯЗЫК ПРИЛОЖЕНИЯ",

    sec_whisper_engine: "ДВИЖОК И МОДЕЛИ WHISPER",
    btn_download_default: "Скачать набор",
    desc_whisper_engine: "Обязателен для запуска моделей Whisper (речь в текст).",
    desc_silero_vad: "Опционально (рекомендуется) — убирает тишину/музыку, снижает повторы и улучшает тайминг.",
    status_installed: "Установлен",
    status_downloaded: "Скачан",
    btn_download: "Скачать",
    btn_delete: "Удалить",
    sec_stt_align: "РАСПОЗНАВАНИЕ И ТАЙМИНГ",

    sec_hymt_engine: "ЛОКАЛЬНЫЙ ДВИЖОК И МОДЕЛИ HY-MT2",
    desc_llama_engine: "Нужен для локального перевода Hy-MT2; не требуется при экспорте только оригинала.",
    sec_translation_cfg: "ПАРАМЕТРЫ ПЕРЕВОДА",
    label_default_translator: "Переводчик по умолчанию:",
    slider_gpu_layers_auto: "Слои GPU (0 = авто по VRAM)",

    sec_srt_format: "ФОРМАТ СУБТИТРОВ SRT",
    chk_bilingual_srt: "Также сохранять двуязычный файл (.<lang>-bi.srt)",
    slider_max_chars: "Макс. символов в строке",
    slider_max_secs: "Макс. секунд на фразу",
    sec_output_dir: "ПАПКА СОХРАНЕНИЯ",
    output_same_as_input: "Рядом с исходным медиафайлом",
    btn_open_assets: "Открыть assets",
    btn_default: "По умолчанию",
    btn_choose: "Выбрать...",

    about_desc: "100% локальное Rust-приложение для создания многоязычных .SRT субтитров (CPU / GPU).",
    not_found: "Не найден",
    label_app_dir: "Папка приложения",
    btn_reset_defaults: "Сбросить настройки",
};

pub fn tr(lang: UiLang) -> &'static Strings {
    match lang {
        UiLang::Vi => &VI,
        UiLang::En => &EN,
        UiLang::Zh => &ZH,
        UiLang::Ja => &JA,
        UiLang::Ko => &KO,
        UiLang::Fr => &FR,
        UiLang::De => &DE,
        UiLang::Es => &ES,
        UiLang::Ru => &RU,
    }
}

pub fn source_lang_label(ui: UiLang, lang: SourceLanguage) -> &'static str {
    match (ui, lang) {
        (UiLang::Vi, SourceLanguage::Auto) => "Tự động",
        (UiLang::Vi, SourceLanguage::En) => "Tiếng Anh",
        (UiLang::Vi, SourceLanguage::Ja) => "Tiếng Nhật",
        (UiLang::Vi, SourceLanguage::Zh) => "Tiếng Trung",
        (UiLang::Vi, SourceLanguage::Ko) => "Tiếng Hàn",
        (UiLang::Vi, SourceLanguage::Vi) => "Tiếng Việt",
        (UiLang::Vi, SourceLanguage::Fr) => "Tiếng Pháp",
        (UiLang::Vi, SourceLanguage::De) => "Tiếng Đức",
        (UiLang::Vi, SourceLanguage::Es) => "Tiếng Tây Ban Nha",
        (UiLang::Vi, SourceLanguage::Ru) => "Tiếng Nga",

        (UiLang::En, SourceLanguage::Auto) => "Auto-detect",
        (UiLang::En, SourceLanguage::En) => "English",
        (UiLang::En, SourceLanguage::Ja) => "Japanese",
        (UiLang::En, SourceLanguage::Zh) => "Chinese",
        (UiLang::En, SourceLanguage::Ko) => "Korean",
        (UiLang::En, SourceLanguage::Vi) => "Vietnamese",
        (UiLang::En, SourceLanguage::Fr) => "French",
        (UiLang::En, SourceLanguage::De) => "German",
        (UiLang::En, SourceLanguage::Es) => "Spanish",
        (UiLang::En, SourceLanguage::Ru) => "Russian",

        (UiLang::Zh, SourceLanguage::Auto) => "自动检测",
        (UiLang::Zh, SourceLanguage::En) => "英语",
        (UiLang::Zh, SourceLanguage::Ja) => "日语",
        (UiLang::Zh, SourceLanguage::Zh) => "中文",
        (UiLang::Zh, SourceLanguage::Ko) => "韩语",
        (UiLang::Zh, SourceLanguage::Vi) => "越南语",
        (UiLang::Zh, SourceLanguage::Fr) => "法语",
        (UiLang::Zh, SourceLanguage::De) => "德语",
        (UiLang::Zh, SourceLanguage::Es) => "西班牙语",
        (UiLang::Zh, SourceLanguage::Ru) => "俄语",

        (UiLang::Ja, SourceLanguage::Auto) => "自動検出",
        (UiLang::Ja, SourceLanguage::En) => "英語",
        (UiLang::Ja, SourceLanguage::Ja) => "日本語",
        (UiLang::Ja, SourceLanguage::Zh) => "中国語",
        (UiLang::Ja, SourceLanguage::Ko) => "韓国語",
        (UiLang::Ja, SourceLanguage::Vi) => "ベトナム語",
        (UiLang::Ja, SourceLanguage::Fr) => "フランス語",
        (UiLang::Ja, SourceLanguage::De) => "ドイツ語",
        (UiLang::Ja, SourceLanguage::Es) => "スペイン語",
        (UiLang::Ja, SourceLanguage::Ru) => "ロシア語",

        (UiLang::Ko, SourceLanguage::Auto) => "자동 감지",
        (UiLang::Ko, SourceLanguage::En) => "영어",
        (UiLang::Ko, SourceLanguage::Ja) => "일본어",
        (UiLang::Ko, SourceLanguage::Zh) => "중국어",
        (UiLang::Ko, SourceLanguage::Ko) => "한국어",
        (UiLang::Ko, SourceLanguage::Vi) => "베트남어",
        (UiLang::Ko, SourceLanguage::Fr) => "프랑스어",
        (UiLang::Ko, SourceLanguage::De) => "독일어",
        (UiLang::Ko, SourceLanguage::Es) => "스페인어",
        (UiLang::Ko, SourceLanguage::Ru) => "러시아어",

        (UiLang::Fr, SourceLanguage::Auto) => "Auto-détection",
        (UiLang::Fr, SourceLanguage::En) => "Anglais",
        (UiLang::Fr, SourceLanguage::Ja) => "Japonais",
        (UiLang::Fr, SourceLanguage::Zh) => "Chinois",
        (UiLang::Fr, SourceLanguage::Ko) => "Coréen",
        (UiLang::Fr, SourceLanguage::Vi) => "Vietnamien",
        (UiLang::Fr, SourceLanguage::Fr) => "Français",
        (UiLang::Fr, SourceLanguage::De) => "Allemand",
        (UiLang::Fr, SourceLanguage::Es) => "Espagnol",
        (UiLang::Fr, SourceLanguage::Ru) => "Russe",

        (UiLang::De, SourceLanguage::Auto) => "Automatisch",
        (UiLang::De, SourceLanguage::En) => "Englisch",
        (UiLang::De, SourceLanguage::Ja) => "Japanisch",
        (UiLang::De, SourceLanguage::Zh) => "Chinesisch",
        (UiLang::De, SourceLanguage::Ko) => "Koreanisch",
        (UiLang::De, SourceLanguage::Vi) => "Vietnamesisch",
        (UiLang::De, SourceLanguage::Fr) => "Französisch",
        (UiLang::De, SourceLanguage::De) => "Deutsch",
        (UiLang::De, SourceLanguage::Es) => "Spanisch",
        (UiLang::De, SourceLanguage::Ru) => "Russisch",

        (UiLang::Es, SourceLanguage::Auto) => "Detección automática",
        (UiLang::Es, SourceLanguage::En) => "Inglés",
        (UiLang::Es, SourceLanguage::Ja) => "Japonés",
        (UiLang::Es, SourceLanguage::Zh) => "Chino",
        (UiLang::Es, SourceLanguage::Ko) => "Coreano",
        (UiLang::Es, SourceLanguage::Vi) => "Vietnamita",
        (UiLang::Es, SourceLanguage::Fr) => "Francés",
        (UiLang::Es, SourceLanguage::De) => "Alemán",
        (UiLang::Es, SourceLanguage::Es) => "Español",
        (UiLang::Es, SourceLanguage::Ru) => "Ruso",

        (UiLang::Ru, SourceLanguage::Auto) => "Автоопределение",
        (UiLang::Ru, SourceLanguage::En) => "Английский",
        (UiLang::Ru, SourceLanguage::Ja) => "Японский",
        (UiLang::Ru, SourceLanguage::Zh) => "Китайский",
        (UiLang::Ru, SourceLanguage::Ko) => "Корейский",
        (UiLang::Ru, SourceLanguage::Vi) => "Вьетнамский",
        (UiLang::Ru, SourceLanguage::Fr) => "Французский",
        (UiLang::Ru, SourceLanguage::De) => "Немецкий",
        (UiLang::Ru, SourceLanguage::Es) => "Испанский",
        (UiLang::Ru, SourceLanguage::Ru) => "Русский",
    }
}

pub fn target_lang_label(ui: UiLang, lang: TargetLanguage) -> &'static str {
    match (ui, lang) {
        (UiLang::Vi, TargetLanguage::Vi) => "Tiếng Việt",
        (UiLang::Vi, TargetLanguage::En) => "Tiếng Anh",
        (UiLang::Vi, TargetLanguage::Zh) => "Tiếng Trung",
        (UiLang::Vi, TargetLanguage::Ja) => "Tiếng Nhật",
        (UiLang::Vi, TargetLanguage::Ko) => "Tiếng Hàn",
        (UiLang::Vi, TargetLanguage::Fr) => "Tiếng Pháp",
        (UiLang::Vi, TargetLanguage::De) => "Tiếng Đức",
        (UiLang::Vi, TargetLanguage::Es) => "Tiếng Tây Ban Nha",
        (UiLang::Vi, TargetLanguage::Ru) => "Tiếng Nga",
        (UiLang::Vi, TargetLanguage::Th) => "Tiếng Thái",
        (UiLang::Vi, TargetLanguage::Id) => "Tiếng Indonesia",
        (UiLang::Vi, TargetLanguage::Pt) => "Tiếng Bồ Đào Nha",

        (UiLang::En, TargetLanguage::Vi) => "Vietnamese",
        (UiLang::En, TargetLanguage::En) => "English",
        (UiLang::En, TargetLanguage::Zh) => "Chinese",
        (UiLang::En, TargetLanguage::Ja) => "Japanese",
        (UiLang::En, TargetLanguage::Ko) => "Korean",
        (UiLang::En, TargetLanguage::Fr) => "French",
        (UiLang::En, TargetLanguage::De) => "German",
        (UiLang::En, TargetLanguage::Es) => "Spanish",
        (UiLang::En, TargetLanguage::Ru) => "Russian",
        (UiLang::En, TargetLanguage::Th) => "Thai",
        (UiLang::En, TargetLanguage::Id) => "Indonesian",
        (UiLang::En, TargetLanguage::Pt) => "Portuguese",

        (UiLang::Zh, TargetLanguage::Vi) => "越南语",
        (UiLang::Zh, TargetLanguage::En) => "英语",
        (UiLang::Zh, TargetLanguage::Zh) => "简体中文",
        (UiLang::Zh, TargetLanguage::Ja) => "日语",
        (UiLang::Zh, TargetLanguage::Ko) => "韩语",
        (UiLang::Zh, TargetLanguage::Fr) => "法语",
        (UiLang::Zh, TargetLanguage::De) => "德语",
        (UiLang::Zh, TargetLanguage::Es) => "西班牙语",
        (UiLang::Zh, TargetLanguage::Ru) => "俄语",
        (UiLang::Zh, TargetLanguage::Th) => "泰语",
        (UiLang::Zh, TargetLanguage::Id) => "印度尼西亚语",
        (UiLang::Zh, TargetLanguage::Pt) => "葡萄牙语",

        (UiLang::Ja, TargetLanguage::Vi) => "ベトナム語",
        (UiLang::Ja, TargetLanguage::En) => "英語",
        (UiLang::Ja, TargetLanguage::Zh) => "中国語",
        (UiLang::Ja, TargetLanguage::Ja) => "日本語",
        (UiLang::Ja, TargetLanguage::Ko) => "韓国語",
        (UiLang::Ja, TargetLanguage::Fr) => "フランス語",
        (UiLang::Ja, TargetLanguage::De) => "ドイツ語",
        (UiLang::Ja, TargetLanguage::Es) => "スペイン語",
        (UiLang::Ja, TargetLanguage::Ru) => "ロシア語",
        (UiLang::Ja, TargetLanguage::Th) => "タイ語",
        (UiLang::Ja, TargetLanguage::Id) => "インドネシア語",
        (UiLang::Ja, TargetLanguage::Pt) => "ポルトガル語",

        (UiLang::Ko, TargetLanguage::Vi) => "베트남어",
        (UiLang::Ko, TargetLanguage::En) => "영어",
        (UiLang::Ko, TargetLanguage::Zh) => "중국어",
        (UiLang::Ko, TargetLanguage::Ja) => "일본어",
        (UiLang::Ko, TargetLanguage::Ko) => "한국어",
        (UiLang::Ko, TargetLanguage::Fr) => "프랑스어",
        (UiLang::Ko, TargetLanguage::De) => "독일어",
        (UiLang::Ko, TargetLanguage::Es) => "스페인어",
        (UiLang::Ko, TargetLanguage::Ru) => "러시아어",
        (UiLang::Ko, TargetLanguage::Th) => "태국어",
        (UiLang::Ko, TargetLanguage::Id) => "인도네시아어",
        (UiLang::Ko, TargetLanguage::Pt) => "포르투갈어",

        (UiLang::Fr, TargetLanguage::Vi) => "Vietnamien",
        (UiLang::Fr, TargetLanguage::En) => "Anglais",
        (UiLang::Fr, TargetLanguage::Zh) => "Chinois",
        (UiLang::Fr, TargetLanguage::Ja) => "Japonais",
        (UiLang::Fr, TargetLanguage::Ko) => "Coréen",
        (UiLang::Fr, TargetLanguage::Fr) => "Français",
        (UiLang::Fr, TargetLanguage::De) => "Allemand",
        (UiLang::Fr, TargetLanguage::Es) => "Espagnol",
        (UiLang::Fr, TargetLanguage::Ru) => "Russe",
        (UiLang::Fr, TargetLanguage::Th) => "Thaï",
        (UiLang::Fr, TargetLanguage::Id) => "Indonésien",
        (UiLang::Fr, TargetLanguage::Pt) => "Portugais",

        (UiLang::De, TargetLanguage::Vi) => "Vietnamesisch",
        (UiLang::De, TargetLanguage::En) => "Englisch",
        (UiLang::De, TargetLanguage::Zh) => "Chinesisch",
        (UiLang::De, TargetLanguage::Ja) => "Japanisch",
        (UiLang::De, TargetLanguage::Ko) => "Koreanisch",
        (UiLang::De, TargetLanguage::Fr) => "Französisch",
        (UiLang::De, TargetLanguage::De) => "Deutsch",
        (UiLang::De, TargetLanguage::Es) => "Spanisch",
        (UiLang::De, TargetLanguage::Ru) => "Russisch",
        (UiLang::De, TargetLanguage::Th) => "Thailändisch",
        (UiLang::De, TargetLanguage::Id) => "Indonesisch",
        (UiLang::De, TargetLanguage::Pt) => "Portugiesisch",

        (UiLang::Es, TargetLanguage::Vi) => "Vietnamita",
        (UiLang::Es, TargetLanguage::En) => "Inglés",
        (UiLang::Es, TargetLanguage::Zh) => "Chino",
        (UiLang::Es, TargetLanguage::Ja) => "Japonés",
        (UiLang::Es, TargetLanguage::Ko) => "Coreano",
        (UiLang::Es, TargetLanguage::Fr) => "Francés",
        (UiLang::Es, TargetLanguage::De) => "Alemán",
        (UiLang::Es, TargetLanguage::Es) => "Español",
        (UiLang::Es, TargetLanguage::Ru) => "Ruso",
        (UiLang::Es, TargetLanguage::Th) => "Tailandés",
        (UiLang::Es, TargetLanguage::Id) => "Indonesio",
        (UiLang::Es, TargetLanguage::Pt) => "Portugués",

        (UiLang::Ru, TargetLanguage::Vi) => "Вьетнамский",
        (UiLang::Ru, TargetLanguage::En) => "Английский",
        (UiLang::Ru, TargetLanguage::Zh) => "Китайский",
        (UiLang::Ru, TargetLanguage::Ja) => "Японский",
        (UiLang::Ru, TargetLanguage::Ko) => "Корейский",
        (UiLang::Ru, TargetLanguage::Fr) => "Французский",
        (UiLang::Ru, TargetLanguage::De) => "Немецкий",
        (UiLang::Ru, TargetLanguage::Es) => "Испанский",
        (UiLang::Ru, TargetLanguage::Ru) => "Русский",
        (UiLang::Ru, TargetLanguage::Th) => "Тайский",
        (UiLang::Ru, TargetLanguage::Id) => "Индонезийский",
        (UiLang::Ru, TargetLanguage::Pt) => "Португальский",
    }
}

pub fn whisper_model_subtitle(ui: UiLang, m: WhisperModel) -> &'static str {
    match (ui, m) {
        (UiLang::Vi, WhisperModel::LargeV3Turbo) => "Nhanh · 874 MB",
        (UiLang::Vi, WhisperModel::LargeV2Sync) => "Khớp giờ · 1.08 GB",
        (UiLang::En, WhisperModel::LargeV3Turbo) => "Fast · 874 MB",
        (UiLang::En, WhisperModel::LargeV2Sync) => "Tight sync · 1.08 GB",
        (UiLang::Zh, WhisperModel::LargeV3Turbo) => "快速 · 874 MB",
        (UiLang::Zh, WhisperModel::LargeV2Sync) => "精准时间轴 · 1.08 GB",
        (UiLang::Ja, WhisperModel::LargeV3Turbo) => "高速 · 874 MB",
        (UiLang::Ja, WhisperModel::LargeV2Sync) => "高精度同期 · 1.08 GB",
        (UiLang::Ko, WhisperModel::LargeV3Turbo) => "빠름 · 874 MB",
        (UiLang::Ko, WhisperModel::LargeV2Sync) => "정밀 싱크 · 1.08 GB",
        (UiLang::Fr, WhisperModel::LargeV3Turbo) => "Rapide · 874 Mo",
        (UiLang::Fr, WhisperModel::LargeV2Sync) => "Synchro précise · 1.08 Go",
        (UiLang::De, WhisperModel::LargeV3Turbo) => "Schnell · 874 MB",
        (UiLang::De, WhisperModel::LargeV2Sync) => "Präzises Timing · 1.08 GB",
        (UiLang::Es, WhisperModel::LargeV3Turbo) => "Rápido · 874 MB",
        (UiLang::Es, WhisperModel::LargeV2Sync) => "Sincronización · 1.08 GB",
        (UiLang::Ru, WhisperModel::LargeV3Turbo) => "Быстрая · 874 МБ",
        (UiLang::Ru, WhisperModel::LargeV2Sync) => "Точный тайминг · 1.08 ГБ",
    }
}

pub fn whisper_model_desc(ui: UiLang, m: WhisperModel) -> &'static str {
    match (ui, m) {
        (UiLang::Vi, WhisperModel::LargeV3Turbo) => {
            "Nhận diện nhanh gấp 6–8 lần, chuẩn đa ngôn ngữ (~1.5 GB VRAM)."
        }
        (UiLang::Vi, WhisperModel::LargeV2Sync) => {
            "Bám mốc thời gian ổn định nhất, ít lặp chữ khi có nhạc nền (~1.8 GB VRAM)."
        }
        (UiLang::En, WhisperModel::LargeV3Turbo) => {
            "6–8x faster transcription with strong multilingual accuracy (~1.5 GB VRAM)."
        }
        (UiLang::En, WhisperModel::LargeV2Sync) => {
            "Most stable timestamps and fewer repetitions with background music (~1.8 GB VRAM)."
        }
        (UiLang::Zh, WhisperModel::LargeV3Turbo) => {
            "识别速度提升 6–8 倍，多语言准确率高（约 1.5 GB 显存）。"
        }
        (UiLang::Zh, WhisperModel::LargeV2Sync) => {
            "时间轴最稳定，有背景音乐时极少重复（约 1.8 GB 显存）。"
        }
        (UiLang::Ja, WhisperModel::LargeV3Turbo) => {
            "6〜8倍高速な文字起こし、多言語対応（VRAM 約 1.5 GB）。"
        }
        (UiLang::Ja, WhisperModel::LargeV2Sync) => {
            "最も安定したタイムスタンプで、BGMがあっても反復を抑制（VRAM 約 1.8 GB）。"
        }
        (UiLang::Ko, WhisperModel::LargeV3Turbo) => {
            "6–8배 빠른 인식 속도와 뛰어난 다국어 정확도 (VRAM 약 1.5 GB)."
        }
        (UiLang::Ko, WhisperModel::LargeV2Sync) => {
            "가장 안정적인 타임스탬프, 배경 음악이 있어도 반복 최소화 (VRAM 약 1.8 GB)."
        }
        (UiLang::Fr, WhisperModel::LargeV3Turbo) => {
            "Transcription 6 à 8 fois plus rapide, multilingue fiable (~1,5 Go VRAM)."
        }
        (UiLang::Fr, WhisperModel::LargeV2Sync) => {
            "Horodatage très stable, limite les répétitions avec musique de fond (~1,8 Go VRAM)."
        }
        (UiLang::De, WhisperModel::LargeV3Turbo) => {
            "6–8x schnellere Erkennung mit hoher Mehrsprach-Genauigkeit (~1,5 GB VRAM)."
        }
        (UiLang::De, WhisperModel::LargeV2Sync) => {
            "Stabilste Zeitstempel, kaum Wiederholungen bei Hintergrundmusik (~1,8 GB VRAM)."
        }
        (UiLang::Es, WhisperModel::LargeV3Turbo) => {
            "Transcripción 6–8 veces más rápida y precisa en varios idiomas (~1.5 GB VRAM)."
        }
        (UiLang::Es, WhisperModel::LargeV2Sync) => {
            "Marcas de tiempo más estables y menos repeticiones con música de fondo (~1.8 GB VRAM)."
        }
        (UiLang::Ru, WhisperModel::LargeV3Turbo) => {
            "В 6–8 раз быстрее, высокая точность на разных языках (~1.5 ГБ VRAM)."
        }
        (UiLang::Ru, WhisperModel::LargeV2Sync) => {
            "Самые стабильные таймкоды, минимум повторов при фоновой музыке (~1.8 ГБ VRAM)."
        }
    }
}

pub fn hymt_model_subtitle(ui: UiLang, m: HyMtModel) -> &'static str {
    match (ui, m) {
        (UiLang::Vi, HyMtModel::HyMt2_1_8B) => "Mặc định · ~1.1 GB",
        (UiLang::Vi, HyMtModel::HyMt2_7B) => "Chất lượng cao · ~4.5 GB",
        (UiLang::En, HyMtModel::HyMt2_1_8B) => "Default · ~1.1 GB",
        (UiLang::En, HyMtModel::HyMt2_7B) => "High quality · ~4.5 GB",
        (UiLang::Zh, HyMtModel::HyMt2_1_8B) => "默认 · ~1.1 GB",
        (UiLang::Zh, HyMtModel::HyMt2_7B) => "高质量 · ~4.5 GB",
        (UiLang::Ja, HyMtModel::HyMt2_1_8B) => "標準 · ~1.1 GB",
        (UiLang::Ja, HyMtModel::HyMt2_7B) => "高品質 · ~4.5 GB",
        (UiLang::Ko, HyMtModel::HyMt2_1_8B) => "기본 · ~1.1 GB",
        (UiLang::Ko, HyMtModel::HyMt2_7B) => "고품질 · ~4.5 GB",
        (UiLang::Fr, HyMtModel::HyMt2_1_8B) => "Par défaut · ~1.1 Go",
        (UiLang::Fr, HyMtModel::HyMt2_7B) => "Haute qualité · ~4.5 Go",
        (UiLang::De, HyMtModel::HyMt2_1_8B) => "Standard · ~1.1 GB",
        (UiLang::De, HyMtModel::HyMt2_7B) => "Hohe Qualität · ~4.5 GB",
        (UiLang::Es, HyMtModel::HyMt2_1_8B) => "Predeterminado · ~1.1 GB",
        (UiLang::Es, HyMtModel::HyMt2_7B) => "Alta calidad · ~4.5 GB",
        (UiLang::Ru, HyMtModel::HyMt2_1_8B) => "По умолчанию · ~1.1 ГБ",
        (UiLang::Ru, HyMtModel::HyMt2_7B) => "Высокое качество · ~4.5 ГБ",
    }
}

pub fn hymt_model_desc(ui: UiLang, m: HyMtModel) -> &'static str {
    match (ui, m) {
        (UiLang::Vi, HyMtModel::HyMt2_1_8B) => {
            "Nhẹ và nhanh, chạy tốt trên GPU 4 GB VRAM hoặc CPU, dịch mượt 12 ngôn ngữ."
        }
        (UiLang::Vi, HyMtModel::HyMt2_7B) => {
            "Dịch câu phức tạp chính xác hơn; máy 4–6 GB VRAM tự chia tải CPU + GPU."
        }
        (UiLang::En, HyMtModel::HyMt2_1_8B) => {
            "Fast and lightweight; runs smoothly on 4 GB VRAM GPUs or CPU across 12 languages."
        }
        (UiLang::En, HyMtModel::HyMt2_7B) => {
            "More accurate on complex sentences; auto-splits CPU + GPU load on 4–6 GB VRAM."
        }
        (UiLang::Zh, HyMtModel::HyMt2_1_8B) => {
            "轻量快速，4 GB 显存 GPU 或纯 CPU 均可流畅运行，支持 12 种语言。"
        }
        (UiLang::Zh, HyMtModel::HyMt2_7B) => {
            "复杂句式翻译更精准；4–6 GB 显存设备将自动分配 CPU + GPU 负载。"
        }
        (UiLang::Ja, HyMtModel::HyMt2_1_8B) => {
            "軽量で高速。4 GB VRAM の GPU や CPU でも快適に動作し、12言語を翻訳。"
        }
        (UiLang::Ja, HyMtModel::HyMt2_7B) => {
            "複雑な文も高精度に翻訳。4〜6 GB VRAM では CPU + GPU に自動分散。"
        }
        (UiLang::Ko, HyMtModel::HyMt2_1_8B) => {
            "가볍고 빠르며 4 GB VRAM GPU 또는 CPU에서도 12개 언어를 원활하게 번역합니다."
        }
        (UiLang::Ko, HyMtModel::HyMt2_7B) => {
            "복잡한 문장 번역이 더 정확하며 4–6 GB VRAM에서는 CPU + GPU 부하를 자동 분산합니다."
        }
        (UiLang::Fr, HyMtModel::HyMt2_1_8B) => {
            "Léger et rapide, fonctionne sur GPU 4 Go VRAM ou CPU pour 12 langues."
        }
        (UiLang::Fr, HyMtModel::HyMt2_7B) => {
            "Plus précis sur les phrases complexes ; partage auto CPU + GPU sur 4–6 Go VRAM."
        }
        (UiLang::De, HyMtModel::HyMt2_1_8B) => {
            "Leicht und schnell, läuft flüssig auf 4-GB-GPUs oder CPU in 12 Sprachen."
        }
        (UiLang::De, HyMtModel::HyMt2_7B) => {
            "Präziser bei komplexen Sätzen; teilt Last auf 4–6 GB VRAM automatisch zwischen CPU + GPU."
        }
        (UiLang::Es, HyMtModel::HyMt2_1_8B) => {
            "Ligero y rápido; funciona en GPUs de 4 GB VRAM o CPU en 12 idiomas."
        }
        (UiLang::Es, HyMtModel::HyMt2_7B) => {
            "Mayor precisión en frases complejas; reparte carga CPU + GPU en 4–6 GB VRAM."
        }
        (UiLang::Ru, HyMtModel::HyMt2_1_8B) => {
            "Лёгкая и быстрая, работает на GPU 4 ГБ VRAM или CPU для 12 языков."
        }
        (UiLang::Ru, HyMtModel::HyMt2_7B) => {
            "Точнее переводит сложные фразы; на 4–6 ГБ VRAM делит нагрузку CPU + GPU."
        }
    }
}

pub fn compute_mode_title(ui: UiLang, m: ComputeMode) -> &'static str {
    match (ui, m) {
        (UiLang::Vi, ComputeMode::Auto) => "Tự động",
        (UiLang::Vi, ComputeMode::GpuOnly) => "Chỉ GPU",
        (UiLang::Vi, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::Vi, ComputeMode::CpuOnly) => "Chỉ CPU",

        (UiLang::En, ComputeMode::Auto) => "Automatic",
        (UiLang::En, ComputeMode::GpuOnly) => "GPU Only",
        (UiLang::En, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::En, ComputeMode::CpuOnly) => "CPU Only",

        (UiLang::Zh, ComputeMode::Auto) => "自动",
        (UiLang::Zh, ComputeMode::GpuOnly) => "仅 GPU",
        (UiLang::Zh, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::Zh, ComputeMode::CpuOnly) => "仅 CPU",

        (UiLang::Ja, ComputeMode::Auto) => "自動",
        (UiLang::Ja, ComputeMode::GpuOnly) => "GPU のみ",
        (UiLang::Ja, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::Ja, ComputeMode::CpuOnly) => "CPU のみ",

        (UiLang::Ko, ComputeMode::Auto) => "자동",
        (UiLang::Ko, ComputeMode::GpuOnly) => "GPU 전용",
        (UiLang::Ko, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::Ko, ComputeMode::CpuOnly) => "CPU 전용",

        (UiLang::Fr, ComputeMode::Auto) => "Automatique",
        (UiLang::Fr, ComputeMode::GpuOnly) => "GPU uniquement",
        (UiLang::Fr, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::Fr, ComputeMode::CpuOnly) => "CPU uniquement",

        (UiLang::De, ComputeMode::Auto) => "Automatisch",
        (UiLang::De, ComputeMode::GpuOnly) => "Nur GPU",
        (UiLang::De, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::De, ComputeMode::CpuOnly) => "Nur CPU",

        (UiLang::Es, ComputeMode::Auto) => "Automático",
        (UiLang::Es, ComputeMode::GpuOnly) => "Solo GPU",
        (UiLang::Es, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::Es, ComputeMode::CpuOnly) => "Solo CPU",

        (UiLang::Ru, ComputeMode::Auto) => "Авто",
        (UiLang::Ru, ComputeMode::GpuOnly) => "Только GPU",
        (UiLang::Ru, ComputeMode::Hybrid) => "CPU + GPU",
        (UiLang::Ru, ComputeMode::CpuOnly) => "Только CPU",
    }
}

pub fn compute_mode_subtitle(ui: UiLang, m: ComputeMode) -> &'static str {
    match (ui, m) {
        (UiLang::Vi, ComputeMode::Auto) => "Tự chọn GPU / CPU tối ưu",
        (UiLang::Vi, ComputeMode::GpuOnly) => "Đẩy tối đa lên GPU",
        (UiLang::Vi, ComputeMode::Hybrid) => "Chia tải GPU & CPU/RAM",
        (UiLang::Vi, ComputeMode::CpuOnly) => "Không dùng GPU, chạy mọi máy",

        (UiLang::En, ComputeMode::Auto) => "Pick best GPU / CPU setup",
        (UiLang::En, ComputeMode::GpuOnly) => "Offload everything to GPU",
        (UiLang::En, ComputeMode::Hybrid) => "Split load between GPU & RAM",
        (UiLang::En, ComputeMode::CpuOnly) => "No GPU, works on any PC",

        (UiLang::Zh, ComputeMode::Auto) => "自动选择最佳 GPU / CPU 方案",
        (UiLang::Zh, ComputeMode::GpuOnly) => "全部交由 GPU 加速",
        (UiLang::Zh, ComputeMode::Hybrid) => "分担 GPU 与 CPU/内存负载",
        (UiLang::Zh, ComputeMode::CpuOnly) => "不使用 GPU，兼容所有电脑",

        (UiLang::Ja, ComputeMode::Auto) => "最適な GPU / CPU を自動選択",
        (UiLang::Ja, ComputeMode::GpuOnly) => "最大限 GPU に割り当て",
        (UiLang::Ja, ComputeMode::Hybrid) => "GPU と CPU/RAM に負荷分散",
        (UiLang::Ja, ComputeMode::CpuOnly) => "GPU 不使用、全環境で動作",

        (UiLang::Ko, ComputeMode::Auto) => "최적의 GPU / CPU 자동 선택",
        (UiLang::Ko, ComputeMode::GpuOnly) => "최대한 GPU에 할당",
        (UiLang::Ko, ComputeMode::Hybrid) => "GPU 및 CPU/RAM 부하 분산",
        (UiLang::Ko, ComputeMode::CpuOnly) => "GPU 미사용, 모든 PC 호환",

        (UiLang::Fr, ComputeMode::Auto) => "Choix optimal GPU / CPU",
        (UiLang::Fr, ComputeMode::GpuOnly) => "Tout décharger sur le GPU",
        (UiLang::Fr, ComputeMode::Hybrid) => "Répartir entre GPU et CPU/RAM",
        (UiLang::Fr, ComputeMode::CpuOnly) => "Sans GPU, fonctionne partout",

        (UiLang::De, ComputeMode::Auto) => "Beste GPU/CPU-Wahl automatisch",
        (UiLang::De, ComputeMode::GpuOnly) => "Maximal auf die GPU auslagern",
        (UiLang::De, ComputeMode::Hybrid) => "Last auf GPU & CPU/RAM teilen",
        (UiLang::De, ComputeMode::CpuOnly) => "Ohne GPU, läuft auf jedem PC",

        (UiLang::Es, ComputeMode::Auto) => "Elige mejor GPU / CPU",
        (UiLang::Es, ComputeMode::GpuOnly) => "Cargar todo en la GPU",
        (UiLang::Es, ComputeMode::Hybrid) => "Repartir entre GPU y CPU/RAM",
        (UiLang::Es, ComputeMode::CpuOnly) => "Sin GPU, apto para cualquier PC",

        (UiLang::Ru, ComputeMode::Auto) => "Оптимальный выбор GPU / CPU",
        (UiLang::Ru, ComputeMode::GpuOnly) => "Максимум на видеокарту",
        (UiLang::Ru, ComputeMode::Hybrid) => "Делить между GPU и CPU/RAM",
        (UiLang::Ru, ComputeMode::CpuOnly) => "Без GPU, работает везде",
    }
}

pub fn provider_label(ui: UiLang, p: TranslationProvider) -> &'static str {
    match p {
        TranslationProvider::HyMt2_1_8B => "Hy-MT2 1.8B (Local)",
        TranslationProvider::HyMt2_7B => "Hy-MT2 7B (Local)",
        TranslationProvider::None => match ui {
            UiLang::Vi => "Không dịch",
            UiLang::En => "No translation",
            UiLang::Zh => "不翻译",
            UiLang::Ja => "翻訳しない",
            UiLang::Ko => "번역 안 함",
            UiLang::Fr => "Sans traduction",
            UiLang::De => "Keine Übersetzung",
            UiLang::Es => "Sin traducción",
            UiLang::Ru => "Без перевода",
        },
    }
}

pub fn theme_subtitle(ui: UiLang, t: AppTheme) -> &'static str {
    match (ui, t) {
        (UiLang::Vi, AppTheme::Dark) => "Xám tối dịu mắt",
        (UiLang::Vi, AppTheme::DarkOled) => "Đen tuyệt đối #000",
        (UiLang::Vi, AppTheme::Light) => "Sáng rõ ban ngày",

        (UiLang::En, AppTheme::Dark) => "Soft studio gray",
        (UiLang::En, AppTheme::DarkOled) => "Pure black #000",
        (UiLang::En, AppTheme::Light) => "Crisp daylight look",

        (UiLang::Zh, AppTheme::Dark) => "柔和深灰护眼",
        (UiLang::Zh, AppTheme::DarkOled) => "纯净深黑 #000",
        (UiLang::Zh, AppTheme::Light) => "明亮清晰浅色",

        (UiLang::Ja, AppTheme::Dark) => "目に優しいダークグレー",
        (UiLang::Ja, AppTheme::DarkOled) => "漆黒 OLED #000",
        (UiLang::Ja, AppTheme::Light) => "明るいライトテーマ",

        (UiLang::Ko, AppTheme::Dark) => "눈이 편한 다크 그레이",
        (UiLang::Ko, AppTheme::DarkOled) => "완전한 블랙 #000",
        (UiLang::Ko, AppTheme::Light) => "선명한 라이트 모드",

        (UiLang::Fr, AppTheme::Dark) => "Gris sombre reposant",
        (UiLang::Fr, AppTheme::DarkOled) => "Noir absolu #000",
        (UiLang::Fr, AppTheme::Light) => "Thème clair lumineux",

        (UiLang::De, AppTheme::Dark) => "Angenehmes Dunkelgrau",
        (UiLang::De, AppTheme::DarkOled) => "Reines Schwarz #000",
        (UiLang::De, AppTheme::Light) => "Helles Tagesdesign",

        (UiLang::Es, AppTheme::Dark) => "Gris oscuro suave",
        (UiLang::Es, AppTheme::DarkOled) => "Negro puro #000",
        (UiLang::Es, AppTheme::Light) => "Tema claro luminoso",

        (UiLang::Ru, AppTheme::Dark) => "Мягкий тёмно-серый",
        (UiLang::Ru, AppTheme::DarkOled) => "Чистый чёрный #000",
        (UiLang::Ru, AppTheme::Light) => "Светлая дневная тема",
    }
}

pub fn short_stage(ui: UiLang, stage: &str) -> String {
    let s = tr(ui);
    if stage.contains("FFmpeg") {
        s.stage_extract.to_string()
    } else if stage.contains("nhận diện") {
        s.stage_transcribe.to_string()
    } else if stage.contains("căn chỉnh") {
        s.stage_align.to_string()
    } else if stage.contains("dịch") {
        s.stage_translate.to_string()
    } else {
        stage.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_languages_have_non_empty_strings() {
        for lang in UiLang::ALL {
            let s = tr(lang);
            assert!(!s.settings_title.is_empty());
            assert!(!s.drop_title.is_empty());
            assert!(!s.sec_app_language.is_empty());
            assert!(!s.btn_download.is_empty());
            assert!(!s.btn_delete.is_empty());
            assert!(!provider_label(lang, TranslationProvider::None).is_empty());
            assert!(!theme_subtitle(lang, AppTheme::DarkOled).is_empty());
            assert!(!compute_mode_title(lang, ComputeMode::Auto).is_empty());
            assert!(!whisper_model_desc(lang, WhisperModel::LargeV3Turbo).is_empty());
            assert!(!hymt_model_desc(lang, HyMtModel::HyMt2_1_8B).is_empty());
            assert!(!source_lang_label(lang, SourceLanguage::Auto).is_empty());
            assert!(!target_lang_label(lang, TargetLanguage::Vi).is_empty());
        }
    }
}
