use crate::core::config::{
    model_path, silero_vad_path, whisper_bin_dir, whisper_cli_path, SourceLanguage, WhisperModel,
};
use anyhow::{anyhow, Context, Result};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt};
use tokio::process::Command;
use tokio::sync::mpsc::UnboundedSender;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone)]
pub struct WhisperParams {
    pub wav_path: PathBuf,
    pub output_prefix: PathBuf,
    pub model: WhisperModel,
    pub language: SourceLanguage,
    pub use_vad: bool,
    pub use_dtw: bool,
    pub beam_size: u8,
    pub use_gpu: bool,
    pub threads: usize,
}

pub async fn run_whisper(
    params: &WhisperParams,
    log_tx: &UnboundedSender<String>,
    progress_tx: &UnboundedSender<f32>,
    cancel: &Arc<AtomicBool>,
) -> Result<PathBuf> {
    let exe = whisper_cli_path();
    if !exe.is_file() {
        return Err(anyhow!(
            "Chưa có whisper-cli.exe. Hãy bấm 'Tải Engine & Model' ở thanh trên."
        ));
    }

    let m_path = model_path(params.model);
    if !m_path.is_file() {
        return Err(anyhow!(
            "Chưa có model {}. Hãy bấm 'Tải Engine & Model' để tải về.",
            params.model.short_name()
        ));
    }

    let vad_path = silero_vad_path();
    let vad_ready = params.use_vad && vad_path.is_file();

    // Use pure-ASCII relative paths from `assets/bin/` so `whisper-cli.exe` (ANSI argv on Windows)
    // never fails when the workspace folder contains Vietnamese Unicode characters.
    let rel_model = format!(r"..\models\{}", params.model.filename());
    let rel_vad = format!(r"..\models\{}", crate::core::config::SILERO_VAD_FILENAME);
    let wav_name = params
        .wav_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| anyhow!("Tên file WAV tạm không hợp lệ"))?;
    let prefix_name = params
        .output_prefix
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .ok_or_else(|| anyhow!("Tên prefix JSON tạm không hợp lệ"))?;
    let rel_wav = format!(r"..\temp\{wav_name}");
    let rel_prefix = format!(r"..\temp\{prefix_name}");

    let mut cmd = Command::new(&exe);
    cmd.current_dir(whisper_bin_dir())
        .arg("-m")
        .arg(&rel_model)
        .arg("-f")
        .arg(&rel_wav)
        .arg("-l")
        .arg(params.language.code())
        .arg("-t")
        .arg(params.threads.max(1).to_string())
        .arg("--beam-size")
        .arg(params.beam_size.max(1).to_string())
        .arg("-ojf")
        .arg("-of")
        .arg(&rel_prefix)
        .arg("--print-progress");

    if !params.use_gpu {
        cmd.arg("--no-gpu");
    }

    if vad_ready {
        cmd.arg("--vad").arg("--vad-model").arg(&rel_vad);
    }

    if params.use_dtw {
        cmd.arg("--dtw").arg(params.model.dtw_preset());
    }

    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let _ = log_tx.send(format!(
        "[Whisper] Khởi chạy {} | GPU={} | Threads={} | DTW={} | SileroVAD={}",
        params.model.short_name(),
        if params.use_gpu { "on" } else { "off (CPU)" },
        params.threads.max(1),
        if params.use_dtw {
            params.model.dtw_preset()
        } else {
            "off"
        },
        if vad_ready { "on" } else { "off" }
    ));

    let mut child = cmd
        .spawn()
        .with_context(|| format!("Không thể khởi chạy {}", exe.display()))?;

    let stdout_task = child.stdout.take().map(|stdout| {
        let log = log_tx.clone();
        let prog = progress_tx.clone();
        tokio::spawn(async move {
            pump_stream_lines(stdout, log, prog).await;
        })
    });

    let stderr_task = child.stderr.take().map(|stderr| {
        let log = log_tx.clone();
        let prog = progress_tx.clone();
        tokio::spawn(async move { pump_stream_lines(stderr, log, prog).await })
    });

    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill().await;
            return Err(anyhow!("Đã hủy quá trình nhận diện Whisper"));
        }

        match child.try_wait()? {
            Some(status) => break status,
            None => tokio::time::sleep(Duration::from_millis(120)).await,
        }
    };

    if let Some(t) = stdout_task {
        let _ = t.await;
    }
    let stderr_lines = if let Some(t) = stderr_task {
        t.await.unwrap_or_default()
    } else {
        Vec::new()
    };

    if !status.success() {
        let tail = stderr_lines
            .iter()
            .rev()
            .take(8)
            .cloned()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<Vec<_>>()
            .join("\n");
        return Err(anyhow!(
            "whisper-cli.exe thất bại (mã {:?}). Chi tiết:\n{}",
            status.code(),
            tail
        ));
    }

    let json_path = PathBuf::from(format!("{}.json", params.output_prefix.display()));
    if !json_path.is_file() {
        return Err(anyhow!(
            "Whisper chạy xong nhưng không tìm thấy file JSON kết quả: {}",
            json_path.display()
        ));
    }

    let _ = progress_tx.send(1.0);
    Ok(json_path)
}

async fn pump_stream_lines<R: AsyncRead + Unpin>(
    mut reader: R,
    log_tx: UnboundedSender<String>,
    progress_tx: UnboundedSender<f32>,
) -> Vec<String> {
    let mut all_lines = Vec::new();
    let mut buf = [0u8; 2048];
    let mut pending = String::new();

    loop {
        match reader.read(&mut buf).await {
            Ok(0) => break,
            Ok(n) => {
                let chunk = String::from_utf8_lossy(&buf[..n]);
                pending.push_str(&chunk);
                while let Some(pos) = pending.find(['\n', '\r']) {
                    let line = pending[..pos].trim().to_string();
                    pending.drain(..=pos);
                    if line.is_empty() {
                        continue;
                    }
                    if let Some(pct) = parse_progress_percent(&line) {
                        let _ = progress_tx.send((pct / 100.0).clamp(0.0, 1.0));
                    }
                    if should_forward_log(&line) {
                        let _ = log_tx.send(format!("[whisper] {line}"));
                    }
                    if all_lines.len() > 200 {
                        all_lines.remove(0);
                    }
                    all_lines.push(line);
                }
            }
            Err(_) => break,
        }
    }

    let tail = pending.trim().to_string();
    if !tail.is_empty() {
        if let Some(pct) = parse_progress_percent(&tail) {
            let _ = progress_tx.send((pct / 100.0).clamp(0.0, 1.0));
        }
        if should_forward_log(&tail) {
            let _ = log_tx.send(format!("[whisper] {tail}"));
        }
        all_lines.push(tail);
    }

    all_lines
}

fn parse_progress_percent(line: &str) -> Option<f32> {
    // Handles: "whisper_print_progress_callback: progress =  42%"
    let idx = line.find("progress =")?;
    let rest = &line[idx + "progress =".len()..];
    let pct_end = rest.find('%')?;
    rest[..pct_end].trim().parse::<f32>().ok()
}

fn should_forward_log(line: &str) -> bool {
    if line.contains("progress =") {
        return false;
    }
    line.contains("ggml_cuda")
        || line.contains("CUDA")
        || line.contains("device")
        || line.contains("auto-detected language")
        || line.contains("VAD")
        || line.contains("vad")
        || line.contains("error")
        || line.contains("Error")
        || line.contains("failed")
        || line.contains("total time")
        || line.starts_with('[')
}
