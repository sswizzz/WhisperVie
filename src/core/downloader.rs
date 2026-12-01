use crate::core::config::{
    hy_mt_model_path, llama_bin_dir, llama_server_path, local_ffmpeg_path, model_path,
    models_dir, silero_vad_path, whisper_bin_dir, whisper_cli_path, ComputeMode, HyMtModel,
    TranslationProvider, WhisperModel, SILERO_VAD_URL,
};
use anyhow::{anyhow, Context, Result};
use futures_util::StreamExt;
use serde::Deserialize;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GpuVendor {
    Nvidia { vram_mb: u64 },
    Amd,
    Intel,
    None,
}

impl Default for GpuVendor {
    fn default() -> Self {
        Self::None
    }
}

#[derive(Debug, Clone)]
pub struct HardwareInfo {
    pub cpu_name: String,
    pub cpu_cores: usize,
    pub gpu_name: Option<String>,
    pub gpu_vendor: GpuVendor,
}

impl Default for HardwareInfo {
    fn default() -> Self {
        Self {
            cpu_name: "CPU".to_string(),
            cpu_cores: 4,
            gpu_name: None,
            gpu_vendor: GpuVendor::None,
        }
    }
}

impl HardwareInfo {
    pub fn has_nvidia(&self) -> bool {
        matches!(self.gpu_vendor, GpuVendor::Nvidia { .. })
    }

    pub fn has_any_gpu(&self) -> bool {
        !matches!(self.gpu_vendor, GpuVendor::None)
    }

