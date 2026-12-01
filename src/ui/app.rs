use crate::core::config::{
    app_root_dir, assets_dir, AppConfig, AppTheme, ComputeMode, HyMtModel, SourceLanguage,
    TargetLanguage, TranslationProvider, UiLang, WhisperModel,
};
use crate::core::downloader::{
    delete_hy_mt_model, delete_llama_engine, delete_silero_vad, delete_whisper_engine,
    delete_whisper_model, detect_env_status, run_download_target, DownloadProgress,
    DownloadTarget, EnvStatus,
};
use crate::core::pipeline::{run_batch_pipeline, ExportedTrack, PipelineEvent};
use crate::core::srt::{format_srt_timestamp, render_srt, write_srt_file, SrtOutputMode};
use crate::ui::i18n::{self, tr, Strings};
use crate::ui::theme::{
    apply_modern_theme, card_frame, primary_button, secondary_button, status_dot, ThemePalette,
};
use eframe::egui;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver};

#[derive(Debug, Clone, PartialEq, Eq)]
enum JobStatus {
    Pending,
    Running(String),
    Done(PathBuf),
    Failed(String),
}

#[derive(Debug, Clone)]
struct QueueItem {
    path: PathBuf,
    status: JobStatus,
    progress: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AppPage {
    Home,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsTab {
    Hardware,
    Appearance,
    SpeechToText,
    Translation,
    Subtitles,
    About,
}

impl SettingsTab {
    const ALL: [SettingsTab; 6] = [
        Self::Hardware,
        Self::Appearance,
        Self::SpeechToText,
        Self::Translation,
        Self::Subtitles,
        Self::About,
    ];

    fn label(self, s: &'static Strings) -> &'static str {
        match self {
            Self::Hardware => s.tab_hardware,
            Self::Appearance => s.tab_appearance,
            Self::SpeechToText => s.tab_stt,
            Self::Translation => s.tab_translation,
            Self::Subtitles => s.settings_tab_subtitles,
            Self::About => s.tab_about,
        }
    }

    fn keywords(self) -> &'static str {
        match self {
            Self::Hardware => "phan cung hardware cpu gpu cuda vulkan hybrid threads layers vram",
            Self::Appearance => {
                "giao dien appearance theme mau dark oled light sang toi ngon ngu language lang"
            }
            Self::SpeechToText => "speech to text whisper cuda cpu silero vad dtw beam turbo v2",
            Self::Translation => "translation dich hy-mt2 llama gpu layers provider local",
            Self::Subtitles => "phu de subtitles xuat export srt song ngu bilingual chars folder",
            Self::About => "gioi thieu about gpu cpu ffmpeg version phien ban portable reset",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BottomTab {
    PreviewSrt,
    SystemLog,
}

enum SetupMessage {
    Progress(DownloadProgress),
    Finished(Result<EnvStatus, String>),
}

pub struct WhisperVieApp {
    rt: Arc<Runtime>,
    config: AppConfig,
    env: EnvStatus,

    page: AppPage,
    settings_tab: SettingsTab,
    settings_search: String,

    queue: Vec<QueueItem>,
    is_running: bool,
    is_downloading: bool,
    cancel_flag: Arc<AtomicBool>,

    download_status: Option<DownloadProgress>,
    setup_rx: Option<UnboundedReceiver<SetupMessage>>,
    pipeline_rx: Option<UnboundedReceiver<PipelineEvent>>,

    active_tab: BottomTab,
    preview_output_path: Option<PathBuf>,
    exported_tracks: Vec<ExportedTrack>,
    selected_track_idx: usize,
    logs: Vec<String>,
    status_banner: Option<(String, bool)>,
}

impl WhisperVieApp {
    pub fn new(rt: Arc<Runtime>, config: AppConfig) -> Self {
        let env = detect_env_status();
        let mut logs = Vec::new();
        logs.push(format!(
            "CPU: {} ({} luồng)",
            env.hardware.cpu_name, env.hardware.cpu_cores
        ));
        logs.push(format!("GPU: {}", env.hardware.gpu_summary()));
        if let Some(ff) = &env.ffmpeg_path {
            logs.push(format!("FFmpeg: {}", ff.display()));
        }

        Self {
            rt,
            config,
            env,
            page: AppPage::Home,
            settings_tab: SettingsTab::Hardware,
            settings_search: String::new(),
            queue: Vec::new(),
            is_running: false,
            is_downloading: false,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            download_status: None,
            setup_rx: None,
            pipeline_rx: None,
            active_tab: BottomTab::PreviewSrt,
            preview_output_path: None,
            exported_tracks: Vec::new(),
            selected_track_idx: 0,
            logs,
            status_banner: None,
        }
    }

    fn save_config(&mut self) {
        if let Err(e) = self.config.save() {
            self.logs.push(format!("[Cảnh báo] Không lưu được config: {e}"));
        }
    }

    fn add_files(&mut self, paths: Vec<PathBuf>) {
        let supported = [
            "mp4", "mkv", "mov", "avi", "webm", "flv", "ts", "m4v", "mp3", "wav", "m4a", "aac",
            "flac", "ogg", "opus", "wma",
        ];
        for path in paths {
            if !path.is_file() {
                continue;
            }
            let ext_ok = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| supported.contains(&e.to_ascii_lowercase().as_str()))
                .unwrap_or(false);
            if !ext_ok {
                continue;
            }
            if !self.queue.iter().any(|q| q.path == path) {
                self.queue.push(QueueItem {
                    path,
                    status: JobStatus::Pending,
                    progress: 0.0,
                });
            }
        }
    }

    fn start_download(&mut self, ctx: &egui::Context, target: DownloadTarget) {
        if self.is_downloading || self.is_running {
            return;
        }
        self.cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel_flag.clone();
        let (tx, rx) = unbounded_channel::<SetupMessage>();
        let (prog_tx, mut prog_rx) = unbounded_channel::<DownloadProgress>();
        self.setup_rx = Some(rx);
        self.is_downloading = true;
        self.status_banner = None;

        let compute_mode = self.config.compute_mode;
        let hardware = self.env.hardware.clone();
        let ctx_clone = ctx.clone();
        self.rt.spawn(async move {
            let tx_prog = tx.clone();
            let ctx_prog = ctx_clone.clone();
            let forward = tokio::spawn(async move {
                while let Some(p) = prog_rx.recv().await {
                    let _ = tx_prog.send(SetupMessage::Progress(p));
                    ctx_prog.request_repaint();
                }
            });

            let result = run_download_target(target, compute_mode, hardware, prog_tx, cancel)
                .await
                .map_err(|e| format!("{e:#}"));
            let _ = forward.await;
            let _ = tx.send(SetupMessage::Finished(result));
            ctx_clone.request_repaint();
        });
    }

    fn start_processing(&mut self, ctx: &egui::Context) {
        if self.is_running || self.is_downloading || self.queue.is_empty() {
            return;
        }

        let s = tr(self.config.ui_lang);
        let Some(ffmpeg_path) = self.env.ffmpeg_path.clone() else {
            self.status_banner = Some((s.err_no_ffmpeg.to_string(), true));
            return;
        };

        if !self
            .env
            .is_ready_for(self.config.selected_model, self.config.translation_provider)
        {
            self.status_banner = Some((s.err_missing_ai.to_string(), true));
            return;
        }

        self.save_config();
        self.cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel = self.cancel_flag.clone();
        let (tx, rx) = unbounded_channel::<PipelineEvent>();
        self.pipeline_rx = Some(rx);
        self.is_running = true;
        self.status_banner = None;

        let mut pending_files = Vec::new();
        for (idx, item) in self.queue.iter_mut().enumerate() {
            if !matches!(item.status, JobStatus::Done(_)) {
                item.status = JobStatus::Pending;
                item.progress = 0.0;
                pending_files.push((idx, item.path.clone()));
            }
        }

        if pending_files.is_empty() {
            for (idx, item) in self.queue.iter_mut().enumerate() {
                item.status = JobStatus::Pending;
                item.progress = 0.0;
                pending_files.push((idx, item.path.clone()));
            }
        }

        let config = self.config.clone();
        let hardware = self.env.hardware.clone();
        let ctx_clone = ctx.clone();

        self.rt.spawn(async move {
            let (inner_tx, mut inner_rx) = unbounded_channel::<PipelineEvent>();
            let ctx_ev = ctx_clone.clone();
            let forward = tokio::spawn(async move {
                while let Some(ev) = inner_rx.recv().await {
                    let _ = tx.send(ev);
                    ctx_ev.request_repaint();
                }
            });

            run_batch_pipeline(
                pending_files,
                config,
                hardware,
                ffmpeg_path,
                inner_tx,
                cancel,
            )
            .await;
            let _ = forward.await;
            ctx_clone.request_repaint();
        });
    }

    fn poll_async_events(&mut self) {
        let ui_lang = self.config.ui_lang;
        let s = tr(ui_lang);

        if let Some(rx) = &mut self.setup_rx {
            let mut finished = false;
            while let Ok(msg) = rx.try_recv() {
                match msg {
                    SetupMessage::Progress(p) => {
                        self.download_status = Some(p);
                    }
                    SetupMessage::Finished(res) => {
                        finished = true;
                        self.is_downloading = false;
                        self.download_status = None;
                        match res {
                            Ok(new_env) => {
                                self.env = new_env;
                                self.status_banner = Some((s.msg_download_ok.to_string(), false));
                                self.logs.push("[Setup] OK".to_string());
                            }
                            Err(err) => {
                                self.status_banner = Some((err.clone(), true));
                                self.logs.push(format!("[Setup Error] {err}"));
                            }
                        }
                    }
                }
            }
            if finished {
                self.setup_rx = None;
            }
        }

        if let Some(rx) = &mut self.pipeline_rx {
            let mut done = false;
            while let Ok(ev) = rx.try_recv() {
                match ev {
                    PipelineEvent::FileStarted { index, name } => {
                        if let Some(item) = self.queue.get_mut(index) {
                            item.status = JobStatus::Running(s.stage_init.to_string());
                            item.progress = 0.02;
                        }
                        self.logs.push(format!("--- {name} ---"));
                    }
                    PipelineEvent::StageChanged { index, stage } => {
                        if let Some(item) = self.queue.get_mut(index) {
                            item.status = JobStatus::Running(i18n::short_stage(ui_lang, &stage));
                        }
                    }
                    PipelineEvent::Progress { index, fraction } => {
                        if let Some(item) = self.queue.get_mut(index) {
                            item.progress = fraction.clamp(0.0, 1.0);
                        }
                    }
                    PipelineEvent::Log(line) => {
                        if self.logs.len() > 800 {
                            self.logs.remove(0);
                        }
                        self.logs.push(line);
                    }
                    PipelineEvent::CuesReady {
                        primary_output_path,
                        exports,
                    } => {
                        self.preview_output_path = Some(primary_output_path);
                        self.exported_tracks = exports;
                        self.selected_track_idx = 0;
                        self.active_tab = BottomTab::PreviewSrt;
                    }
                    PipelineEvent::FileFinished { index, output_path } => {
                        if let Some(item) = self.queue.get_mut(index) {
                            item.progress = 1.0;
                            item.status = JobStatus::Done(output_path);
                        }
                    }
                    PipelineEvent::FileFailed { index, error } => {
                        if let Some(item) = self.queue.get_mut(index) {
                            item.status = JobStatus::Failed(error);
                        }
                    }
                    PipelineEvent::AllDone {
                        cancelled,
                        succeeded,
                        failed,
                    } => {
                        done = true;
                        self.is_running = false;
                        self.status_banner = Some(if cancelled {
                            (s.msg_stopped.to_string(), true)
                        } else if failed > 0 && succeeded == 0 {
                            (
                                s.msg_all_failed.replace("{failed}", &failed.to_string()),
                                true,
                            )
                        } else if failed > 0 {
                            (
                                s.msg_partial_failed
                                    .replace("{succeeded}", &succeeded.to_string())
                                    .replace("{failed}", &failed.to_string()),
                                true,
                            )
                        } else if self.config.translation_provider == TranslationProvider::None
                            || self.config.target_languages.is_empty()
                        {
                            (
                                s.msg_done_orig_only
                                    .replace("{succeeded}", &succeeded.to_string()),
                                false,
                            )
                        } else if self.config.target_languages.len() == 1 {
                            let code = self.config.target_languages[0].code();
                            (
                                s.msg_done_orig_and_one
                                    .replace("{succeeded}", &succeeded.to_string())
                                    .replace("{code}", code),
                                false,
                            )
                        } else {
                            (
                                s.msg_done_orig_and_many
                                    .replace("{succeeded}", &succeeded.to_string())
                                    .replace(
                                        "{count}",
                                        &self.config.target_languages.len().to_string(),
                                    ),
                                false,
                            )
                        });
                    }
                }
            }
            if done {
                self.pipeline_rx = None;
            }
        }
    }

    fn save_edited_srt(&mut self) {
        let s = tr(self.config.ui_lang);
        let Some(track) = self.exported_tracks.get(self.selected_track_idx) else {
            return;
        };
        let mode = if track.is_original_only {
            SrtOutputMode::OriginalOnly
        } else {
            SrtOutputMode::TranslatedOnly
        };
        let label = if track.is_original_only {
            s.track_orig_label
        } else {
            track.label.as_str()
        };
        let content = render_srt(&track.cues, mode, self.config.max_chars_per_line);
        match write_srt_file(&track.output_path, &content) {
            Ok(()) => {
                self.status_banner = Some((s.msg_saved_edits.replace("{label}", label), false));
            }
            Err(e) => {
                self.status_banner = Some((format!("{} {e}", s.err_save_prefix), true));
            }
        }
    }

    fn render_header(&mut self, ctx: &egui::Context, p: &ThemePalette) {
        let s = tr(self.config.ui_lang);
        egui::TopBottomPanel::top("header")
            .frame(
                egui::Frame::new()
                    .fill(p.bg_surface)
                    .inner_margin(egui::Margin::symmetric(16, 10))
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new("WhisperVie")
                            .size(17.0)
                            .strong()
                            .color(p.text_primary),
                    );
                    ui.add_space(6.0);

                    let hw_badge = self.env.hardware.short_badge(self.config.compute_mode);
                    let hw_color = if self.config.compute_mode != ComputeMode::CpuOnly
                        && self.env.hardware.has_any_gpu()
                    {
                        p.green
                    } else {
                        p.accent
                    };
                    egui::Frame::new()
                        .fill(p.bg_elevated)
                        .stroke(egui::Stroke::new(1.0_f32, p.border))
                        .corner_radius(egui::CornerRadius::same(12))
                        .inner_margin(egui::Margin::symmetric(10, 4))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 6.0;
                                status_dot(ui, hw_color);
                                ui.label(
                                    egui::RichText::new(hw_badge)
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                            });
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let nav_label = match self.page {
                            AppPage::Home => s.nav_settings,
                            AppPage::Settings => s.nav_back,
                        };
                        if secondary_button(ui, p, nav_label, true).clicked() {
                            self.page = match self.page {
                                AppPage::Home => AppPage::Settings,
                                AppPage::Settings => AppPage::Home,
                            };
                        }

                        if self.is_downloading {
                            if secondary_button(ui, p, s.btn_cancel, true).clicked() {
                                self.cancel_flag.store(true, Ordering::Relaxed);
                            }
                            if let Some(dl) = &self.download_status {
                                let status_txt = match dl.total_bytes {
                                    Some(t) if t > 0 => format!(
                                        "{} · {:.0}/{:.0} MB",
                                        dl.item,
                                        dl.downloaded_bytes as f64 / 1_048_576.0,
                                        t as f64 / 1_048_576.0
                                    ),
                                    _ => dl.message.clone(),
                                };
                                if let Some(frac) = dl.fraction() {
                                    ui.add(
                                        egui::ProgressBar::new(frac)
                                            .desired_width(140.0)
                                            .fill(p.accent)
                                            .show_percentage(),
                                    );
                                } else {
                                    ui.spinner();
                                }
                                ui.label(
                                    egui::RichText::new(status_txt)
                                        .size(12.5)
                                        .color(p.text_secondary),
                                );
                            }
                        } else {
                            let ready = self.env.is_ready_for(
                                self.config.selected_model,
                                self.config.translation_provider,
                            );

                            if !ready {
                                if primary_button(ui, p, s.btn_install_ai, true).clicked() {
                                    let target = DownloadTarget::DefaultBundle(
                                        self.config.selected_model,
                                        self.config.translation_provider.local_hy_mt_model(),
                                    );
                                    self.start_download(ctx, target);
                                }
                            } else {
                                let ready_pill = egui::Frame::new()
                                    .fill(p.bg_elevated)
                                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                                    .corner_radius(egui::CornerRadius::same(12))
                                    .inner_margin(egui::Margin::symmetric(10, 4))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 6.0;
                                            status_dot(ui, p.green);
                                            ui.label(
                                                egui::RichText::new(s.status_ready)
                                                    .size(12.0)
                                                    .color(p.text_secondary),
                                            );
                                        });
                                    });
                                if ready_pill.response.interact(egui::Sense::click()).clicked() {
                                    self.env = detect_env_status();
                                }
                            }
                        }
                    });
                });
            });
    }

    fn render_home_page(&mut self, ctx: &egui::Context, p: &ThemePalette) {
        let ui_lang = self.config.ui_lang;
        let s = tr(ui_lang);

        egui::SidePanel::left("sidebar")
            .resizable(false)
            .exact_width(276.0)
            .frame(
                egui::Frame::new()
                    .fill(p.bg_surface)
                    .inner_margin(egui::Margin::same(14))
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle)),
            )
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    let mut changed = false;

                    section_label(ui, p, s.sec_stt);
                    for model in WhisperModel::ALL {
                        let selected = self.config.selected_model == model;
                        let downloaded = self.env.is_model_downloaded(model);

                        let fill = if selected { p.accent_soft } else { p.bg_elevated };
                        let stroke = if selected {
                            egui::Stroke::new(1.2_f32, p.accent)
                        } else {
                            egui::Stroke::new(1.0_f32, p.border)
                        };

                        let resp = egui::Frame::new()
                            .fill(fill)
                            .stroke(stroke)
                            .corner_radius(egui::CornerRadius::same(8))
                            .inner_margin(egui::Margin::symmetric(12, 9))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(model.title())
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            status_dot(
                                                ui,
                                                if downloaded { p.green } else { p.amber },
                                            );
                                        },
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(i18n::whisper_model_subtitle(ui_lang, model))
                                        .size(12.0)
                                        .color(p.text_secondary),
                                );
                            })
                            .response
                            .interact(egui::Sense::click());

                        if resp.clicked() && !selected {
                            self.config.selected_model = model;
                            changed = true;
                        }
                    }

                    ui.add_space(6.0);
                    section_label(ui, p, s.sec_source_lang);
                    egui::ComboBox::from_id_salt("src_lang")
                        .width(ui.available_width())
                        .selected_text(i18n::source_lang_label(ui_lang, self.config.source_language))
                        .show_ui(ui, |ui| {
                            for lang in SourceLanguage::ALL {
                                if ui
                                    .selectable_value(
                                        &mut self.config.source_language,
                                        lang,
                                        i18n::source_lang_label(ui_lang, lang),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });

                    ui.add_space(6.0);
                    section_label(ui, p, s.sec_translate);
                    egui::ComboBox::from_id_salt("tr_provider")
                        .width(ui.available_width())
                        .selected_text(i18n::provider_label(
                            ui_lang,
                            self.config.translation_provider,
                        ))
                        .show_ui(ui, |ui| {
                            for prov in TranslationProvider::ALL {
                                if ui
                                    .selectable_value(
                                        &mut self.config.translation_provider,
                                        prov,
                                        i18n::provider_label(ui_lang, prov),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            }
                        });

                    if let Some(hy) = self.config.translation_provider.local_hy_mt_model() {
                        let ok = self.env.llama_server_ready && self.env.is_hy_mt_downloaded(hy);
                        ui.horizontal(|ui| {
                            status_dot(ui, if ok { p.green } else { p.amber });
                            let txt = if ok {
                                format!("{} {}", hy.title(), s.model_ready_suffix)
                            } else {
                                format!("{} {}", hy.title(), s.model_missing_suffix)
                            };
                            ui.label(egui::RichText::new(txt).size(12.0).color(p.text_secondary));
                        });
                    }

                    if self.config.translation_provider != TranslationProvider::None {
                        ui.add_space(6.0);
                        section_label(ui, p, s.sec_target_lang);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                            for lang in TargetLanguage::ALL {
                                let active = self.config.target_languages.contains(&lang);
                                let btn = egui::Button::new(
                                    egui::RichText::new(lang.short_code()).size(12.0).color(
                                        if active {
                                            p.text_primary
                                        } else {
                                            p.text_secondary
                                        },
                                    ),
                                )
                                .fill(if active { p.accent_soft } else { p.bg_elevated })
                                .stroke(egui::Stroke::new(
                                    1.0_f32,
                                    if active { p.accent } else { p.border },
                                ))
                                .corner_radius(egui::CornerRadius::same(6));

                                if ui
                                    .add(btn)
                                    .on_hover_text(i18n::target_lang_label(ui_lang, lang))
                                    .clicked()
                                {
                                    if active {
                                        self.config.target_languages.retain(|&l| l != lang);
                                    } else {
                                        self.config.target_languages.push(lang);
                                    }
                                    changed = true;
                                }
                            }
                        });
                    }

                    ui.add_space(6.0);
                    section_label(ui, p, s.sec_export);
                    let export_note = if self.config.translation_provider
                        == TranslationProvider::None
                        || self.config.target_languages.is_empty()
                    {
                        s.export_orig_only.to_string()
                    } else {
                        let codes: Vec<String> = self
                            .config
                            .target_languages
                            .iter()
                            .map(|l| format!(".{}.srt", l.code()))
                            .collect();
                        format!("{} {}", s.export_orig_plus, codes.join(", "))
                    };
                    ui.label(
                        egui::RichText::new(export_note)
                            .size(12.0)
                            .color(p.text_secondary),
                    );

                    if changed {
                        self.save_config();
                    }
                });
            });

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg_canvas)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                self.render_toast(ui, p);

                let is_hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());

                if self.queue.is_empty() && self.exported_tracks.is_empty() {
                    let stroke = if is_hovering {
                        egui::Stroke::new(1.5_f32, p.accent)
                    } else {
                        egui::Stroke::new(1.0_f32, p.border)
                    };
                    egui::Frame::new()
                        .fill(p.bg_surface)
                        .stroke(stroke)
                        .corner_radius(egui::CornerRadius::same(12))
                        .inner_margin(egui::Margin::same(24))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.set_height(ui.available_height());
                            ui.centered_and_justified(|ui| {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(ui.available_height() * 0.28);
                                    ui.label(
                                        egui::RichText::new(s.drop_title)
                                            .size(18.0)
                                            .strong()
                                            .color(p.text_primary),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        egui::RichText::new("MP4, MKV, MOV, MP3, WAV, M4A, FLAC")
                                            .size(13.0)
                                            .color(p.text_muted),
                                    );
                                    ui.add_space(14.0);
                                    if primary_button(ui, p, s.btn_pick_files, !self.is_running)
                                        .clicked()
                                    {
                                        if let Some(files) = pick_media_files() {
                                            self.add_files(files);
                                        }
                                    }
                                });
                            });
                        });
                    return;
                }

                ui.horizontal(|ui| {
                    if secondary_button(ui, p, s.btn_add_files, !self.is_running).clicked() {
                        if let Some(files) = pick_media_files() {
                            self.add_files(files);
                        }
                    }
                    if secondary_button(
                        ui,
                        p,
                        s.btn_clear,
                        !self.is_running && !self.queue.is_empty(),
                    )
                    .clicked()
                    {
                        self.queue.clear();
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if self.is_running {
                            if secondary_button(ui, p, s.btn_stop, true).clicked() {
                                self.cancel_flag.store(true, Ordering::Relaxed);
                            }
                        } else if primary_button(
                            ui,
                            p,
                            s.btn_generate_srt,
                            !self.queue.is_empty() && !self.is_downloading,
                        )
                        .clicked()
                        {
                            self.start_processing(ctx);
                        }

                        if let Some(out_path) = &self.preview_output_path {
                            if secondary_button(ui, p, s.btn_open_folder, true).clicked() {
                                open_in_explorer(out_path);
                            }
                        }
                    });
                });

                if !self.queue.is_empty() {
                    let stroke = if is_hovering {
                        egui::Stroke::new(1.5_f32, p.accent)
                    } else {
                        egui::Stroke::new(1.0_f32, p.border)
                    };
                    egui::Frame::new()
                        .fill(p.bg_surface)
                        .stroke(stroke)
                        .corner_radius(egui::CornerRadius::same(10))
                        .inner_margin(egui::Margin::same(12))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            egui::ScrollArea::vertical()
                                .id_salt("queue_scroll")
                                .max_height(155.0)
                                .show(ui, |ui| {
                                    let mut remove_idx = None;
                                    for (idx, item) in self.queue.iter().enumerate() {
                                        ui.horizontal(|ui| {
                                            let name = item
                                                .path
                                                .file_name()
                                                .map(|n| n.to_string_lossy().to_string())
                                                .unwrap_or_default();
                                            ui.label(
                                                egui::RichText::new(name)
                                                    .strong()
                                                    .color(p.text_primary),
                                            );

                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if !self.is_running
                                                        && ui.small_button("×").clicked()
                                                    {
                                                        remove_idx = Some(idx);
                                                    }
                                                    match &item.status {
                                                        JobStatus::Pending => {
                                                            ui.label(
                                                                egui::RichText::new(s.status_pending)
                                                                    .size(12.5)
                                                                    .color(p.text_muted),
                                                            );
                                                        }
                                                        JobStatus::Running(stage) => {
                                                            ui.add(
                                                                egui::ProgressBar::new(
                                                                    item.progress,
                                                                )
                                                                .desired_width(140.0)
                                                                .fill(p.accent)
                                                                .show_percentage(),
                                                            );
                                                            ui.label(
                                                                egui::RichText::new(stage)
                                                                    .size(12.5)
                                                                    .color(p.accent),
                                                            );
                                                        }
                                                        JobStatus::Done(out) => {
                                                            let out_name = out
                                                                .file_name()
                                                                .map(|n| {
                                                                    n.to_string_lossy().to_string()
                                                                })
                                                                .unwrap_or_default();
                                                            ui.label(
                                                                egui::RichText::new(out_name)
                                                                    .size(12.5)
                                                                    .color(p.green),
                                                            );
                                                            status_dot(ui, p.green);
                                                        }
                                                        JobStatus::Failed(err) => {
                                                            let short_err =
                                                                first_line_summary(err, 56);
                                                            ui.label(
                                                                egui::RichText::new(short_err)
                                                                    .size(12.0)
                                                                    .color(p.red),
                                                            )
                                                            .on_hover_text(err);
                                                            status_dot(ui, p.red);
                                                        }
                                                    }
                                                },
                                            );
                                        });
                                    }
                                    if let Some(i) = remove_idx {
                                        self.queue.remove(i);
                                    }
                                });
                        });
                }

                ui.add_space(4.0);

                let current_cue_count = self
                    .exported_tracks
                    .get(self.selected_track_idx)
                    .map(|t| t.cues.len())
                    .unwrap_or(0);

                ui.horizontal(|ui| {
                    tab_button(
                        ui,
                        p,
                        &mut self.active_tab,
                        BottomTab::PreviewSrt,
                        &format!("{} ({current_cue_count})", s.tab_subtitles),
                    );
                    tab_button(
                        ui,
                        p,
                        &mut self.active_tab,
                        BottomTab::SystemLog,
                        &format!("{} ({})", s.tab_log, self.logs.len()),
                    );

                    if self.active_tab == BottomTab::PreviewSrt && !self.exported_tracks.is_empty()
                    {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if primary_button(ui, p, s.btn_save_srt, true).clicked() {
                                self.save_edited_srt();
                            }
                            if self.exported_tracks.len() > 1 {
                                for idx in (0..self.exported_tracks.len()).rev() {
                                    let active = self.selected_track_idx == idx;
                                    let track = &self.exported_tracks[idx];
                                    let lbl = if track.is_original_only {
                                        s.track_orig_label
                                    } else {
                                        track.label.as_str()
                                    };
                                    let btn = egui::Button::new(
                                        egui::RichText::new(lbl).size(12.0).color(if active {
                                            p.text_primary
                                        } else {
                                            p.text_secondary
                                        }),
                                    )
                                    .fill(if active { p.accent_soft } else { p.bg_elevated })
                                    .stroke(egui::Stroke::new(
                                        1.0_f32,
                                        if active { p.accent } else { p.border },
                                    ))
                                    .corner_radius(egui::CornerRadius::same(6));
                                    if ui.add(btn).clicked() {
                                        self.selected_track_idx = idx;
                                    }
                                }
                            }
                        });
                    }
                });

                card_frame(p).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.set_height(ui.available_height());

                    match self.active_tab {
                        BottomTab::PreviewSrt => {
                            let has_cues = self
                                .exported_tracks
                                .get(self.selected_track_idx)
                                .map(|t| !t.cues.is_empty())
                                .unwrap_or(false);

                            if !has_cues {
                                ui.centered_and_justified(|ui| {
                                    ui.label(
                                        egui::RichText::new(s.empty_subtitles_hint)
                                            .color(p.text_muted),
                                    );
                                });
                            } else if let Some(track) =
                                self.exported_tracks.get_mut(self.selected_track_idx)
                            {
                                egui::ScrollArea::vertical()
                                    .id_salt("srt_preview_scroll")
                                    .auto_shrink([false, false])
                                    .show(ui, |ui| {
                                        for cue in &mut track.cues {
                                            egui::Frame::new()
                                                .fill(p.bg_elevated)
                                                .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
                                                .corner_radius(egui::CornerRadius::same(8))
                                                .inner_margin(egui::Margin::same(10))
                                                .show(ui, |ui| {
                                                    ui.horizontal(|ui| {
                                                        ui.label(
                                                            egui::RichText::new(format!(
                                                                "#{}",
                                                                cue.index
                                                            ))
                                                            .strong()
                                                            .color(p.accent),
                                                        );
                                                        ui.label(
                                                            egui::RichText::new(format!(
                                                                "{} → {}",
                                                                format_srt_timestamp(cue.start_ms),
                                                                format_srt_timestamp(cue.end_ms)
                                                            ))
                                                            .monospace()
                                                            .size(12.0)
                                                            .color(p.text_muted),
                                                        );
                                                    });
                                                    if track.is_original_only {
                                                        ui.add(
                                                            egui::TextEdit::multiline(
                                                                &mut cue.text,
                                                            )
                                                            .desired_rows(2)
                                                            .desired_width(
                                                                ui.available_width(),
                                                            ),
                                                        );
                                                    } else {
                                                        ui.label(
                                                            egui::RichText::new(
                                                                cue.text.replace('\n', " "),
                                                            )
                                                            .size(12.5)
                                                            .color(p.text_secondary),
                                                        );
                                                        if let Some(tr) = &mut cue.translated {
                                                            ui.add(
                                                                egui::TextEdit::multiline(tr)
                                                                    .desired_rows(2)
                                                                    .desired_width(
                                                                        ui.available_width(),
                                                                    ),
                                                            );
                                                        }
                                                    }
                                                });
                                        }
                                    });
                            }
                        }
                        BottomTab::SystemLog => {
                            egui::ScrollArea::vertical()
                                .id_salt("log_scroll")
                                .stick_to_bottom(true)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    for line in &self.logs {
                                        ui.label(
                                            egui::RichText::new(line)
                                                .monospace()
                                                .size(12.0)
                                                .color(p.text_secondary),
                                        );
                                    }
                                });
                        }
                    }
                });
            });
    }

    fn render_settings_page(&mut self, ctx: &egui::Context, p: &ThemePalette) {
        let ui_lang = self.config.ui_lang;
        let s = tr(ui_lang);

        // Left-rail navigation matching the clean list style
        egui::SidePanel::left("settings_rail")
            .resizable(false)
            .exact_width(236.0)
            .frame(
                egui::Frame::new()
                    .fill(p.bg_canvas)
                    .inner_margin(egui::Margin::same(16))
                    .stroke(egui::Stroke::new(1.0_f32, p.border_subtle)),
            )
            .show(ctx, |ui| {
                ui.label(
                    egui::RichText::new(s.settings_title)
                        .size(24.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(6.0);

                // Rounded search box
                egui::Frame::new()
                    .fill(p.bg_elevated)
                    .stroke(egui::Stroke::new(1.0_f32, p.border))
                    .corner_radius(egui::CornerRadius::same(18))
                    .inner_margin(egui::Margin::symmetric(12, 6))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::TextEdit::singleline(&mut self.settings_search)
                                .frame(false)
                                .desired_width(ui.available_width())
                                .hint_text(s.settings_search_hint),
                        );
                    });

                ui.add_space(10.0);

                let q = self.settings_search.trim().to_lowercase();
                let mut visible_tabs = Vec::new();
                for tab in SettingsTab::ALL {
                    let hay = format!("{} {}", tab.label(s).to_lowercase(), tab.keywords());
                    if q.is_empty() || hay.contains(&q) {
                        visible_tabs.push(tab);
                    }
                }

                if !visible_tabs.is_empty() && !visible_tabs.contains(&self.settings_tab) {
                    self.settings_tab = visible_tabs[0];
                }

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 4.0;
                    for tab in visible_tabs {
                        let active = self.settings_tab == tab;
                        let fill = if active { p.bg_elevated } else { egui::Color32::TRANSPARENT };
                        let text_color = if active { p.text_primary } else { p.text_secondary };

                        let resp = egui::Frame::new()
                            .fill(fill)
                            .corner_radius(egui::CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(14, 9))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                let txt = egui::RichText::new(tab.label(s))
                                    .size(14.0)
                                    .color(text_color);
                                ui.label(if active { txt.strong() } else { txt });
                            })
                            .response
                            .interact(egui::Sense::click());

                        if resp.clicked() {
                            self.settings_tab = tab;
                        }
                    }
                });
            });

        // Right Settings Content Area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(p.bg_canvas)
                    .inner_margin(egui::Margin::same(24)),
            )
            .show(ctx, |ui| {
                self.render_toast(ui, p);

                let busy = self.is_downloading || self.is_running;
                let mut changed = false;
                let mut pending_download: Option<DownloadTarget> = None;

                ui.label(
                    egui::RichText::new(self.settings_tab.label(s))
                        .size(20.0)
                        .strong()
                        .color(p.text_primary),
                );
                ui.add_space(8.0);

                egui::ScrollArea::vertical()
                    .id_salt("settings_content_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| match self.settings_tab {
                        SettingsTab::Hardware => {
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_detected_hw);
                                ui.add_space(4.0);
                                ui.label(format!(
                                    "CPU: {} ({} {})",
                                    self.env.hardware.cpu_name,
                                    self.env.hardware.cpu_cores,
                                    s.threads_unit
                                ));
                                ui.label(format!("GPU: {}", self.env.hardware.gpu_summary()));
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{}: Whisper ({}) · Hy-MT2 ({})",
                                        s.backend_applied,
                                        self.env
                                            .hardware
                                            .whisper_backend_label(self.config.compute_mode),
                                        self.env
                                            .hardware
                                            .llama_backend_label(self.config.compute_mode),
                                    ))
                                    .size(12.5)
                                    .color(p.text_secondary),
                                );
                            });

                            ui.add_space(10.0);

                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_compute_mode);
                                ui.add_space(4.0);

                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(10.0, 10.0);
                                    for mode in ComputeMode::ALL {
                                        let selected = self.config.compute_mode == mode;
                                        let resp = egui::Frame::new()
                                            .fill(if selected {
                                                p.accent_soft
                                            } else {
                                                p.bg_elevated
                                            })
                                            .stroke(egui::Stroke::new(
                                                if selected { 1.5_f32 } else { 1.0_f32 },
                                                if selected { p.accent } else { p.border },
                                            ))
                                            .corner_radius(egui::CornerRadius::same(10))
                                            .inner_margin(egui::Margin::symmetric(14, 10))
                                            .show(ui, |ui| {
                                                ui.set_min_width(150.0);
                                                ui.label(
                                                    egui::RichText::new(i18n::compute_mode_title(
                                                        ui_lang, mode,
                                                    ))
                                                    .strong()
                                                    .color(p.text_primary),
                                                );
                                                ui.label(
                                                    egui::RichText::new(
                                                        i18n::compute_mode_subtitle(ui_lang, mode),
                                                    )
                                                    .size(12.0)
                                                    .color(p.text_secondary),
                                                );
                                            })
                                            .response
                                            .interact(egui::Sense::click());

                                        if resp.clicked() && !selected {
                                            self.config.compute_mode = mode;
                                            changed = true;
                                        }
                                    }
                                });
                            });

                            ui.add_space(10.0);

                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_resources);
                                ui.add_space(4.0);
                                let max_t = AppConfig::max_cpu_threads();
                                let active_threads = self.config.resolved_cpu_threads();
                                if ui
                                    .add(
                                        egui::Slider::new(&mut self.config.cpu_threads, 0..=max_t)
                                            .text(format!(
                                                "{} ({}: {active_threads})",
                                                s.slider_cpu_threads_prefix,
                                                s.slider_cpu_threads_using
                                            )),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                if ui
                                    .add(
                                        egui::Slider::new(&mut self.config.hy_mt_gpu_layers, 0..=32)
                                            .text(s.slider_gpu_layers_hybrid),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                        }

                        SettingsTab::Appearance => {
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_theme_mode);
                                ui.add_space(4.0);

                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(12.0, 12.0);
                                    for theme in AppTheme::ALL {
                                        let selected = self.config.theme == theme;
                                        let preview = ThemePalette::for_theme(theme);

                                        let resp = egui::Frame::new()
                                            .fill(if selected {
                                                p.accent_soft
                                            } else {
                                                p.bg_elevated
                                            })
                                            .stroke(egui::Stroke::new(
                                                if selected { 1.5_f32 } else { 1.0_f32 },
                                                if selected { p.accent } else { p.border },
                                            ))
                                            .corner_radius(egui::CornerRadius::same(10))
                                            .inner_margin(egui::Margin::same(14))
                                            .show(ui, |ui| {
                                                ui.set_min_width(170.0);
                                                ui.horizontal(|ui| {
                                                    // 3-swatch preview strip
                                                    for c in [
                                                        preview.bg_canvas,
                                                        preview.bg_surface,
                                                        preview.accent,
                                                    ] {
                                                        let (rect, _) = ui.allocate_exact_size(
                                                            egui::vec2(16.0, 16.0),
                                                            egui::Sense::hover(),
                                                        );
                                                        ui.painter().circle_filled(
                                                            rect.center(),
                                                            7.0,
                                                            c,
                                                        );
                                                        ui.painter().circle_stroke(
                                                            rect.center(),
                                                            7.0,
                                                            egui::Stroke::new(
                                                                1.0_f32,
                                                                p.border,
                                                            ),
                                                        );
                                                    }
                                                });
                                                ui.add_space(6.0);
                                                ui.label(
                                                    egui::RichText::new(theme.title())
                                                        .size(14.5)
                                                        .strong()
                                                        .color(p.text_primary),
                                                );
                                                ui.label(
                                                    egui::RichText::new(i18n::theme_subtitle(
                                                        ui_lang, theme,
                                                    ))
                                                    .size(12.0)
                                                    .color(p.text_secondary),
                                                );
                                            })
                                            .response
                                            .interact(egui::Sense::click());

                                        if resp.clicked() && !selected {
                                            self.config.theme = theme;
                                            apply_modern_theme(ctx, theme);
                                            changed = true;
                                        }
                                    }
                                });
                            });

                            ui.add_space(10.0);

                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_app_language);
                                ui.add_space(6.0);

                                ui.horizontal_wrapped(|ui| {
                                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                                    for lang in UiLang::ALL {
                                        let selected = self.config.ui_lang == lang;
                                        let btn = egui::Button::new(
                                            egui::RichText::new(lang.native_name())
                                                .size(13.5)
                                                .color(if selected {
                                                    p.text_primary
                                                } else {
                                                    p.text_secondary
                                                }),
                                        )
                                        .fill(if selected {
                                            p.accent_soft
                                        } else {
                                            p.bg_elevated
                                        })
                                        .stroke(egui::Stroke::new(
                                            if selected { 1.5_f32 } else { 1.0_f32 },
                                            if selected { p.accent } else { p.border },
                                        ))
                                        .corner_radius(egui::CornerRadius::same(8))
                                        .min_size(egui::vec2(124.0, 34.0));

                                        if ui.add(btn).clicked() && !selected {
                                            self.config.ui_lang = lang;
                                            changed = true;
                                        }
                                    }
                                });
                            });
                        }

                        SettingsTab::SpeechToText => {
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    section_label(ui, p, s.sec_whisper_engine);
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if primary_button(
                                                ui,
                                                p,
                                                s.btn_download_default,
                                                !busy,
                                            )
                                            .clicked()
                                            {
                                                pending_download =
                                                    Some(DownloadTarget::DefaultBundle(
                                                        self.config.selected_model,
                                                        self.config
                                                            .translation_provider
                                                            .local_hy_mt_model(),
                                                    ));
                                            }
                                        },
                                    );
                                });
                                ui.add_space(4.0);

                                let w_sub = format!(
                                    "whisper-cli.exe · {}",
                                    self.env
                                        .hardware
                                        .whisper_backend_label(self.config.compute_mode)
                                );
                                match component_row(
                                    ui,
                                    p,
                                    "Whisper Engine",
                                    &w_sub,
                                    s.desc_whisper_engine,
                                    self.env.whisper_cli_ready,
                                    !busy,
                                    s.status_installed,
                                    s.btn_download,
                                    s.btn_delete,
                                    false,
                                ) {
                                    RowAction::Download => {
                                        pending_download = Some(DownloadTarget::WhisperEngine);
                                    }
                                    RowAction::Delete => {
                                        if let Err(e) = delete_whisper_engine() {
                                            self.status_banner = Some((
                                                format!("{} {e}", s.err_delete_prefix),
                                                true,
                                            ));
                                        } else {
                                            self.env = detect_env_status();
                                        }
                                    }
                                    RowAction::None => {}
                                }

                                match component_row(
                                    ui,
                                    p,
                                    "Silero VAD",
                                    "ggml-silero-v5.1.2.bin · 885 KB",
                                    s.desc_silero_vad,
                                    self.env.vad_model_ready,
                                    !busy,
                                    s.status_installed,
                                    s.btn_download,
                                    s.btn_delete,
                                    false,
                                ) {
                                    RowAction::Download => {
                                        pending_download = Some(DownloadTarget::SileroVad);
                                    }
                                    RowAction::Delete => {
                                        if let Err(e) = delete_silero_vad() {
                                            self.status_banner = Some((
                                                format!("{} {e}", s.err_delete_prefix),
                                                true,
                                            ));
                                        } else {
                                            self.env = detect_env_status();
                                        }
                                    }
                                    RowAction::None => {}
                                }

                                for model in WhisperModel::ALL {
                                    let installed = self.env.is_model_downloaded(model);
                                    match component_row(
                                        ui,
                                        p,
                                        model.title(),
                                        i18n::whisper_model_subtitle(ui_lang, model),
                                        i18n::whisper_model_desc(ui_lang, model),
                                        installed,
                                        !busy,
                                        s.status_downloaded,
                                        s.btn_download,
                                        s.btn_delete,
                                        true,
                                    ) {
                                        RowAction::Download => {
                                            pending_download =
                                                Some(DownloadTarget::WhisperModel(model));
                                        }
                                        RowAction::Delete => {
                                            if let Err(e) = delete_whisper_model(model) {
                                                self.status_banner = Some((
                                                    format!("{} {e}", s.err_delete_prefix),
                                                    true,
                                                ));
                                            } else {
                                                self.env = detect_env_status();
                                            }
                                        }
                                        RowAction::None => {}
                                    }
                                }
                            });

                            ui.add_space(10.0);

                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_stt_align);
                                ui.horizontal_wrapped(|ui| {
                                    if ui
                                        .checkbox(&mut self.config.use_vad, "Silero VAD")
                                        .changed()
                                    {
                                        changed = true;
                                    }
                                    if ui.checkbox(&mut self.config.use_dtw, "DTW Sync").changed()
                                    {
                                        changed = true;
                                    }
                                });
                                if ui
                                    .add(
                                        egui::Slider::new(&mut self.config.beam_size, 1..=8)
                                            .text("Beam size"),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                        }

                        SettingsTab::Translation => {
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_hymt_engine);
                                ui.add_space(4.0);

                                let l_sub = format!(
                                    "llama-server.exe · {}",
                                    self.env
                                        .hardware
                                        .llama_backend_label(self.config.compute_mode)
                                );
                                match component_row(
                                    ui,
                                    p,
                                    "Llama.cpp Engine",
                                    &l_sub,
                                    s.desc_llama_engine,
                                    self.env.llama_server_ready,
                                    !busy,
                                    s.status_installed,
                                    s.btn_download,
                                    s.btn_delete,
                                    false,
                                ) {
                                    RowAction::Download => {
                                        pending_download = Some(DownloadTarget::LlamaEngine);
                                    }
                                    RowAction::Delete => {
                                        if let Err(e) = delete_llama_engine() {
                                            self.status_banner = Some((
                                                format!("{} {e}", s.err_delete_prefix),
                                                true,
                                            ));
                                        } else {
                                            self.env = detect_env_status();
                                        }
                                    }
                                    RowAction::None => {}
                                }

                                for model in HyMtModel::ALL {
                                    let installed = self.env.is_hy_mt_downloaded(model);
                                    match component_row(
                                        ui,
                                        p,
                                        model.title(),
                                        i18n::hymt_model_subtitle(ui_lang, model),
                                        i18n::hymt_model_desc(ui_lang, model),
                                        installed,
                                        !busy,
                                        s.status_downloaded,
                                        s.btn_download,
                                        s.btn_delete,
                                        true,
                                    ) {
                                        RowAction::Download => {
                                            pending_download =
                                                Some(DownloadTarget::HyMtModel(model));
                                        }
                                        RowAction::Delete => {
                                            if let Err(e) = delete_hy_mt_model(model) {
                                                self.status_banner = Some((
                                                    format!("{} {e}", s.err_delete_prefix),
                                                    true,
                                                ));
                                            } else {
                                                self.env = detect_env_status();
                                            }
                                        }
                                        RowAction::None => {}
                                    }
                                }
                            });

                            ui.add_space(10.0);

                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_translation_cfg);
                                ui.horizontal(|ui| {
                                    ui.label(s.label_default_translator);
                                    egui::ComboBox::from_id_salt("settings_tr")
                                        .width(240.0)
                                        .selected_text(i18n::provider_label(
                                            ui_lang,
                                            self.config.translation_provider,
                                        ))
                                        .show_ui(ui, |ui| {
                                            for prov in TranslationProvider::ALL {
                                                if ui
                                                    .selectable_value(
                                                        &mut self.config.translation_provider,
                                                        prov,
                                                        i18n::provider_label(ui_lang, prov),
                                                    )
                                                    .changed()
                                                {
                                                    changed = true;
                                                }
                                            }
                                        });
                                });
                                if ui
                                    .add(
                                        egui::Slider::new(
                                            &mut self.config.hy_mt_gpu_layers,
                                            0..=32,
                                        )
                                        .text(s.slider_gpu_layers_auto),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });
                        }

                        SettingsTab::Subtitles => {
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_srt_format);
                                if ui
                                    .checkbox(
                                        &mut self.config.bilingual_srt,
                                        s.chk_bilingual_srt,
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                if ui
                                    .add(
                                        egui::Slider::new(
                                            &mut self.config.max_chars_per_line,
                                            28..=65,
                                        )
                                        .text(s.slider_max_chars),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                                if ui
                                    .add(
                                        egui::Slider::new(
                                            &mut self.config.max_segment_secs,
                                            3.0..=10.0,
                                        )
                                        .step_by(0.5)
                                        .text(s.slider_max_secs),
                                    )
                                    .changed()
                                {
                                    changed = true;
                                }
                            });

                            ui.add_space(10.0);

                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                section_label(ui, p, s.sec_output_dir);
                                ui.horizontal(|ui| {
                                    let out_txt = self
                                        .config
                                        .custom_output_dir
                                        .as_ref()
                                        .map(|d| d.display().to_string())
                                        .unwrap_or_else(|| s.output_same_as_input.to_string());
                                    ui.label(
                                        egui::RichText::new(out_txt).color(p.text_secondary),
                                    );

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if secondary_button(ui, p, s.btn_open_assets, true)
                                                .clicked()
                                            {
                                                open_folder(&assets_dir());
                                            }
                                            if self.config.custom_output_dir.is_some()
                                                && secondary_button(ui, p, s.btn_default, true)
                                                    .clicked()
                                            {
                                                self.config.custom_output_dir = None;
                                                changed = true;
                                            }
                                            if secondary_button(ui, p, s.btn_choose, true).clicked()
                                            {
                                                if let Some(dir) =
                                                    rfd::FileDialog::new().pick_folder()
                                                {
                                                    self.config.custom_output_dir = Some(dir);
                                                    changed = true;
                                                }
                                            }
                                        },
                                    );
                                });
                            });
                        }

                        SettingsTab::About => {
                            card_frame(p).show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new("WhisperVie v0.1.0")
                                        .size(16.0)
                                        .strong()
                                        .color(p.text_primary),
                                );
                                ui.label(
                                    egui::RichText::new(s.about_desc).color(p.text_secondary),
                                );
                                ui.add_space(6.0);
                                ui.label(format!(
                                    "CPU: {} ({} {})",
                                    self.env.hardware.cpu_name,
                                    self.env.hardware.cpu_cores,
                                    s.threads_unit
                                ));
                                ui.label(format!("GPU: {}", self.env.hardware.gpu_summary()));
                                ui.label(format!(
                                    "FFmpeg: {}",
                                    self.env
                                        .ffmpeg_path
                                        .as_ref()
                                        .map(|d| d.display().to_string())
                                        .unwrap_or_else(|| s.not_found.to_string())
                                ));
                                ui.label(format!(
                                    "{}: {}",
                                    s.label_app_dir,
                                    app_root_dir().display()
                                ));
                                ui.add_space(8.0);
                                if secondary_button(ui, p, s.btn_reset_defaults, !busy).clicked()
                                {
                                    self.config = AppConfig::default();
                                    apply_modern_theme(ctx, self.config.theme);
                                    changed = true;
                                    self.status_banner =
                                        Some((s.msg_reset_done.to_string(), false));
                                }
                            });
                        }
                    });

                if changed {
                    self.save_config();
                }
                if let Some(target) = pending_download {
                    self.start_download(ctx, target);
                }
            });
    }

    fn render_toast(&mut self, ui: &mut egui::Ui, p: &ThemePalette) {
        if let Some((msg, is_err)) = self.status_banner.clone() {
            let dot_color = if is_err { p.red } else { p.green };
            let mut close_toast = false;
            egui::Frame::new()
                .fill(p.bg_surface)
                .stroke(egui::Stroke::new(1.0_f32, dot_color.linear_multiply(0.5)))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::symmetric(12, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        status_dot(ui, dot_color);
                        ui.label(egui::RichText::new(&msg).size(13.0).color(p.text_primary));
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),
                            |ui| {
                                if ui.small_button("×").clicked() {
                                    close_toast = true;
                                }
                            },
                        );
                    });
                });
            if close_toast {
                self.status_banner = None;
            }
            ui.add_space(6.0);
        }
    }
}

