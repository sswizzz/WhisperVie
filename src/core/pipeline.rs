use crate::core::config::{AppConfig, ComputeMode, TranslationProvider};
use crate::core::downloader::HardwareInfo;
use crate::core::ffmpeg::extract_wav_16k;
use crate::core::srt::{
    parse_whisper_json_to_cues, render_srt, write_srt_file, SegmentConfig, SrtCue, SrtOutputMode,
};
use crate::core::translator::translate_cues_multi;
use crate::core::whisper::{run_whisper, WhisperParams};
use anyhow::{anyhow, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc::{unbounded_channel, UnboundedSender};

#[derive(Debug, Clone)]
pub struct ExportedTrack {
    pub label: String,
    pub output_path: PathBuf,
    pub cues: Vec<SrtCue>,
    pub is_original_only: bool,
}

#[derive(Debug, Clone)]
pub enum PipelineEvent {
    FileStarted {
        index: usize,
        name: String,
    },
    StageChanged {
        index: usize,
        stage: String,
    },
    Progress {
        index: usize,
        fraction: f32,
    },
    Log(String),
    CuesReady {
        primary_output_path: PathBuf,
        exports: Vec<ExportedTrack>,
    },
    FileFinished {
        index: usize,
        output_path: PathBuf,
    },
    FileFailed {
        index: usize,
        error: String,
    },
    AllDone {
        cancelled: bool,
        succeeded: usize,
        failed: usize,
    },
}

pub async fn run_batch_pipeline(
    files: Vec<(usize, PathBuf)>,
    config: AppConfig,
    hardware: HardwareInfo,
    ffmpeg_path: PathBuf,
    event_tx: UnboundedSender<PipelineEvent>,
    cancel: Arc<AtomicBool>,
) {
    let mut cancelled = false;
    let mut succeeded = 0usize;
    let mut failed = 0usize;

    for (index, input_path) in files {
        if cancel.load(Ordering::Relaxed) {
            cancelled = true;
            break;
        }

        let name = input_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| input_path.display().to_string());

        let _ = event_tx.send(PipelineEvent::FileStarted {
            index,
            name: name.clone(),
        });

        match process_single_file(
            index,
            &input_path,
            &config,
            &hardware,
            &ffmpeg_path,
            &event_tx,
            &cancel,
        )
        .await
        {
            Ok(out_path) => {
                succeeded += 1;
                let _ = event_tx.send(PipelineEvent::FileFinished {
                    index,
                    output_path: out_path,
                });
            }
            Err(err) => {
                failed += 1;
                let msg = format!("{err:#}");
                let _ = event_tx.send(PipelineEvent::Log(format!("[LỖI] {name}: {msg}")));
                let _ = event_tx.send(PipelineEvent::FileFailed { index, error: msg });
                if cancel.load(Ordering::Relaxed) {
                    cancelled = true;
                    break;
                }
            }
        }
    }

    let _ = event_tx.send(PipelineEvent::AllDone {
        cancelled,
        succeeded,
        failed,
    });
}

