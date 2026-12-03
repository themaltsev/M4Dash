//! GitHub release checking and restart-gated Windows self-update.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        atomic::{AtomicBool, AtomicU8, Ordering},
        Mutex, OnceLock,
    },
    thread,
    time::Duration,
};
static UPDATE_READY: AtomicBool = AtomicBool::new(false);
static DOWNLOAD_PROGRESS: AtomicU8 = AtomicU8::new(u8::MAX);
const REPOSITORY: &str = "themaltsev/M4Dash";

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "state", content = "version", rename_all = "snake_case")]
pub enum UpdateStatus {
    Idle,
    Checking,
    Available(String),
    UpToDate,
    Downloading(String),
    Downloaded(String),
    Installing(String),
    Error,
}

#[derive(Clone, Debug)]
struct DownloadedInstaller {
    version: String,
    setup_path: PathBuf,
    install_dir: PathBuf,
}

static UPDATE_STATUS: OnceLock<Mutex<UpdateStatus>> = OnceLock::new();
static DOWNLOADED_INSTALLER: OnceLock<Mutex<Option<DownloadedInstaller>>> = OnceLock::new();

fn status_cell() -> &'static Mutex<UpdateStatus> {
    UPDATE_STATUS.get_or_init(|| Mutex::new(UpdateStatus::Idle))
}

fn installer_cell() -> &'static Mutex<Option<DownloadedInstaller>> {
    DOWNLOADED_INSTALLER.get_or_init(|| Mutex::new(None))
}

fn set_status(status: UpdateStatus) {
    if let Ok(mut current) = status_cell().lock() {
        *current = status;
    }
}

pub fn status() -> UpdateStatus {
    status_cell()
        .lock()
        .map(|status| status.clone())
        .unwrap_or(UpdateStatus::Error)
}