    pub fn whisper_backend_label(&self, mode: ComputeMode) -> &'static str {
        if mode != ComputeMode::CpuOnly && self.has_nvidia() {
            "CUDA"
        } else {
            "CPU"
        }
    }

    pub fn llama_backend_label(&self, mode: ComputeMode) -> &'static str {
        if mode == ComputeMode::CpuOnly || !self.has_any_gpu() {
            "CPU"
        } else if self.has_nvidia() {
            "CUDA"
        } else {
            "Vulkan"
        }
    }

    pub fn short_badge(&self, mode: ComputeMode) -> String {
        if mode == ComputeMode::CpuOnly || !self.has_any_gpu() {
            return format!("CPU · {} luồng", self.cpu_cores);
        }
        let raw = self.gpu_name.as_deref().unwrap_or("GPU");
        let short = raw
            .strip_prefix("NVIDIA GeForce ")
            .or_else(|| raw.strip_prefix("NVIDIA "))
            .or_else(|| raw.strip_prefix("AMD "))
            .or_else(|| raw.strip_prefix("Intel(R) "))
            .unwrap_or(raw)
            .trim();
        let backend = self.llama_backend_label(mode);
        format!("{short} · {backend}")
    }

    pub fn gpu_summary(&self) -> String {
        match (&self.gpu_name, &self.gpu_vendor) {
            (Some(name), GpuVendor::Nvidia { vram_mb }) if *vram_mb > 0 => {
                format!("{name} ({vram_mb} MiB · CUDA)")
            }
            (Some(name), GpuVendor::Amd) => format!("{name} (Vulkan)"),
            (Some(name), GpuVendor::Intel) => format!("{name} (Vulkan)"),
            (Some(name), _) => name.clone(),
            (None, _) => "Không có GPU rời (dùng CPU)".to_string(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct EnvStatus {
    pub hardware: HardwareInfo,
    pub ffmpeg_path: Option<PathBuf>,
    pub whisper_cli_ready: bool,
    pub vad_model_ready: bool,
    pub llama_server_ready: bool,
    pub downloaded_models: Vec<WhisperModel>,
    pub downloaded_hy_mt_models: Vec<HyMtModel>,
}

impl EnvStatus {
    pub fn is_model_downloaded(&self, model: WhisperModel) -> bool {
        self.downloaded_models.contains(&model)
    }

    pub fn is_hy_mt_downloaded(&self, model: HyMtModel) -> bool {
        self.downloaded_hy_mt_models.contains(&model)
    }

    pub fn is_ready_for(&self, model: WhisperModel, provider: TranslationProvider) -> bool {
        let base_ok =
            self.ffmpeg_path.is_some() && self.whisper_cli_ready && self.is_model_downloaded(model);
        if !base_ok {
            return false;
        }
        if let Some(hy) = provider.local_hy_mt_model() {
            self.llama_server_ready && self.is_hy_mt_downloaded(hy)
        } else {
            true
        }
    }
}

#[derive(Debug, Clone)]
pub struct DownloadProgress {
    pub item: String,
    pub downloaded_bytes: u64,
    pub total_bytes: Option<u64>,
    pub message: String,
}

impl DownloadProgress {
    pub fn fraction(&self) -> Option<f32> {
        self.total_bytes
            .filter(|&t| t > 0)
            .map(|t| (self.downloaded_bytes as f32 / t as f32).clamp(0.0, 1.0))
    }
}

fn new_silent_command(program: &str) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

fn detect_nvidia_gpu() -> Option<(String, u64)> {
    let output = new_silent_command("nvidia-smi")
        .args([
            "--query-gpu=name,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let line = text.lines().next()?.trim();
    if line.is_empty() {
        return None;
    }
    let mut parts = line.split(',');
    let name = parts.next()?.trim().to_string();
    let vram_mb = parts
        .next()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    Some((name, vram_mb))
}

fn detect_wmi_gpu() -> Option<(String, GpuVendor)> {
    let output = new_silent_command("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "(Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name) -join '|'",
        ])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let raw = String::from_utf8_lossy(&output.stdout);
    let names: Vec<&str> = raw
        .trim()
        .split('|')
        .map(str::trim)
        .filter(|s| {
            let l = s.to_ascii_lowercase();
            !s.is_empty() && !l.contains("microsoft basic") && !l.contains("virtual")
        })
        .collect();

    for name in &names {
        let lower = name.to_ascii_lowercase();
        if lower.contains("amd") || lower.contains("radeon") {
            return Some(((*name).to_string(), GpuVendor::Amd));
        }
    }
    for name in &names {
        let lower = name.to_ascii_lowercase();
        if lower.contains("intel") {
            return Some(((*name).to_string(), GpuVendor::Intel));
        }
    }
    None
}

pub fn detect_hardware() -> HardwareInfo {
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let cpu_name = std::env::var("PROCESSOR_IDENTIFIER")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("x64 CPU ({cpu_cores} luồng)"));

    if let Some((name, vram_mb)) = detect_nvidia_gpu() {
        return HardwareInfo {
            cpu_name,
            cpu_cores,
            gpu_name: Some(name),
            gpu_vendor: GpuVendor::Nvidia { vram_mb },
        };
    }

    if let Some((name, vendor)) = detect_wmi_gpu() {
        return HardwareInfo {
            cpu_name,
            cpu_cores,
            gpu_name: Some(name),
            gpu_vendor: vendor,
        };
    }

    HardwareInfo {
        cpu_name,
        cpu_cores,
        gpu_name: None,
        gpu_vendor: GpuVendor::None,
    }
}

pub fn detect_ffmpeg() -> Option<PathBuf> {
    let local = local_ffmpeg_path();
    if local.is_file() {
        return Some(local);
    }
    if let Ok(out) = new_silent_command("ffmpeg").arg("-version").output() {
        if out.status.success() {
            return Some(PathBuf::from("ffmpeg"));
        }
    }
    let fallback = PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe");
    if fallback.is_file() {
        return Some(fallback);
    }
    None
}

pub fn detect_env_status() -> EnvStatus {
    let hardware = detect_hardware();
    let ffmpeg_path = detect_ffmpeg();
    let whisper_cli_ready = whisper_cli_path().is_file();
    let vad_model_ready = silero_vad_path()
        .metadata()
        .map(|m| m.is_file() && m.len() > 100_000)
        .unwrap_or(false);
    let llama_server_ready = llama_server_path().is_file();

    let mut downloaded_models = Vec::new();
    for model in WhisperModel::ALL {
        let path = model_path(model);
        if path
            .metadata()
            .map(|m| m.is_file() && m.len() > 10_000_000)
            .unwrap_or(false)
        {
            downloaded_models.push(model);
        }
    }

    let mut downloaded_hy_mt_models = Vec::new();
    for model in HyMtModel::ALL {
        let path = hy_mt_model_path(model);
        if path
            .metadata()
            .map(|m| m.is_file() && m.len() > 100_000_000)
            .unwrap_or(false)
        {
            downloaded_hy_mt_models.push(model);
        }
    }

    EnvStatus {
        hardware,
        ffmpeg_path,
        whisper_cli_ready,
        vad_model_ready,
        llama_server_ready,
        downloaded_models,
        downloaded_hy_mt_models,
    }
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
}

fn build_http_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent("WhisperVie/0.1")
        .build()
        .context("Không thể khởi tạo HTTP client")
}

pub async fn download_file_with_progress(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    item_name: &str,
    progress_tx: &UnboundedSender<DownloadProgress>,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }

    let part_path = dest.with_extension("part");
    let _ = fs::remove_file(&part_path);

    let resp = client
        .get(url)
        .send()
        .await
        .with_context(|| format!("Lỗi kết nối khi tải {item_name}"))?
        .error_for_status()
        .with_context(|| format!("Server trả lỗi khi tải {item_name}"))?;

    let total_bytes = resp.content_length();
    let mut file = File::create(&part_path)
        .with_context(|| format!("Không thể tạo file tạm {}", part_path.display()))?;

    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_report: u64 = 0;

    let _ = progress_tx.send(DownloadProgress {
        item: item_name.to_string(),
        downloaded_bytes: 0,
        total_bytes,
        message: format!("Đang tải {item_name}..."),
    });

    while let Some(chunk_res) = stream.next().await {
        if cancel.load(Ordering::Relaxed) {
            drop(file);
            let _ = fs::remove_file(&part_path);
            return Err(anyhow!("Đã hủy tải {item_name}"));
        }

        let chunk = chunk_res.with_context(|| format!("Lỗi đọc dữ liệu khi tải {item_name}"))?;
        file.write_all(&chunk)?;
        downloaded += chunk.len() as u64;

        if downloaded - last_report >= 256 * 1024 || total_bytes == Some(downloaded) {
            last_report = downloaded;
            let _ = progress_tx.send(DownloadProgress {
                item: item_name.to_string(),
                downloaded_bytes: downloaded,
                total_bytes,
                message: format!("Đang tải {item_name}..."),
            });
        }
    }

    file.flush()?;
    drop(file);

    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&part_path, dest)
        .with_context(|| format!("Không thể lưu file {}", dest.display()))?;

    let _ = progress_tx.send(DownloadProgress {
        item: item_name.to_string(),
        downloaded_bytes: downloaded,
        total_bytes: total_bytes.or(Some(downloaded)),
        message: format!("Đã tải xong {item_name}"),
    });

    Ok(())
}

