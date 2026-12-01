use crate::core::config::{AppConfig, HyMtModel, TargetLanguage, TranslationProvider};
use crate::core::downloader::HardwareInfo;
use crate::core::llama::translate_cues_with_local_hymt_multi;
use crate::core::srt::SrtCue;
use anyhow::Result;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

pub async fn translate_cues_multi(
    cues: &[SrtCue],
    target_langs: &[TargetLanguage],
    config: &AppConfig,
    hardware: &HardwareInfo,
    progress_tx: &UnboundedSender<f32>,
    log_tx: &UnboundedSender<String>,
    cancel: &Arc<AtomicBool>,
) -> Result<Vec<(TargetLanguage, Vec<String>)>> {
    if cues.is_empty()
        || target_langs.is_empty()
        || config.translation_provider == TranslationProvider::None
    {
        return Ok(Vec::new());
    }

    let model = match config.translation_provider {
        TranslationProvider::HyMt2_1_8B => HyMtModel::HyMt2_1_8B,
        TranslationProvider::HyMt2_7B => HyMtModel::HyMt2_7B,
        TranslationProvider::None => return Ok(Vec::new()),
    };

    translate_cues_with_local_hymt_multi(
        cues,
        target_langs,
        model,
        config.compute_mode,
        hardware,
        config.resolved_cpu_threads(),
        config.hy_mt_gpu_layers,
        progress_tx,
        log_tx,
        cancel,
    )
    .await
}