async fn process_single_file(
    index: usize,
    input_path: &Path,
    config: &AppConfig,
    hardware: &HardwareInfo,
    ffmpeg_path: &Path,
    event_tx: &UnboundedSender<PipelineEvent>,
    cancel: &Arc<AtomicBool>,
) -> Result<PathBuf> {
    if !input_path.is_file() {
        return Err(anyhow!("Không tìm thấy file: {}", input_path.display()));
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let temp_dir = crate::core::config::temp_dir();
    std::fs::create_dir_all(&temp_dir)?;
    let wav_path = temp_dir.join(format!("whispervie_{stamp}_{index}.wav"));
    let json_prefix = temp_dir.join(format!("whispervie_{stamp}_{index}_out"));
    let json_path_expected = PathBuf::from(format!("{}.json", json_prefix.display()));

    let res = process_inner(
        index,
        input_path,
        &wav_path,
        &json_prefix,
        config,
        hardware,
        ffmpeg_path,
        event_tx,
        cancel,
    )
    .await;

    // Clean up temp files regardless of outcome.
    let _ = tokio::fs::remove_file(&wav_path).await;
    let _ = tokio::fs::remove_file(&json_path_expected).await;

    res
}

#[allow(clippy::too_many_arguments)]
async fn process_inner(
    index: usize,
    input_path: &Path,
    wav_path: &Path,
    json_prefix: &Path,
    config: &AppConfig,
    hardware: &HardwareInfo,
    ffmpeg_path: &Path,
    event_tx: &UnboundedSender<PipelineEvent>,
    cancel: &Arc<AtomicBool>,
) -> Result<PathBuf> {
    let (log_tx, mut log_rx) = unbounded_channel::<String>();
    let ev_log = event_tx.clone();
    let log_forward = tokio::spawn(async move {
        while let Some(line) = log_rx.recv().await {
            let _ = ev_log.send(PipelineEvent::Log(line));
        }
    });

    // 1. FFmpeg extraction
    let _ = event_tx.send(PipelineEvent::StageChanged {
        index,
        stage: "1/4 Đang tách âm thanh (FFmpeg)...".to_string(),
    });
    let _ = event_tx.send(PipelineEvent::Progress {
        index,
        fraction: 0.05,
    });

    extract_wav_16k(ffmpeg_path, input_path, wav_path, &log_tx, cancel).await?;
    let _ = event_tx.send(PipelineEvent::Progress {
        index,
        fraction: 0.12,
    });

    // 2. Whisper CUDA + VAD + DTW
    let _ = event_tx.send(PipelineEvent::StageChanged {
        index,
        stage: format!("2/4 Đang nhận diện giọng nói ({})...", config.selected_model.short_name()),
    });

    let (w_prog_tx, mut w_prog_rx) = unbounded_channel::<f32>();
    let ev_prog = event_tx.clone();
    let prog_forward = tokio::spawn(async move {
        while let Some(p) = w_prog_rx.recv().await {
            let scaled = 0.12 + p * 0.60;
            let _ = ev_prog.send(PipelineEvent::Progress {
                index,
                fraction: scaled,
            });
        }
    });

    let whisper_use_gpu = config.compute_mode != ComputeMode::CpuOnly && hardware.has_nvidia();
    let params = WhisperParams {
        wav_path: wav_path.to_path_buf(),
        output_prefix: json_prefix.to_path_buf(),
        model: config.selected_model,
        language: config.source_language,
        use_vad: config.use_vad,
        use_dtw: config.use_dtw,
        beam_size: config.beam_size,
        use_gpu: whisper_use_gpu,
        threads: config.resolved_cpu_threads(),
    };

    let json_path = run_whisper(&params, &log_tx, &w_prog_tx, cancel).await?;
    drop(w_prog_tx);
    let _ = prog_forward.await;

    // 3. Smart DTW Segmenter
    let _ = event_tx.send(PipelineEvent::StageChanged {
        index,
        stage: "3/4 Đang căn chỉnh mốc thời gian (DTW Segmenter)...".to_string(),
    });
    let json_str = tokio::fs::read_to_string(&json_path).await?;
    let seg_cfg = SegmentConfig {
        max_chars_per_line: config.max_chars_per_line,
        max_lines: config.max_lines,
        max_segment_secs: config.max_segment_secs,
        pause_split_ms: 350,
    };
    let cues = parse_whisper_json_to_cues(&json_str, &seg_cfg)?;
    let _ = log_tx.send(format!(
        "[Segmenter] Đã tạo {} dòng phụ đề khớp thời gian.",
        cues.len()
    ));

    if cues.is_empty() {
        drop(log_tx);
        let _ = log_forward.await;
        return Err(anyhow!("Không phát hiện được lời thoại nào trong file."));
    }

    let out_dir = config.custom_output_dir.as_deref();
    if let Some(dir) = out_dir {
        std::fs::create_dir_all(dir)?;
    }

    // Always export original .orig.srt from speech-to-text with full timeline.
    let orig_path = build_output_path(input_path, out_dir, "orig.srt");
    let orig_content = render_srt(&cues, SrtOutputMode::OriginalOnly, config.max_chars_per_line);
    write_srt_file(&orig_path, &orig_content)?;
    let _ = log_tx.send(format!("[SRT] Đã lưu bản gốc: {}", orig_path.display()));

    if config.translation_provider == TranslationProvider::None || config.target_languages.is_empty()
    {
        let _ = event_tx.send(PipelineEvent::Progress {
            index,
            fraction: 1.0,
        });
        let _ = event_tx.send(PipelineEvent::CuesReady {
            primary_output_path: orig_path.clone(),
            exports: vec![ExportedTrack {
                label: "Gốc".to_string(),
                output_path: orig_path.clone(),
                cues,
                is_original_only: true,
            }],
        });
        drop(log_tx);
        let _ = log_forward.await;
        return Ok(orig_path);
    }

    // 4. Multi-language translation
    let _ = event_tx.send(PipelineEvent::StageChanged {
        index,
        stage: format!("4/4 Đang dịch sang {} ngôn ngữ...", config.target_languages.len()),
    });

    let (t_prog_tx, mut t_prog_rx) = unbounded_channel::<f32>();
    let ev_tprog = event_tx.clone();
    let t_prog_forward = tokio::spawn(async move {
        while let Some(p) = t_prog_rx.recv().await {
            let scaled = 0.74 + p * 0.23;
            let _ = ev_tprog.send(PipelineEvent::Progress {
                index,
                fraction: scaled,
            });
        }
    });

    let translated_batches = translate_cues_multi(
        &cues,
        &config.target_languages,
        config,
        hardware,
        &t_prog_tx,
        &log_tx,
        cancel,
    )
    .await?;
    drop(t_prog_tx);
    let _ = t_prog_forward.await;

    let mut exports = Vec::with_capacity(translated_batches.len() + 1);
    let mut primary_path = orig_path.clone();

    for (idx_lang, (lang, lines)) in translated_batches.into_iter().enumerate() {
        let mut lang_cues = cues.clone();
        for (cue, tr) in lang_cues.iter_mut().zip(lines.into_iter()) {
            cue.translated = Some(tr);
        }

        let tr_path = build_output_path(input_path, out_dir, &format!("{}.srt", lang.code()));
        let tr_content =
            render_srt(&lang_cues, SrtOutputMode::TranslatedOnly, config.max_chars_per_line);
        write_srt_file(&tr_path, &tr_content)?;
        let _ = log_tx.send(format!(
            "[SRT] Đã lưu bản dịch ({}): {}",
            lang.label(),
            tr_path.display()
        ));

        if config.bilingual_srt {
            let bi_path =
                build_output_path(input_path, out_dir, &format!("{}-bi.srt", lang.code()));
            let bi_content =
                render_srt(&lang_cues, SrtOutputMode::Bilingual, config.max_chars_per_line);
            write_srt_file(&bi_path, &bi_content)?;
            let _ = log_tx.send(format!("[SRT] Đã lưu song ngữ: {}", bi_path.display()));
        }

        if idx_lang == 0 {
            primary_path = tr_path.clone();
        }
        exports.push(ExportedTrack {
            label: lang.short_code().to_string(),
            output_path: tr_path,
            cues: lang_cues,
            is_original_only: false,
        });
    }

    exports.push(ExportedTrack {
        label: "Gốc".to_string(),
        output_path: orig_path,
        cues,
        is_original_only: true,
    });

    let _ = event_tx.send(PipelineEvent::Progress {
        index,
        fraction: 1.0,
    });
    let _ = event_tx.send(PipelineEvent::CuesReady {
        primary_output_path: primary_path.clone(),
        exports,
    });

    drop(log_tx);
    let _ = log_forward.await;
    Ok(primary_path)
}

fn build_output_path(input_path: &Path, custom_dir: Option<&Path>, suffix: &str) -> PathBuf {
    let parent = custom_dir
        .or_else(|| input_path.parent())
        .unwrap_or_else(|| Path::new("."));
    let stem = input_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "subtitle".to_string());
    parent.join(format!("{stem}.{suffix}"))
}