impl eframe::App for WhisperVieApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_async_events();

        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if !dropped.is_empty() && !self.is_running {
            let paths: Vec<PathBuf> = dropped.into_iter().filter_map(|f| f.path).collect();
            self.add_files(paths);
            self.page = AppPage::Home;
        }

        let palette = ThemePalette::for_theme(self.config.theme);
        self.render_header(ctx, &palette);

        match self.page {
            AppPage::Home => self.render_home_page(ctx, &palette),
            AppPage::Settings => self.render_settings_page(ctx, &palette),
        }
    }
}

enum RowAction {
    None,
    Download,
    Delete,
}

#[allow(clippy::too_many_arguments)]
fn component_row(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    title: &str,
    sub: &str,
    description: &str,
    installed: bool,
    enabled: bool,
    installed_label: &str,
    download_label: &str,
    delete_label: &str,
    primary_download: bool,
) -> RowAction {
    let mut action = RowAction::None;
    egui::Frame::new()
        .fill(p.bg_elevated)
        .stroke(egui::Stroke::new(1.0_f32, p.border_subtle))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.horizontal(|ui| {
                        status_dot(ui, if installed { p.green } else { p.amber });
                        ui.label(egui::RichText::new(title).strong().color(p.text_primary));
                        ui.label(egui::RichText::new(sub).size(12.0).color(p.text_muted));
                    });
                    ui.label(
                        egui::RichText::new(description)
                            .size(12.0)
                            .color(p.text_secondary),
                    );
                });

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if installed {
                        if secondary_button(ui, p, delete_label, enabled).clicked() {
                            action = RowAction::Delete;
                        }
                        ui.label(
                            egui::RichText::new(installed_label)
                                .size(12.5)
                                .color(p.green),
                        );
                    } else if primary_download {
                        if primary_button(ui, p, download_label, enabled).clicked() {
                            action = RowAction::Download;
                        }
                    } else if secondary_button(ui, p, download_label, enabled).clicked() {
                        action = RowAction::Download;
                    }
                });
            });
        });
    action
}