pub async fn download_whisper_engine(
    compute_mode: ComputeMode,
    hardware: &HardwareInfo,
    progress_tx: &UnboundedSender<DownloadProgress>,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    let want_cuda = compute_mode != ComputeMode::CpuOnly && hardware.has_nvidia();
    let label = if want_cuda {
        "whisper.cpp CUDA"
    } else {
        "whisper.cpp CPU"
    };

    let client = build_http_client()?;
    let _ = progress_tx.send(DownloadProgress {
        item: label.to_string(),
        downloaded_bytes: 0,
        total_bytes: None,
        message: format!("Đang kiểm tra bản phát hành {label}..."),
    });

    let releases: Vec<GithubRelease> = client
        .get("https://api.github.com/repos/ggml-org/whisper.cpp/releases?per_page=15")
        .send()
        .await
        .context("Không thể truy cập GitHub Releases của ggml-org/whisper.cpp")?
        .error_for_status()?
        .json()
        .await
        .context("Không đọc được danh sách release từ GitHub")?;

    let (release, asset) = releases
        .iter()
        .find_map(|rel| {
            let picked = if want_cuda {
                pick_cuda_windows_asset(&rel.assets)
            } else {
                pick_cpu_windows_asset(&rel.assets)
            };
            picked.map(|a| (rel, a))
        })
        .ok_or_else(|| anyhow!("Không tìm thấy gói {label} x64 trong 15 release gần nhất"))?;

    let bin_dir = whisper_bin_dir();
    fs::create_dir_all(&bin_dir)?;
    let zip_path = bin_dir.join(&asset.name);

    download_file_with_progress(
        &client,
        &asset.browser_download_url,
        &zip_path,
        &format!("{label} ({})", release.tag_name),
        progress_tx,
        cancel,
    )
    .await?;

    let _ = progress_tx.send(DownloadProgress {
        item: label.to_string(),
        downloaded_bytes: 1,
        total_bytes: Some(1),
        message: "Đang giải nén whisper-cli.exe...".to_string(),
    });

    extract_binaries_flat(&zip_path, &bin_dir)?;
    let _ = fs::remove_file(&zip_path);

    if !whisper_cli_path().is_file() {
        return Err(anyhow!(
            "Giải nén xong nhưng không tìm thấy whisper-cli.exe trong {}",
            bin_dir.display()
        ));
    }

    Ok(())
}

