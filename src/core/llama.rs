use crate::core::config::{
    hy_mt_model_path, llama_bin_dir, llama_server_path, ComputeMode, HyMtModel, TargetLanguage,
};
use crate::core::downloader::{GpuVendor, HardwareInfo};
use crate::core::srt::SrtCue;
use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::net::TcpListener;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncReadExt;
use tokio::process::{Child, Command};
use tokio::sync::mpsc::UnboundedSender;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn pick_free_port() -> Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .context("Không thể mở cổng localhost trống cho llama-server")?;
    Ok(listener.local_addr()?.port())
}

fn auto_layers_by_vram(model: HyMtModel, hardware: &HardwareInfo) -> u8 {
    match (&hardware.gpu_vendor, model) {
        (GpuVendor::None, _) => 0,
        (GpuVendor::Nvidia { vram_mb }, HyMtModel::HyMt2_1_8B) => {
            if *vram_mb > 0 && *vram_mb < 2500 {
                16
            } else {
                99
            }
        }
        (GpuVendor::Nvidia { vram_mb }, HyMtModel::HyMt2_7B) => {
            if *vram_mb >= 7500 {
                99
            } else if *vram_mb >= 5500 {
                28
            } else if *vram_mb >= 3500 || *vram_mb == 0 {
                20
            } else {
                10
            }
        }
        (GpuVendor::Amd | GpuVendor::Intel, HyMtModel::HyMt2_1_8B) => 99,
        (GpuVendor::Amd | GpuVendor::Intel, HyMtModel::HyMt2_7B) => 20,
    }
}