fn section_label(ui: &mut egui::Ui, p: &ThemePalette, text: &str) {
    ui.label(
        egui::RichText::new(text)
            .size(11.0)
            .strong()
            .color(p.text_muted),
    );
}

fn tab_button(
    ui: &mut egui::Ui,
    p: &ThemePalette,
    current: &mut BottomTab,
    target: BottomTab,
    label: &str,
) {
    let active = *current == target;
    let btn = egui::Button::new(egui::RichText::new(label).color(if active {
        p.text_primary
    } else {
        p.text_secondary
    }))
    .fill(if active { p.bg_elevated } else { p.bg_canvas })
    .stroke(egui::Stroke::new(
        1.0_f32,
        if active { p.accent } else { p.border_subtle },
    ))
    .corner_radius(egui::CornerRadius::same(8));
    if ui.add(btn).clicked() {
        *current = target;
    }
}

fn first_line_summary(text: &str, max_chars: usize) -> String {
    let first = text.lines().next().unwrap_or(text).trim();
    if first.chars().count() <= max_chars {
        first.to_string()
    } else {
        let cut: String = first.chars().take(max_chars).collect();
        format!("{cut}...")
    }
}

fn pick_media_files() -> Option<Vec<PathBuf>> {
    rfd::FileDialog::new()
        .add_filter(
            "Video & Audio",
            &[
                "mp4", "mkv", "mov", "avi", "webm", "mp3", "wav", "m4a", "flac", "aac", "ogg",
            ],
        )
        .pick_files()
}

fn open_in_explorer(file_path: &Path) {
    #[cfg(windows)]
    {
        let _ = Command::new("explorer")
            .arg(format!("/select,{}", file_path.display()))
            .spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = file_path;
    }
}

fn open_folder(dir_path: &Path) {
    let _ = std::fs::create_dir_all(dir_path);
    #[cfg(windows)]
    {
        let _ = Command::new("explorer").arg(dir_path).spawn();
    }
    #[cfg(not(windows))]
    {
        let _ = dir_path;
    }
}