fn pick_cuda_windows_asset(assets: &[GithubAsset]) -> Option<&GithubAsset> {
    // Matches both new (`whisper-bin-win-cuda-12.4.0-x64.zip`) and legacy (`whisper-cublas-12.4.0-bin-x64.zip`) names.
    assets
        .iter()
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            (n.contains("cuda-12") || n.contains("cublas-12"))
                && n.contains("x64")
                && !n.contains("arm64")
                && n.ends_with(".zip")
        })
        .or_else(|| {
            assets.iter().find(|a| {
                let n = a.name.to_ascii_lowercase();
                (n.contains("cuda") || n.contains("cublas"))
                    && n.contains("x64")
                    && !n.contains("arm64")
                    && n.ends_with(".zip")
            })
        })
}

fn pick_cpu_windows_asset(assets: &[GithubAsset]) -> Option<&GithubAsset> {
    assets
        .iter()
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.contains("blas")
                && n.contains("x64")
                && !n.contains("arm64")
                && !n.contains("cuda")
                && !n.contains("cublas")
                && n.ends_with(".zip")
        })
        .or_else(|| {
            assets.iter().find(|a| {
                let n = a.name.to_ascii_lowercase();
                n.contains("bin")
                    && n.contains("x64")
                    && !n.contains("arm64")
                    && !n.contains("cuda")
                    && !n.contains("cublas")
                    && !n.contains("opencl")
                    && n.ends_with(".zip")
            })
        })
}

fn extract_binaries_flat(zip_path: &Path, dest_dir: &Path) -> Result<()> {
    let file = File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    let mut buffer = Vec::new();

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let Some(file_name) = Path::new(entry.name())
            .file_name()
            .map(|n| n.to_os_string())
        else {
            continue;
        };
        let name_lower = file_name.to_string_lossy().to_ascii_lowercase();
        if !(name_lower.ends_with(".exe") || name_lower.ends_with(".dll")) {
            continue;
        }

        buffer.clear();
        entry.read_to_end(&mut buffer)?;
        let out_path = dest_dir.join(file_name);
        let mut out_file = File::create(&out_path)?;
        out_file.write_all(&buffer)?;
    }
    Ok(())
}

fn pick_ffmpeg_windows_asset(assets: &[GithubAsset]) -> Option<&GithubAsset> {
    assets.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        n.contains("essentials")
            && !n.contains("arm64")
            && !n.contains("shared")
            && n.ends_with(".zip")
    })
}

fn extract_single_ffmpeg_exe(zip_path: &Path, dest_exe: &Path) -> Result<()> {
    if let Some(parent) = dest_exe.parent() {
        fs::create_dir_all(parent)?;
    }
    let file = File::open(zip_path)?;
    let mut archive = zip::ZipArchive::new(file)?;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let is_ffmpeg = Path::new(entry.name())
            .file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case("ffmpeg.exe"))
            .unwrap_or(false);
        if is_ffmpeg {
            let mut out = File::create(dest_exe)?;
            std::io::copy(&mut entry, &mut out)?;
            return Ok(());
        }
    }
    Err(anyhow!("Không tìm thấy ffmpeg.exe trong file zip đã tải"))
}

