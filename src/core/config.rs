use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const SILERO_VAD_FILENAME: &str = "ggml-silero-v5.1.2.bin";
pub const SILERO_VAD_URL: &str =
    "https://huggingface.co/ggml-org/whisper-vad/resolve/main/ggml-silero-v5.1.2.bin";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WhisperModel {
    LargeV3Turbo,
    LargeV2Sync,
}

impl Default for WhisperModel {
    fn default() -> Self {
        Self::LargeV3Turbo
    }
}

impl WhisperModel {
    pub const ALL: [WhisperModel; 2] = [WhisperModel::LargeV3Turbo, WhisperModel::LargeV2Sync];

    pub fn filename(self) -> &'static str {
        match self {
            Self::LargeV3Turbo => "ggml-large-v3-turbo-q8_0.bin",
            Self::LargeV2Sync => "ggml-large-v2-q5_0.bin",
        }
    }

    pub fn download_url(self) -> &'static str {
        match self {
            Self::LargeV3Turbo => {
                "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v3-turbo-q8_0.bin"
            }
            Self::LargeV2Sync => {
                "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-large-v2-q5_0.bin"
            }
        }
    }

    pub fn dtw_preset(self) -> &'static str {
        match self {
            Self::LargeV3Turbo => "large.v3.turbo",
            Self::LargeV2Sync => "large.v2",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::LargeV3Turbo => "large-v3-turbo",
            Self::LargeV2Sync => "large-v2 Sync",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            Self::LargeV3Turbo => "large-v3-turbo",
            Self::LargeV2Sync => "large-v2 Sync",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SourceLanguage {
    Auto,
    En,
    Ja,
    Zh,
    Ko,
    Vi,
    Fr,
    De,
    Es,
    Ru,
}

impl Default for SourceLanguage {
    fn default() -> Self {
        Self::Auto
    }
}

impl SourceLanguage {
    pub const ALL: [SourceLanguage; 10] = [
        Self::Auto,
        Self::En,
        Self::Ja,
        Self::Zh,
        Self::Ko,
        Self::Vi,
        Self::Fr,
        Self::De,
        Self::Es,
        Self::Ru,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::En => "en",
            Self::Ja => "ja",
            Self::Zh => "zh",
            Self::Ko => "ko",
            Self::Vi => "vi",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Es => "es",
            Self::Ru => "ru",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetLanguage {
    Vi,
    En,
    Zh,
    Ja,
    Ko,
    Fr,
    De,
    Es,
    Ru,
    Th,
    Id,
    Pt,
}

impl TargetLanguage {
    pub const ALL: [TargetLanguage; 12] = [
        Self::Vi,
        Self::En,
        Self::Zh,
        Self::Ja,
        Self::Ko,
        Self::Fr,
        Self::De,
        Self::Es,
        Self::Ru,
        Self::Th,
        Self::Id,
        Self::Pt,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
            Self::Zh => "zh",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::Fr => "fr",
            Self::De => "de",
            Self::Es => "es",
            Self::Ru => "ru",
            Self::Th => "th",
            Self::Id => "id",
            Self::Pt => "pt",
        }
    }

    pub fn short_code(self) -> &'static str {
        match self {
            Self::Vi => "VI",
            Self::En => "EN",
            Self::Zh => "ZH",
            Self::Ja => "JA",
            Self::Ko => "KO",
            Self::Fr => "FR",
            Self::De => "DE",
            Self::Es => "ES",
            Self::Ru => "RU",
            Self::Th => "TH",
            Self::Id => "ID",
            Self::Pt => "PT",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Vi => "Tiếng Việt",
            Self::En => "Tiếng Anh",
            Self::Zh => "Tiếng Trung",
            Self::Ja => "Tiếng Nhật",
            Self::Ko => "Tiếng Hàn",
            Self::Fr => "Tiếng Pháp",
            Self::De => "Tiếng Đức",
            Self::Es => "Tiếng Tây Ban Nha",
            Self::Ru => "Tiếng Nga",
            Self::Th => "Tiếng Thái",
            Self::Id => "Tiếng Indonesia",
            Self::Pt => "Tiếng Bồ Đào Nha",
        }
    }

    pub fn prompt_name(self) -> &'static str {
        match self {
            Self::Vi => "Vietnamese",
            Self::En => "English",
            Self::Zh => "Simplified Chinese",
            Self::Ja => "Japanese",
            Self::Ko => "Korean",
            Self::Fr => "French",
            Self::De => "German",
            Self::Es => "Spanish",
            Self::Ru => "Russian",
            Self::Th => "Thai",
            Self::Id => "Indonesian",
            Self::Pt => "Portuguese",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HyMtModel {
    HyMt2_1_8B,
    HyMt2_7B,
}

impl Default for HyMtModel {
    fn default() -> Self {
        Self::HyMt2_1_8B
    }
}

impl HyMtModel {
    pub const ALL: [HyMtModel; 2] = [Self::HyMt2_1_8B, Self::HyMt2_7B];

    pub fn filename(self) -> &'static str {
        match self {
            Self::HyMt2_1_8B => "Hy-MT2-1.8B-Q4_K_M.gguf",
            Self::HyMt2_7B => "Hy-MT2-7B-Q4_K_M.gguf",
        }
    }

    pub fn download_url(self) -> &'static str {
        match self {
            Self::HyMt2_1_8B => {
                "https://huggingface.co/tencent/Hy-MT2-1.8B-GGUF/resolve/main/Hy-MT2-1.8B-Q4_K_M.gguf"
            }
            Self::HyMt2_7B => {
                "https://huggingface.co/tencent/Hy-MT2-7B-GGUF/resolve/main/Hy-MT2-7B-Q4_K_M.gguf"
            }
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::HyMt2_1_8B => "Hy-MT2 1.8B",
            Self::HyMt2_7B => "Hy-MT2 7B",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ComputeMode {
    Auto,
    GpuOnly,
    Hybrid,
    CpuOnly,
}

impl Default for ComputeMode {
    fn default() -> Self {
        Self::Auto
    }
}

impl ComputeMode {
    pub const ALL: [ComputeMode; 4] = [Self::Auto, Self::GpuOnly, Self::Hybrid, Self::CpuOnly];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TranslationProvider {
    HyMt2_1_8B,
    HyMt2_7B,
    None,
}

impl Default for TranslationProvider {
    fn default() -> Self {
        Self::HyMt2_1_8B
    }
}

impl TranslationProvider {
    pub const ALL: [TranslationProvider; 3] = [Self::HyMt2_1_8B, Self::HyMt2_7B, Self::None];

    pub fn local_hy_mt_model(self) -> Option<HyMtModel> {
        match self {
            Self::HyMt2_1_8B => Some(HyMtModel::HyMt2_1_8B),
            Self::HyMt2_7B => Some(HyMtModel::HyMt2_7B),
            Self::None => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppTheme {
    Dark,
    DarkOled,
    Light,
}

impl Default for AppTheme {
    fn default() -> Self {
        Self::Dark
    }
}

impl AppTheme {
    pub const ALL: [AppTheme; 3] = [Self::Dark, Self::DarkOled, Self::Light];

    pub fn title(self) -> &'static str {
        match self {
            Self::Dark => "Dark",
            Self::DarkOled => "Dark OLED",
            Self::Light => "Light",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiLang {
    Vi,
    En,
    Zh,
    Ja,
    Ko,
    Fr,
    De,
    Es,
    Ru,
}

impl Default for UiLang {
    fn default() -> Self {
        Self::Vi
    }
}

impl UiLang {
    pub const ALL: [UiLang; 9] = [
        Self::Vi,
        Self::En,
        Self::Zh,
        Self::Ja,
        Self::Ko,
        Self::Fr,
        Self::De,
        Self::Es,
        Self::Ru,
    ];

    pub fn native_name(self) -> &'static str {
        match self {
            Self::Vi => "Tiếng Việt",
            Self::En => "English",
            Self::Zh => "中文 (简体)",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::Fr => "Français",
            Self::De => "Deutsch",
            Self::Es => "Español",
            Self::Ru => "Русский",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub ui_lang: UiLang,
    pub theme: AppTheme,
    pub compute_mode: ComputeMode,
    pub cpu_threads: usize,
    #[serde(alias = "hy_mt_7b_gpu_layers")]
    pub hy_mt_gpu_layers: u8,
    pub selected_model: WhisperModel,
    pub source_language: SourceLanguage,
    pub translation_provider: TranslationProvider,
    pub target_languages: Vec<TargetLanguage>,
    pub custom_output_dir: Option<PathBuf>,
    pub bilingual_srt: bool,
    pub keep_original_srt: bool,
    pub use_vad: bool,
    pub use_dtw: bool,
    pub beam_size: u8,
    pub max_chars_per_line: usize,
    pub max_lines: usize,
    pub max_segment_secs: f64,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            ui_lang: UiLang::Vi,
            theme: AppTheme::Dark,
            compute_mode: ComputeMode::Auto,
            cpu_threads: 0,
            hy_mt_gpu_layers: 0,
            selected_model: WhisperModel::LargeV3Turbo,
            source_language: SourceLanguage::Auto,
            translation_provider: TranslationProvider::HyMt2_1_8B,
            target_languages: vec![TargetLanguage::Vi],
            custom_output_dir: None,
            bilingual_srt: false,
            keep_original_srt: true,
            use_vad: true,
            use_dtw: true,
            beam_size: 5,
            max_chars_per_line: 45,
            max_lines: 2,
            max_segment_secs: 6.0,
        }
    }
}

impl AppConfig {
    pub fn max_cpu_threads() -> usize {
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(4)
            .max(1)
    }

    pub fn resolved_cpu_threads(&self) -> usize {
        if self.cpu_threads > 0 {
            self.cpu_threads.min(Self::max_cpu_threads())
        } else {
            let total = Self::max_cpu_threads();
            (total / 2).clamp(2, 12).min(total)
        }
    }
    pub fn config_file_path() -> PathBuf {
        app_root_dir().join("config.json")
    }

    pub fn load() -> Self {
        let path = Self::config_file_path();
        if let Ok(raw) = fs::read_to_string(&path) {
            if let Ok(cfg) = serde_json::from_str::<Self>(&raw) {
                return cfg;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::config_file_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)?;
        fs::write(path, json)?;
        Ok(())
    }
}

/// Returns the folder containing `whisper-vie.exe` (or the project root during `cargo run`/`cargo test`).
pub fn app_root_dir() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let parent_str = parent.to_string_lossy().to_ascii_lowercase();
            let in_cargo_target = parent_str.contains("\\target\\")
                || parent_str.contains("/target/")
                || parent_str.contains("whispervie-target");
            if !in_cargo_target {
                return parent.to_path_buf();
            }
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        if cwd.join("Cargo.toml").exists() {
            return cwd;
        }
        return cwd;
    }
    PathBuf::from(".")
}

pub fn assets_dir() -> PathBuf {
    app_root_dir().join("assets")
}

pub fn whisper_bin_dir() -> PathBuf {
    assets_dir().join("bin")
}

pub fn models_dir() -> PathBuf {
    assets_dir().join("models")
}

pub fn temp_dir() -> PathBuf {
    assets_dir().join("temp")
}

pub fn local_ffmpeg_path() -> PathBuf {
    whisper_bin_dir().join("ffmpeg.exe")
}

pub fn whisper_cli_path() -> PathBuf {
    whisper_bin_dir().join("whisper-cli.exe")
}

pub fn silero_vad_path() -> PathBuf {
    models_dir().join(SILERO_VAD_FILENAME)
}

pub fn model_path(model: WhisperModel) -> PathBuf {
    models_dir().join(model.filename())
}

pub fn llama_bin_dir() -> PathBuf {
    assets_dir().join("llama")
}

pub fn llama_server_path() -> PathBuf {
    llama_bin_dir().join("llama-server.exe")
}

pub fn hy_mt_model_path(model: HyMtModel) -> PathBuf {
    models_dir().join(model.filename())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_language_codes_and_prompts_valid() {
        assert_eq!(TargetLanguage::ALL.len(), 12);
        assert_eq!(TargetLanguage::Vi.code(), "vi");
        assert_eq!(TargetLanguage::Vi.short_code(), "VI");
        assert_eq!(TargetLanguage::Zh.code(), "zh");
        assert_eq!(TargetLanguage::Ja.prompt_name(), "Japanese");
        assert_eq!(AppConfig::default().target_languages, vec![TargetLanguage::Vi]);
    }

    #[test]
    fn app_theme_has_three_modes_and_dark_default() {
        assert_eq!(AppTheme::ALL.len(), 3);
        assert_eq!(AppConfig::default().theme, AppTheme::Dark);
    }

    #[test]
    fn ui_lang_has_nine_languages_and_vi_default() {
        assert_eq!(UiLang::ALL.len(), 9);
        assert_eq!(AppConfig::default().ui_lang, UiLang::Vi);
    }
}