pub fn download_progress_pct() -> Option<u8> {
    let value = DOWNLOAD_PROGRESS.load(Ordering::Acquire);
    (value <= 100).then_some(value)
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

pub fn start_check() {
    launch_check();
}

pub fn check_now() {
    if matches!(
        status(),
        UpdateStatus::Checking
            | UpdateStatus::Available(_)
            | UpdateStatus::Downloading(_)
            | UpdateStatus::Downloaded(_)
            | UpdateStatus::Installing(_)
    ) {
        return;
    }
    launch_check();
}

pub fn restart_and_update() -> anyhow::Result<()> {
    let installer = installer_cell()
        .lock()
        .map_err(|_| anyhow::anyhow!("update state unavailable"))?
        .clone()
        .ok_or_else(|| anyhow::anyhow!("no downloaded update is ready"))?;
    if !installer.setup_path.is_file() {
        anyhow::bail!("downloaded installer is missing");
    }
    launch_installer_after_exit(&installer.setup_path, &installer.install_dir)?;
    set_status(UpdateStatus::Installing(installer.version));
    UPDATE_READY.store(true, Ordering::Release);
    Ok(())
}

fn launch_check() {
    set_status(UpdateStatus::Checking);
    let spawned = thread::Builder::new()
        .name("m4-update-check".into())
        .spawn(|| {
            let runtime = match tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
            {
                Ok(runtime) => runtime,
                Err(error) => {
                    tracing::warn!("Could not start update check: {error}");
                    return;
                }
            };
            if let Err(error) = runtime.block_on(check_and_offer()) {
                set_status(UpdateStatus::Error);
                tracing::warn!("Update check failed: {error:#}");
            }
        });
    if let Err(error) = spawned {
        set_status(UpdateStatus::Error);
        tracing::warn!("Could not start update check: {error}");
    }
}

pub fn update_ready() -> bool {
    UPDATE_READY.swap(false, Ordering::AcqRel)
}

async fn check_and_offer() -> anyhow::Result<()> {
    let client = reqwest::Client::builder()
        .user_agent(concat!("M4Dash/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(15))
        .build()?;
    let release: Release = client
        .get(format!(
            "https://api.github.com/repos/{REPOSITORY}/releases/latest"
        ))
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let latest = release.tag_name.trim_start_matches('v');
    let current = env!("CARGO_PKG_VERSION");
    if compare_versions(latest, current) <= 0 {
        set_status(UpdateStatus::UpToDate);
        return Ok(());
    }

    let installer_name = format!("M4Dash-Setup-{latest}-x64.exe");
    let installer = release
        .assets
        .iter()
        .find(|asset| asset.name == installer_name)
        .ok_or_else(|| anyhow::anyhow!("latest release has no Windows setup asset"))?;
    DOWNLOAD_PROGRESS.store(u8::MAX, Ordering::Release);
    set_status(UpdateStatus::Available(latest.to_owned()));
    set_status(UpdateStatus::Downloading(latest.to_owned()));

    let temp_dir = std::env::temp_dir();
    let setup_path = temp_dir.join(format!("M4Dash-Setup-{latest}-{}.exe", std::process::id()));
    let mut response = client
        .get(&installer.browser_download_url)
        .timeout(Duration::from_secs(300))
        .send()
        .await?
        .error_for_status()?;
    let content_length = response.content_length().filter(|length| *length > 0);
    if content_length.is_some() {
        DOWNLOAD_PROGRESS.store(0, Ordering::Release);
    }
    let mut bytes = Vec::with_capacity(content_length.unwrap_or(0).min(8 * 1024 * 1024) as usize);
    let mut received = 0u64;
    while let Some(chunk) = response.chunk().await? {
        received += chunk.len() as u64;
        bytes.extend_from_slice(&chunk);
        if let Some(total) = content_length {
            let progress = ((received.saturating_mul(100) / total).min(100)) as u8;
            DOWNLOAD_PROGRESS.store(progress, Ordering::Release);
        }
    }

    let checksum_name = format!("{installer_name}.sha256");
    if let Some(checksum) = release
        .assets
        .iter()
        .find(|asset| asset.name == checksum_name)
    {
        let expected = client
            .get(&checksum.browser_download_url)
            .timeout(Duration::from_secs(30))
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let actual = format!("{:x}", Sha256::digest(&bytes));
        if expected.len() != 64 || expected != actual {
            anyhow::bail!("setup SHA-256 verification failed");
        }
    }
    if bytes.len() < 64 * 1024 || !bytes.starts_with(b"MZ") {
        anyhow::bail!("downloaded setup is not a valid Windows executable");
    }
    fs::write(&setup_path, &bytes)?;

    let executable = std::env::current_exe()?;
    let current_dir = executable
        .parent()
        .ok_or_else(|| anyhow::anyhow!("application directory is unavailable"))?;
    let legacy_install_dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|path| path.join("Programs").join("M4 PC Monitor"));
    let install_dir = legacy_install_dir
        .as_deref()
        .filter(|legacy| {
            current_dir
                .to_string_lossy()
                .eq_ignore_ascii_case(&legacy.to_string_lossy())
        })
        .and_then(|_| {
            std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .map(|path| path.join("Programs").join("M4Dash"))
        })
        .unwrap_or_else(|| current_dir.to_path_buf());
    *installer_cell()
        .lock()
        .map_err(|_| anyhow::anyhow!("update state unavailable"))? = Some(DownloadedInstaller {
        version: latest.to_owned(),
        setup_path,
        install_dir,
    });
    set_status(UpdateStatus::Downloaded(latest.to_owned()));
    Ok(())
}

fn compare_versions(left: &str, right: &str) -> i32 {
    let parse = |value: &str| -> Vec<u64> {
        value
            .split('.')
            .map(|part| part.split('-').next().unwrap_or(part).parse().unwrap_or(0))
            .collect()
    };
    let left = parse(left);
    let right = parse(right);
    for index in 0..left.len().max(right.len()) {
        let a = *left.get(index).unwrap_or(&0);
        let b = *right.get(index).unwrap_or(&0);
        match a.cmp(&b) {
            std::cmp::Ordering::Less => return -1,
            std::cmp::Ordering::Greater => return 1,
            std::cmp::Ordering::Equal => {}
        }
    }
    0
}

fn ps_quote(value: &Path) -> String {
    value.to_string_lossy().replace('\'', "''")
}

fn launch_installer_after_exit(setup: &Path, install_dir: &Path) -> anyhow::Result<()> {
    let script = std::env::temp_dir().join(format!("M4Dash-Update-{}.ps1", std::process::id()));
    let script_contents = format!(
        r#"$ErrorActionPreference = 'Stop'
$pidToWait = {pid}
$setup = '{setup}'
$exe = '{exe}'
$installDir = '{install_dir}'
Add-Type -AssemblyName System.Windows.Forms
while (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue) {{ Start-Sleep -Milliseconds 350 }}
try {{
  $result = Start-Process -FilePath $setup -ArgumentList @('/S', "/D=$installDir") -Wait -PassThru
  if ($result.ExitCode -ne 0) {{ throw "Installer exited with code $($result.ExitCode)" }}
  Start-Process -FilePath $exe
}} catch {{
  [void][System.Windows.Forms.MessageBox]::Show("M4Dash update failed: $($_.Exception.Message)", 'M4Dash', 'OK', 'Error')
  Start-Process -FilePath $exe -ErrorAction SilentlyContinue
}}
Remove-Item -LiteralPath $setup -Force -ErrorAction SilentlyContinue
Remove-Item -LiteralPath $PSCommandPath -Force -ErrorAction SilentlyContinue
"#,
        pid = std::process::id(),
        setup = ps_quote(setup),
        exe = ps_quote(&install_dir.join("M4Dash.exe")),
        install_dir = ps_quote(install_dir),
    );
    fs::write(&script, script_contents)?;
    Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-WindowStyle",
            "Hidden",
            "-File",
        ])
        .arg(&script)
        .spawn()?;
    Ok(())
}