pub async fn download_ffmpeg(
    progress_tx: &UnboundedSender<DownloadProgress>,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    let client = build_http_client()?;
    let _ = progress_tx.send(DownloadProgress {
        item: "FFmpeg".to_string(),
        downloaded_bytes: 0,
        total_bytes: None,
        message: "Đang kiểm tra bản phát hành FFmpeg...".to_string(),
    });

    let mut download_url =
        "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip".to_string();
    let mut display_label = "FFmpeg".to_string();

    if let Ok(resp) = client
        .get("https://api.github.com/repos/GyanD/codexffmpeg/releases?per_page=5")
        .send()
        .await
    {
        if let Ok(ok_resp) = resp.error_for_status() {
            if let Ok(releases) = ok_resp.json::<Vec<GithubRelease>>().await {
                if let Some((rel, asset)) = releases.iter().find_map(|rel| {
                    pick_ffmpeg_windows_asset(&rel.assets).map(|a| (rel, a))
                }) {
                    download_url = asset.browser_download_url.clone();
                    display_label = format!("FFmpeg ({})", rel.tag_name);
                }
            }
        }
    }

    let bin_dir = whisper_bin_dir();
    fs::create_dir_all(&bin_dir)?;
    let zip_path = bin_dir.join("ffmpeg-download.zip");

    download_file_with_progress(
        &client,
        &download_url,
        &zip_path,
        &display_label,
        progress_tx,
        cancel,
    )
    .await?;

    let _ = progress_tx.send(DownloadProgress {
        item: "FFmpeg".to_string(),
        downloaded_bytes: 1,
        total_bytes: Some(1),
        message: "Đang giải nén ffmpeg.exe...".to_string(),
    });

    let dest = local_ffmpeg_path();
    let extract_res = extract_single_ffmpeg_exe(&zip_path, &dest);
    let _ = fs::remove_file(&zip_path);
    extract_res?;

    if !dest.is_file() {
        return Err(anyhow!("Không thể trích xuất {}", dest.display()));
    }
    Ok(())
}

pub async fn download_silero_vad(
    progress_tx: &UnboundedSender<DownloadProgress>,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    let client = build_http_client()?;
    fs::create_dir_all(models_dir())?;
    download_file_with_progress(
        &client,
        SILERO_VAD_URL,
        &silero_vad_path(),
        "Silero VAD (ggml-silero-v5.1.2.bin)",
        progress_tx,
        cancel,
    )
    .await
}

pub async fn download_whisper_model(
    model: WhisperModel,
    progress_tx: &UnboundedSender<DownloadProgress>,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    let client = build_http_client()?;
    fs::create_dir_all(models_dir())?;
    download_file_with_progress(
        &client,
        model.download_url(),
        &model_path(model),
        model.short_name(),
        progress_tx,
        cancel,
    )
    .await
}

pub async fn download_hy_mt_model(
    model: HyMtModel,
    progress_tx: &UnboundedSender<DownloadProgress>,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    let client = build_http_client()?;
    fs::create_dir_all(models_dir())?;
    download_file_with_progress(
        &client,
        model.download_url(),
        &hy_mt_model_path(model),
        model.title(),
        progress_tx,
        cancel,
    )
    .await
}