pub fn resolve_llama_gpu_layers(
    model: HyMtModel,
    mode: ComputeMode,
    hardware: &HardwareInfo,
    manual_layers: u8,
) -> u8 {
    match mode {
        ComputeMode::CpuOnly => 0,
        ComputeMode::GpuOnly => {
            if hardware.has_any_gpu() {
                99
            } else {
                0
            }
        }
        ComputeMode::Hybrid => {
            if !hardware.has_any_gpu() {
                0
            } else if manual_layers > 0 {
                manual_layers
            } else {
                auto_layers_by_vram(model, hardware)
            }
        }
        ComputeMode::Auto => auto_layers_by_vram(model, hardware),
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn translate_cues_with_local_hymt_multi(
    cues: &[SrtCue],
    target_langs: &[TargetLanguage],
    model: HyMtModel,
    compute_mode: ComputeMode,
    hardware: &HardwareInfo,
    threads: usize,
    manual_gpu_layers: u8,
    progress_tx: &UnboundedSender<f32>,
    log_tx: &UnboundedSender<String>,
    cancel: &Arc<AtomicBool>,
) -> Result<Vec<(TargetLanguage, Vec<String>)>> {
    if cues.is_empty() || target_langs.is_empty() {
        return Ok(Vec::new());
    }

    let exe = llama_server_path();
    if !exe.is_file() {
        return Err(anyhow!(
            "Chưa có llama-server.exe. Vào Cài đặt hoặc bấm 'Cài đặt AI' để tải."
        ));
    }

    let m_path = hy_mt_model_path(model);
    if !m_path.is_file() {
        return Err(anyhow!(
            "Chưa có model {}. Hãy vào Cài đặt để tải về.",
            model.title()
        ));
    }

    let port = pick_free_port()?;
    let ngl = resolve_llama_gpu_layers(model, compute_mode, hardware, manual_gpu_layers);
    let backend = if ngl == 0 {
        "CPU"
    } else {
        hardware.llama_backend_label(compute_mode)
    };

    // Pure-ASCII relative path from `assets/llama/` so Windows ANSI argv never breaks on Unicode dirs.
    let rel_model = format!(r"..\models\{}", model.filename());
    let _ = log_tx.send(format!(
        "[Hy-MT2] Khởi chạy {} ({backend}, -ngl {ngl}, -t {}, port {port}) cho {} ngôn ngữ...",
        model.title(),
        threads.max(1),
        target_langs.len()
    ));

    let mut cmd = Command::new(&exe);
    cmd.current_dir(llama_bin_dir())
        .arg("-m")
        .arg(&rel_model)
        .arg("--host")
        .arg("127.0.0.1")
        .arg("--port")
        .arg(port.to_string())
        .arg("-ngl")
        .arg(ngl.to_string())
        .arg("-t")
        .arg(threads.max(1).to_string())
        .arg("-c")
        .arg("2048")
        .arg("--no-webui")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd
        .spawn()
        .with_context(|| format!("Không thể khởi chạy {}", exe.display()))?;

    let stderr_handle = child.stderr.take().map(|mut stderr| {
        tokio::spawn(async move {
            let mut buf = Vec::new();
            let _ = stderr.read_to_end(&mut buf).await;
            String::from_utf8_lossy(&buf).to_string()
        })
    });

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(90))
        .build()?;

    let res = run_translation_loop(
        &client,
        &mut child,
        port,
        model,
        cues,
        target_langs,
        progress_tx,
        log_tx,
        cancel,
    )
    .await;

    // Always terminate llama-server so GPU VRAM is freed immediately.
    let _ = child.kill().await;
    let _ = child.wait().await;

    match res {
        Ok(results) => {
            let _ = log_tx.send(format!(
                "[Hy-MT2] Đã dịch xong {} câu sang {} ngôn ngữ.",
                cues.len(),
                results.len()
            ));
            Ok(results)
        }
        Err(err) => {
            let stderr_tail = if let Some(h) = stderr_handle {
                let raw = h.await.unwrap_or_default();
                raw.lines()
                    .rev()
                    .take(8)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                String::new()
            };
            if stderr_tail.trim().is_empty() {
                Err(err)
            } else {
                Err(anyhow!("{err:#}\n{stderr_tail}"))
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_translation_loop(
    client: &reqwest::Client,
    child: &mut Child,
    port: u16,
    model: HyMtModel,
    cues: &[SrtCue],
    target_langs: &[TargetLanguage],
    progress_tx: &UnboundedSender<f32>,
    log_tx: &UnboundedSender<String>,
    cancel: &Arc<AtomicBool>,
) -> Result<Vec<(TargetLanguage, Vec<String>)>> {
    let health_url = format!("http://127.0.0.1:{port}/health");
    let mut ready = false;

    for _ in 0..240 {
        if cancel.load(Ordering::Relaxed) {
            return Err(anyhow!("Đã hủy khi đang nạp model {}", model.title()));
        }
        if let Some(status) = child.try_wait()? {
            return Err(anyhow!(
                "llama-server.exe thoát sớm (mã {:?}) khi nạp {}",
                status.code(),
                model.title()
            ));
        }
        if let Ok(resp) = client.get(&health_url).send().await {
            if resp.status().is_success() {
                ready = true;
                break;
            }
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }

    if !ready {
        return Err(anyhow!(
            "Hết thời gian chờ nạp model {} (quá 60 giây).",
            model.title()
        ));
    }

    let _ = log_tx.send(format!(
        "[Hy-MT2] Model {} đã sẵn sàng, bắt đầu dịch...",
        model.title()
    ));

    let chat_url = format!("http://127.0.0.1:{port}/v1/chat/completions");
    let total_steps = (cues.len() * target_langs.len()).max(1);
    let mut step = 0usize;
    let mut all_results = Vec::with_capacity(target_langs.len());

    for &lang in target_langs {
        let _ = log_tx.send(format!("[Hy-MT2] Đang dịch sang {}...", lang.label()));
        let mut translated_lines = Vec::with_capacity(cues.len());

        for cue in cues {
            if cancel.load(Ordering::Relaxed) {
                return Err(anyhow!("Đã hủy quá trình dịch Hy-MT2"));
            }

            let src = cue.text.replace('\n', " ");
            let prompt = format!(
                "Translate the following segment into {}, without additional explanation.\n\n{src}",
                lang.prompt_name()
            );

            let tr = call_llama_chat(client, &chat_url, &prompt)
                .await
                .unwrap_or_else(|_| src.clone());

            translated_lines.push(clean_model_output(&tr, &src));
            step += 1;
            let _ = progress_tx.send((step as f32 / total_steps as f32).clamp(0.0, 1.0));
        }

        all_results.push((lang, translated_lines));
    }

    Ok(all_results)
}

async fn call_llama_chat(client: &reqwest::Client, url: &str, prompt: &str) -> Result<String> {
    #[derive(Serialize)]
    struct ChatReq<'a> {
        messages: Vec<ChatMsg<'a>>,
        temperature: f32,
        top_p: f32,
        top_k: u32,
        repeat_penalty: f32,
        max_tokens: u32,
    }
    #[derive(Serialize)]
    struct ChatMsg<'a> {
        role: &'a str,
        content: &'a str,
    }
    #[derive(Deserialize)]
    struct ChatResp {
        choices: Vec<ChatChoice>,
    }
    #[derive(Deserialize)]
    struct ChatChoice {
        message: ChatChoiceMsg,
    }
    #[derive(Deserialize)]
    struct ChatChoiceMsg {
        content: String,
    }

    let body = ChatReq {
        messages: vec![ChatMsg {
            role: "user",
            content: prompt,
        }],
        temperature: 0.3,
        top_p: 0.6,
        top_k: 20,
        repeat_penalty: 1.05,
        max_tokens: 256,
    };

    let resp = client.post(url).json(&body).send().await?.error_for_status()?;
    let data: ChatResp = resp.json().await?;
    let text = data
        .choices
        .into_iter()
        .next()
        .map(|c| c.message.content)
        .unwrap_or_default();
    Ok(text)
}

fn clean_model_output(raw: &str, fallback: &str) -> String {
    let mut s = raw.trim().to_string();
    if let Some(end_think) = s.rfind("</think>") {
        s = s[end_think + "</think>".len()..].trim().to_string();
    }
    let clean = s
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if clean.is_empty() {
        fallback.to_string()
    } else {
        clean
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw_nvidia(vram_mb: u64) -> HardwareInfo {
        HardwareInfo {
            cpu_name: "Test CPU".to_string(),
            cpu_cores: 8,
            gpu_name: Some("NVIDIA GPU".to_string()),
            gpu_vendor: GpuVendor::Nvidia { vram_mb },
        }
    }

    fn hw_cpu_only() -> HardwareInfo {
        HardwareInfo::default()
    }

    #[test]
    fn resolves_gpu_layers_for_cpu_hybrid_gpu_and_auto() {
        let rtx_4g = hw_nvidia(4096);
        let rtx_8g = hw_nvidia(8192);
        let cpu = hw_cpu_only();

        assert_eq!(
            resolve_llama_gpu_layers(HyMtModel::HyMt2_1_8B, ComputeMode::CpuOnly, &rtx_8g, 20),
            0
        );
        assert_eq!(
            resolve_llama_gpu_layers(HyMtModel::HyMt2_7B, ComputeMode::GpuOnly, &rtx_4g, 0),
            99
        );
        assert_eq!(
            resolve_llama_gpu_layers(HyMtModel::HyMt2_7B, ComputeMode::GpuOnly, &cpu, 0),
            0
        );
        assert_eq!(
            resolve_llama_gpu_layers(HyMtModel::HyMt2_7B, ComputeMode::Auto, &rtx_4g, 0),
            20
        );
        assert_eq!(
            resolve_llama_gpu_layers(HyMtModel::HyMt2_7B, ComputeMode::Auto, &rtx_8g, 0),
            99
        );
        assert_eq!(
            resolve_llama_gpu_layers(HyMtModel::HyMt2_7B, ComputeMode::Hybrid, &rtx_4g, 14),
            14
        );
    }
}
