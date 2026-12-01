use anyhow::{anyhow, Context, Result};
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::mpsc::UnboundedSender;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub async fn extract_wav_16k(
    ffmpeg_path: &Path,
    input_path: &Path,
    output_wav: &Path,
    log_tx: &UnboundedSender<String>,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    let _ = log_tx.send(format!(
        "[FFmpeg] Đang tách âm thanh 16kHz mono từ: {}",
        input_path.display()
    ));

    let mut cmd = Command::new(ffmpeg_path);
    cmd.arg("-y")
        .arg("-hide_banner")
        .arg("-loglevel")
        .arg("error")
        .arg("-i")
        .arg(input_path)
        .arg("-vn")
        .arg("-ac")
        .arg("1")
        .arg("-ar")
        .arg("16000")
        .arg("-c:a")
        .arg("pcm_s16le")
        .arg(output_wav)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd
        .spawn()
        .with_context(|| format!("Không thể chạy FFmpeg tại {}", ffmpeg_path.display()))?;

    let stderr_handle = child.stderr.take().map(|mut stderr| {
        tokio::spawn(async move {
            let mut buf = Vec::new();
            let _ = stderr.read_to_end(&mut buf).await;
            String::from_utf8_lossy(&buf).to_string()
        })
    });

    let status = loop {
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill().await;
            let _ = tokio::fs::remove_file(output_wav).await;
            return Err(anyhow!("Đã hủy khi đang tách âm thanh bằng FFmpeg"));
        }

        match child.try_wait()? {
            Some(status) => break status,
            None => tokio::time::sleep(Duration::from_millis(120)).await,
        }
    };

    let stderr_text = if let Some(handle) = stderr_handle {
        handle.await.unwrap_or_default()
    } else {
        String::new()
    };

    if !status.success() {
        let _ = tokio::fs::remove_file(output_wav).await;
        return Err(anyhow!(
            "FFmpeg thất bại (mã thoát {:?}): {}",
            status.code(),
            stderr_text.trim()
        ));
    }

    if !output_wav.is_file() {
        return Err(anyhow!(
            "FFmpeg hoàn tất nhưng không tạo được file WAV tạm"
        ));
    }

    let _ = log_tx.send("[FFmpeg] Tách âm thanh 16kHz WAV hoàn tất.".to_string());
    Ok(())
}