pub async fn download_llama_engine(
    compute_mode: ComputeMode,
    hardware: &HardwareInfo,
    progress_tx: &UnboundedSender<DownloadProgress>,
    cancel: &Arc<AtomicBool>,
) -> Result<()> {
    let backend = hardware.llama_backend_label(compute_mode);
    let label = format!("llama.cpp {backend}");

    let client = build_http_client()?;
    let _ = progress_tx.send(DownloadProgress {
        item: label.clone(),
        downloaded_bytes: 0,
        total_bytes: None,
        message: format!("Đang kiểm tra bản phát hành {label}..."),
    });

    let releases: Vec<GithubRelease> = client
        .get("https://api.github.com/repos/ggml-org/llama.cpp/releases?per_page=10")
        .send()
        .await
        .context("Không thể truy cập GitHub Releases của ggml-org/llama.cpp")?
        .error_for_status()?
        .json()
        .await
        .context("Không đọc được danh sách release llama.cpp")?;

    let (release, bin_asset, cudart_asset) = releases
        .iter()
        .find_map(|rel| match backend {
            "CUDA" => pick_llama_cuda_assets(&rel.assets).map(|(b, c)| (rel, b, c)),
            "Vulkan" => pick_llama_vulkan_asset(&rel.assets).map(|b| (rel, b, None)),
            _ => pick_llama_cpu_asset(&rel.assets).map(|b| (rel, b, None)),
        })
        .ok_or_else(|| anyhow!("Không tìm thấy gói Windows {backend} x64 của llama.cpp"))?;

    let llama_dir = llama_bin_dir();
    fs::create_dir_all(&llama_dir)?;

    let bin_zip = llama_dir.join(&bin_asset.name);
    download_file_with_progress(
        &client,
        &bin_asset.browser_download_url,
        &bin_zip,
        &format!("{label} ({})", release.tag_name),
        progress_tx,
        cancel,
    )
    .await?;

    let _ = progress_tx.send(DownloadProgress {
        item: label.clone(),
        downloaded_bytes: 1,
        total_bytes: Some(1),
        message: "Đang giải nén llama-server.exe...".to_string(),
    });
    extract_binaries_flat(&bin_zip, &llama_dir)?;
    let _ = fs::remove_file(&bin_zip);

    if let Some(cudart) = cudart_asset {
        let cudart_zip = llama_dir.join(&cudart.name);
        download_file_with_progress(
            &client,
            &cudart.browser_download_url,
            &cudart_zip,
            "CUDA Runtime (llama.cpp)",
            progress_tx,
            cancel,
        )
        .await?;
        let _ = progress_tx.send(DownloadProgress {
            item: "CUDA Runtime".to_string(),
            downloaded_bytes: 1,
            total_bytes: Some(1),
            message: "Đang giải nén CUDA DLLs...".to_string(),
        });
        extract_binaries_flat(&cudart_zip, &llama_dir)?;
        let _ = fs::remove_file(&cudart_zip);
    }

    if !llama_server_path().is_file() {
        return Err(anyhow!(
            "Giải nén xong nhưng không tìm thấy llama-server.exe trong {}",
            llama_dir.display()
        ));
    }

    Ok(())
}

fn pick_llama_vulkan_asset(assets: &[GithubAsset]) -> Option<&GithubAsset> {
    assets.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        n.contains("bin-win-vulkan")
            && n.contains("x64")
            && !n.contains("arm64")
            && n.ends_with(".zip")
    })
}

fn pick_llama_cpu_asset(assets: &[GithubAsset]) -> Option<&GithubAsset> {
    assets
        .iter()
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.contains("bin-win-cpu")
                && n.contains("x64")
                && !n.contains("arm64")
                && n.ends_with(".zip")
        })
        .or_else(|| {
            assets.iter().find(|a| {
                let n = a.name.to_ascii_lowercase();
                n.contains("bin-win-avx2")
                    && n.contains("x64")
                    && !n.contains("arm64")
                    && n.ends_with(".zip")
            })
        })
}

fn pick_llama_cuda_assets(assets: &[GithubAsset]) -> Option<(&GithubAsset, Option<&GithubAsset>)> {
    let bin_cu12 = assets.iter().find(|a| {
        let n = a.name.to_ascii_lowercase();
        n.contains("bin-win-cuda")
            && (n.contains("12") || n.contains("cu12"))
            && n.contains("x64")
            && !n.contains("cudart")
            && !n.contains("arm64")
            && n.ends_with(".zip")
    });
    let bin_any = bin_cu12.or_else(|| {
        assets.iter().find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.contains("bin-win-cuda")
                && n.contains("x64")
                && !n.contains("cudart")
                && !n.contains("arm64")
                && n.ends_with(".zip")
        })
    })?;

    let bin_is_cu12 = {
        let n = bin_any.name.to_ascii_lowercase();
        n.contains("12") || n.contains("cu12")
    };

    let cudart = assets
        .iter()
        .find(|a| {
            let n = a.name.to_ascii_lowercase();
            n.contains("cudart")
                && n.contains("win")
                && n.contains("x64")
                && !n.contains("arm64")
                && n.ends_with(".zip")
                && (!bin_is_cu12 || n.contains("12") || n.contains("cu12"))
        })
        .or_else(|| {
            assets.iter().find(|a| {
                let n = a.name.to_ascii_lowercase();
                n.contains("cudart")
                    && n.contains("win")
                    && n.contains("x64")
                    && !n.contains("arm64")
                    && n.ends_with(".zip")
            })
        });

    Some((bin_any, cudart))
}

pub fn delete_whisper_engine() -> Result<()> {
    let dir = whisper_bin_dir();
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            let is_ffmpeg = path
                .file_name()
                .map(|n| n.to_string_lossy().eq_ignore_ascii_case("ffmpeg.exe"))
                .unwrap_or(false);
            if !is_ffmpeg {
                fs::remove_file(&path)?;
            }
        }
    }
    Ok(())
}

pub fn delete_silero_vad() -> Result<()> {
    let p = silero_vad_path();
    if p.exists() {
        fs::remove_file(&p)?;
    }
    Ok(())
}

pub fn delete_llama_engine() -> Result<()> {
    let dir = llama_bin_dir();
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}

pub fn delete_whisper_model(model: WhisperModel) -> Result<()> {
    let p = model_path(model);
    if p.exists() {
        fs::remove_file(&p)?;
    }
    Ok(())
}

pub fn delete_hy_mt_model(model: HyMtModel) -> Result<()> {
    let p = hy_mt_model_path(model);
    if p.exists() {
        fs::remove_file(&p)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy)]
pub enum DownloadTarget {
    DefaultBundle(WhisperModel, Option<HyMtModel>),
    WhisperEngine,
    SileroVad,
    LlamaEngine,
    WhisperModel(WhisperModel),
    HyMtModel(HyMtModel),
}

pub async fn run_download_target(
    target: DownloadTarget,
    compute_mode: ComputeMode,
    hardware: HardwareInfo,
    progress_tx: UnboundedSender<DownloadProgress>,
    cancel: Arc<AtomicBool>,
) -> Result<EnvStatus> {
    let status = detect_env_status();

    match target {
        DownloadTarget::DefaultBundle(w_model, hy_opt) => {
            if status.ffmpeg_path.is_none() {
                download_ffmpeg(&progress_tx, &cancel).await?;
            }
            if !status.whisper_cli_ready {
                download_whisper_engine(compute_mode, &hardware, &progress_tx, &cancel).await?;
            }
            if !status.vad_model_ready {
                download_silero_vad(&progress_tx, &cancel).await?;
            }
            if !status.is_model_downloaded(w_model) {
                download_whisper_model(w_model, &progress_tx, &cancel).await?;
            }
            if let Some(hy) = hy_opt {
                if !status.llama_server_ready {
                    download_llama_engine(compute_mode, &hardware, &progress_tx, &cancel).await?;
                }
                if !status.is_hy_mt_downloaded(hy) {
                    download_hy_mt_model(hy, &progress_tx, &cancel).await?;
                }
            }
        }
        DownloadTarget::WhisperEngine => {
            download_whisper_engine(compute_mode, &hardware, &progress_tx, &cancel).await?;
        }
        DownloadTarget::SileroVad => {
            download_silero_vad(&progress_tx, &cancel).await?;
        }
        DownloadTarget::LlamaEngine => {
            download_llama_engine(compute_mode, &hardware, &progress_tx, &cancel).await?;
        }
        DownloadTarget::WhisperModel(m) => {
            download_whisper_model(m, &progress_tx, &cancel).await?;
        }
        DownloadTarget::HyMtModel(m) => {
            download_hy_mt_model(m, &progress_tx, &cancel).await?;
        }
    }

    Ok(detect_env_status())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk(name: &str) -> GithubAsset {
        GithubAsset {
            name: name.to_string(),
            browser_download_url: format!("https://example.com/{name}"),
        }
    }

    #[test]
    fn picks_modern_and_legacy_win_cuda_x64_assets() {
        let modern = vec![
            mk("whisper-bin-win-cpu-arm64.zip"),
            mk("whisper-bin-win-cuda-11.8.0-x64.zip"),
            mk("whisper-bin-win-cuda-12.4.0-x64.zip"),
            mk("whisper-bin-win-cuda-13.5-arm64.zip"),
        ];
        assert_eq!(
            pick_cuda_windows_asset(&modern).map(|a| a.name.as_str()),
            Some("whisper-bin-win-cuda-12.4.0-x64.zip")
        );

        let legacy = vec![
            mk("whisper-bin-x64.zip"),
            mk("whisper-cublas-11.8.0-bin-x64.zip"),
            mk("whisper-cublas-12.4.0-bin-x64.zip"),
        ];
        assert_eq!(
            pick_cuda_windows_asset(&legacy).map(|a| a.name.as_str()),
            Some("whisper-cublas-12.4.0-bin-x64.zip")
        );
    }

    #[test]
    fn picks_llama_win_cuda_and_cudart_assets() {
        let assets = vec![
            mk("cudart-llama-bin-win-cuda-11.7.1-x64.zip"),
            mk("cudart-llama-bin-win-cuda-12.4-x64.zip"),
            mk("llama-b5500-bin-win-cuda-11.7.1-x64.zip"),
            mk("llama-b5500-bin-win-cuda-12.4-x64.zip"),
            mk("llama-b5500-bin-win-vulkan-x64.zip"),
        ];
        let (bin, cudart) = pick_llama_cuda_assets(&assets).unwrap();
        assert_eq!(bin.name, "llama-b5500-bin-win-cuda-12.4-x64.zip");
        assert_eq!(
            cudart.map(|c| c.name.as_str()),
            Some("cudart-llama-bin-win-cuda-12.4-x64.zip")
        );
    }

    #[test]
    fn picks_cpu_whisper_and_vulkan_cpu_llama_assets() {
        let whisper_assets = vec![
            mk("whisper-bin-Win32.zip"),
            mk("whisper-bin-x64.zip"),
            mk("whisper-blas-bin-x64.zip"),
            mk("whisper-bin-win-cuda-12.4.0-x64.zip"),
        ];
        assert_eq!(
            pick_cpu_windows_asset(&whisper_assets).map(|a| a.name.as_str()),
            Some("whisper-blas-bin-x64.zip")
        );

        let llama_assets = vec![
            mk("llama-b5500-bin-win-cuda-12.4-x64.zip"),
            mk("llama-b5500-bin-win-vulkan-x64.zip"),
            mk("llama-b5500-bin-win-cpu-x64.zip"),
        ];
        assert_eq!(
            pick_llama_vulkan_asset(&llama_assets).map(|a| a.name.as_str()),
            Some("llama-b5500-bin-win-vulkan-x64.zip")
        );
        assert_eq!(
            pick_llama_cpu_asset(&llama_assets).map(|a| a.name.as_str()),
            Some("llama-b5500-bin-win-cpu-x64.zip")
        );
    }

    #[test]
    fn picks_ffmpeg_essentials_zip_asset() {
        let ffmpeg_assets = vec![
            mk("ffmpeg-7.1-full_build-shared.7z"),
            mk("ffmpeg-7.1-full_build.7z"),
            mk("ffmpeg-7.1-essentials_build.zip"),
            mk("ffmpeg-7.1-essentials_build.7z"),
        ];
        assert_eq!(
            pick_ffmpeg_windows_asset(&ffmpeg_assets).map(|a| a.name.as_str()),
            Some("ffmpeg-7.1-essentials_build.zip")
        );
    }
}
