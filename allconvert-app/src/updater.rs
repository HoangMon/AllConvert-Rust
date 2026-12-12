use allconvert_core::settings::SettingsStore;
use serde::Deserialize;
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const CURRENT_VERSION: &str = "v1.1.0R";
const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/HoangMon/AllConvert-Rust/releases/latest";

#[derive(Debug, Clone)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub notes: String,
    pub asset_name: String,
    pub download_url: String,
    pub asset_size_bytes: u64,
}

#[derive(Debug, Clone)]
pub enum UpdateCheckOutcome {
    UpToDate { latest_tag: String },
    UpdateAvailable(ReleaseInfo),
}

#[derive(Debug, Deserialize)]
struct GhRelease {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Debug, Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

/// Parses a semver-like tag (`v1.2.3`, `v1.0.4R`, `1.2.0-beta`) into numeric components.
pub fn parse_version_tuple(raw: &str) -> Vec<u32> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let mut parts = Vec::new();
    for seg in trimmed.split('.') {
        let digits: String = seg.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            break;
        }
        if let Ok(n) = digits.parse::<u32>() {
            parts.push(n);
        }
    }
    if parts.is_empty() {
        parts.push(0);
    }
    parts
}

/// Returns `true` when `remote` represents a strictly newer version than `current`.
pub fn is_newer_version(current: &str, remote: &str) -> bool {
    let a = parse_version_tuple(current);
    let b = parse_version_tuple(remote);
    let max_len = a.len().max(b.len());
    for i in 0..max_len {
        let va = *a.get(i).unwrap_or(&0);
        let vb = *b.get(i).unwrap_or(&0);
        if vb > va {
            return true;
        }
        if vb < va {
            return false;
        }
    }
    false
}

fn select_best_asset(assets: &[GhAsset]) -> Option<&GhAsset> {
    // 1. Prefer an .exe whose name contains "allconvert"
    if let Some(a) = assets.iter().find(|a| {
        let lower = a.name.to_ascii_lowercase();
        lower.ends_with(".exe") && lower.contains("allconvert")
    }) {
        return Some(a);
    }
    // 2. Any .exe asset
    if let Some(a) = assets
        .iter()
        .find(|a| a.name.to_ascii_lowercase().ends_with(".exe"))
    {
        return Some(a);
    }
    // 3. Archive (.zip or .rar) whose name contains "allconvert"
    if let Some(a) = assets.iter().find(|a| {
        let lower = a.name.to_ascii_lowercase();
        (lower.ends_with(".zip") || lower.ends_with(".rar")) && lower.contains("allconvert")
    }) {
        return Some(a);
    }
    // 4. Fallback: any .zip or .rar archive containing the release binary
    assets.iter().find(|a| {
        let lower = a.name.to_ascii_lowercase();
        lower.ends_with(".zip") || lower.ends_with(".rar")
    })
}

/// Queries the GitHub Releases API for the latest release of `HoangMon/AllConvert-Rust`.
pub fn check_latest_release() -> Result<UpdateCheckOutcome, String> {
    let ps = format!(
        "$ErrorActionPreference = 'Stop'; \
         [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         [Console]::OutputEncoding = [System.Text.Encoding]::UTF8; \
         $headers = @{{ 'User-Agent' = 'AllConvert-Rust/{CURRENT_VERSION}'; 'Accept' = 'application/vnd.github+json' }}; \
         $resp = Invoke-WebRequest -UseBasicParsing -Uri '{GITHUB_LATEST_RELEASE_API}' -Headers $headers -TimeoutSec 12; \
         [Console]::Out.Write($resp.Content)"
    );

    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to invoke update check: {e}"))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
        if stderr.contains("404") {
            return Ok(UpdateCheckOutcome::UpToDate {
                latest_tag: CURRENT_VERSION.to_string(),
            });
        }
        return Err(if stderr.is_empty() {
            "Unable to reach GitHub Releases.".to_string()
        } else {
            stderr.chars().take(240).collect()
        });
    }

    let body = String::from_utf8_lossy(&out.stdout);
    let release: GhRelease = serde_json::from_str(&body)
        .map_err(|e| format!("Invalid GitHub Releases JSON response: {e}"))?;

    if !is_newer_version(CURRENT_VERSION, &release.tag_name) {
        return Ok(UpdateCheckOutcome::UpToDate {
            latest_tag: release.tag_name,
        });
    }

    let asset = select_best_asset(&release.assets).ok_or_else(|| {
        format!(
            "Release {} found, but no .exe, .zip, or .rar asset is attached.",
            release.tag_name
        )
    })?;

    if !is_trusted_release_url(&asset.browser_download_url) {
        return Err("Blocked untrusted release download URL (must be HTTPS from GitHub).".to_string());
    }

    Ok(UpdateCheckOutcome::UpdateAvailable(ReleaseInfo {
        tag_name: release.tag_name,
        notes: release.body.unwrap_or_default().trim().to_string(),
        asset_name: asset.name.clone(),
        download_url: asset.browser_download_url.clone(),
        asset_size_bytes: asset.size,
    }))
}

fn is_trusted_release_url(url: &str) -> bool {
    let lower = url.trim().to_ascii_lowercase();
    lower.starts_with("https://github.com/hoangmon/allconvert-rust/")
        || lower.starts_with("https://objects.githubusercontent.com/")
        || lower.starts_with("https://release-assets.githubusercontent.com/")
}

/// Streams the latest release asset to `%LOCALAPPDATA%\AllConvertRust\updates\AllConvert-Rust-new.exe`,
/// reporting live progress `(0.0..=1.0, detail)` and verifying the PE `MZ` header before returning.
pub fn download_and_prepare_update<F>(release: &ReleaseInfo, on_progress: F) -> Result<PathBuf, String>
where
    F: Fn(f32, String),
{
    if !is_trusted_release_url(&release.download_url) {
        return Err("Blocked untrusted release download URL.".to_string());
    }
    let updates_dir = SettingsStore::app_data_dir().join("updates");
    std::fs::create_dir_all(&updates_dir)
        .map_err(|e| format!("Failed to create updates folder: {e}"))?;

    let unique = uuid::Uuid::new_v4().simple().to_string();
    let lower_name = release.asset_name.to_ascii_lowercase();
    let is_zip = lower_name.ends_with(".zip");
    let is_rar = lower_name.ends_with(".rar");
    let raw_download = updates_dir.join(if is_zip {
        format!("release_{unique}.zip")
    } else if is_rar {
        format!("release_{unique}.rar")
    } else {
        format!("release_{unique}.exe")
    });
    let staged_exe = updates_dir.join("AllConvert-Rust-new.exe");

    let url_esc = release.download_url.replace('\'', "''");
    let out_esc = raw_download.to_string_lossy().replace('\'', "''");

    let ps = format!(
        "$ErrorActionPreference = 'Stop'; \
         [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
         Add-Type -AssemblyName System.Net.Http; \
         $handler = New-Object System.Net.Http.HttpClientHandler; \
         $handler.AllowAutoRedirect = $true; \
         $client = New-Object System.Net.Http.HttpClient($handler); \
         $client.Timeout = [TimeSpan]::FromMinutes(10); \
         $client.DefaultRequestHeaders.UserAgent.ParseAdd('AllConvert-Rust/{CURRENT_VERSION}'); \
         $resp = $client.GetAsync('{url_esc}', [System.Net.Http.HttpCompletionOption]::ResponseHeadersRead).GetAwaiter().GetResult(); \
         $resp.EnsureSuccessStatusCode() | Out-Null; \
         $total = $resp.Content.Headers.ContentLength; \
         $inStream = $resp.Content.ReadAsStreamAsync().GetAwaiter().GetResult(); \
         $outStream = [System.IO.File]::Create('{out_esc}'); \
         $buf = New-Object byte[] 65536; $readTotal = [long]0; $lastEmit = [DateTime]::UtcNow; \
         try {{ \
           while (($n = $inStream.Read($buf, 0, $buf.Length)) -gt 0) {{ \
             $outStream.Write($buf, 0, $n); \
             $readTotal += $n; \
             $now = [DateTime]::UtcNow; \
             if (($now - $lastEmit).TotalMilliseconds -ge 120) {{ \
               $lastEmit = $now; \
               $mb = [Math]::Round($readTotal / 1MB, 1); \
               if ($total -and $total -gt 0) {{ \
                 $tmb = [Math]::Round($total / 1MB, 1); \
                 $pct = [Math]::Min(0.96, ($readTotal / [double]$total) * 0.96); \
                 Write-Output ('PCT|' + $pct.ToString('0.000', [Globalization.CultureInfo]::InvariantCulture) + '|' + $mb + ' / ' + $tmb + ' MB'); \
               }} else {{ \
                 Write-Output ('PCT|0.400|' + $mb + ' MB'); \
               }} \
             }} \
           }} \
         }} finally {{ \
           $outStream.Dispose(); $inStream.Dispose(); $resp.Dispose(); $client.Dispose(); \
         }}; \
         Write-Output 'PCT|0.970|VERIFYING'"
    );

    let mut cmd = Command::new("powershell");
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &ps])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Failed to start update downloader: {e}"))?;

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(rest) = line.strip_prefix("PCT|") {
                let mut parts = rest.splitn(2, '|');
                let pct = parts
                    .next()
                    .and_then(|s| s.parse::<f32>().ok())
                    .unwrap_or(0.0);
                let detail = parts.next().unwrap_or("").to_string();
                on_progress(pct.clamp(0.0, 1.0), detail);
            }
        }
    }

    let status = child
        .wait()
        .map_err(|e| format!("Update download process failed: {e}"))?;

    if !status.success() {
        let mut err_buf = String::new();
        if let Some(mut se) = child.stderr.take() {
            let _ = se.read_to_string(&mut err_buf);
        }
        let _ = std::fs::remove_file(&raw_download);
        return Err(if err_buf.trim().is_empty() {
            "Download failed.".to_string()
        } else {
            err_buf.trim().chars().take(260).collect()
        });
    }

    let candidate_exe = if is_zip || is_rar {
        let extract_dir = updates_dir.join(format!("extract_{unique}"));
        let _ = std::fs::create_dir_all(&extract_dir);
        let extract_res = if is_zip {
            extract_zip_archive(&raw_download, &extract_dir)
        } else {
            extract_rar_archive(&raw_download, &extract_dir)
        };
        let _ = std::fs::remove_file(&raw_download);
        extract_res?;

        let found = find_exe_recursive(&extract_dir)
            .ok_or_else(|| "Update archive does not contain an .exe file.".to_string())?;
        // Guard against archive path traversal (Zip Slip / symlink escape)
        let canon_dir = std::fs::canonicalize(&extract_dir)
            .map_err(|e| format!("Failed to resolve extract directory: {e}"))?;
        let canon_found = std::fs::canonicalize(&found)
            .map_err(|e| format!("Failed to resolve extracted executable: {e}"))?;
        if !canon_found.starts_with(&canon_dir) {
            let _ = std::fs::remove_dir_all(&extract_dir);
            return Err("Blocked unsafe archive path outside extraction directory.".to_string());
        }
        std::fs::copy(&canon_found, &staged_exe)
            .map_err(|e| format!("Failed to stage extracted executable: {e}"))?;
        let _ = std::fs::remove_dir_all(&extract_dir);
        staged_exe
    } else {
        if staged_exe.exists() {
            let _ = std::fs::remove_file(&staged_exe);
        }
        std::fs::rename(&raw_download, &staged_exe)
            .or_else(|_| {
                std::fs::copy(&raw_download, &staged_exe)?;
                let _ = std::fs::remove_file(&raw_download);
                Ok::<(), std::io::Error>(())
            })
            .map_err(|e| format!("Failed to stage downloaded executable: {e}"))?;
        staged_exe
    };

    verify_windows_pe(&candidate_exe)?;
    on_progress(1.0, "READY".to_string());
    Ok(candidate_exe)
}

fn extract_zip_archive(zip_path: &Path, extract_dir: &Path) -> Result<(), String> {
    let zip_esc = zip_path.to_string_lossy().replace('\'', "''");
    let ext_esc = extract_dir.to_string_lossy().replace('\'', "''");
    let extract_ps = format!(
        "$ErrorActionPreference = 'Stop'; \
         Expand-Archive -LiteralPath '{zip_esc}' -DestinationPath '{ext_esc}' -Force"
    );
    let mut cmd = Command::new("powershell");
    cmd.args([
        "-NoProfile",
        "-ExecutionPolicy",
        "Bypass",
        "-Command",
        &extract_ps,
    ]);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    let out = cmd
        .output()
        .map_err(|e| format!("Failed to extract update .zip: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Failed to extract update .zip: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

/// Extracts a `.rar` release archive using Windows 11 native `tar.exe` (libarchive),
/// with automatic fallback to `UnRAR.exe`, `WinRAR.exe`, or `7z.exe`.
fn extract_rar_archive(rar_path: &Path, extract_dir: &Path) -> Result<(), String> {
    // 1. Try Windows 11 built-in tar.exe (supports RAR via libarchive)
    {
        let mut cmd = Command::new("tar");
        cmd.arg("-xf").arg(rar_path).arg("-C").arg(extract_dir);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        if let Ok(out) = cmd.output() {
            if out.status.success() && find_exe_recursive(extract_dir).is_some() {
                return Ok(());
            }
        }
    }

    // 2. Fallback: UnRAR / WinRAR
    let rar_tools = [
        PathBuf::from("unrar.exe"),
        PathBuf::from("WinRAR.exe"),
        PathBuf::from(r"C:\Program Files\WinRAR\UnRAR.exe"),
        PathBuf::from(r"C:\Program Files\WinRAR\WinRAR.exe"),
        PathBuf::from(r"C:\Program Files (x86)\WinRAR\UnRAR.exe"),
        PathBuf::from(r"C:\Program Files (x86)\WinRAR\WinRAR.exe"),
    ];
    for tool in &rar_tools {
        if tool.components().count() > 1 && !tool.exists() {
            continue;
        }
        let mut cmd = Command::new(tool);
        cmd.arg("x").arg("-y").arg(rar_path).arg(extract_dir);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        if let Ok(out) = cmd.output() {
            if out.status.success() && find_exe_recursive(extract_dir).is_some() {
                return Ok(());
            }
        }
    }

    // 3. Fallback: 7-Zip
    let seven_zip_tools = [
        PathBuf::from("7z.exe"),
        PathBuf::from(r"C:\Program Files\7-Zip\7z.exe"),
        PathBuf::from(r"C:\Program Files (x86)\7-Zip\7z.exe"),
    ];
    for tool in &seven_zip_tools {
        if tool.components().count() > 1 && !tool.exists() {
            continue;
        }
        let mut cmd = Command::new(tool);
        cmd.arg("x")
            .arg("-y")
            .arg(format!("-o{}", extract_dir.display()))
            .arg(rar_path);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        if let Ok(out) = cmd.output() {
            if out.status.success() && find_exe_recursive(extract_dir).is_some() {
                return Ok(());
            }
        }
    }

    Err(
        "Failed to extract .rar update archive (Windows tar.exe, WinRAR, and 7-Zip all failed or were not found)."
            .to_string(),
    )
}

fn find_exe_recursive(dir: &Path) -> Option<PathBuf> {
    let entries = std::fs::read_dir(dir).ok()?;
    let mut fallback = None;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if let Some(found) = find_exe_recursive(&path) {
                return Some(found);
            }
        } else if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
            let lower = name.to_ascii_lowercase();
            if lower == "allconvert-rust.exe" {
                return Some(path);
            }
            if lower.ends_with(".exe") && fallback.is_none() {
                fallback = Some(path);
            }
        }
    }
    fallback
}

fn verify_windows_pe(path: &Path) -> Result<(), String> {
    let meta = std::fs::metadata(path)
        .map_err(|e| format!("Cannot read downloaded update file: {e}"))?;
    if meta.len() < 512 * 1024 {
        return Err(format!(
            "Downloaded file is too small ({} bytes); aborting overwrite.",
            meta.len()
        ));
    }
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("Failed to open downloaded file: {e}"))?;
    let mut header = [0u8; 2];
    file.read_exact(&mut header)
        .map_err(|e| format!("Failed to read file header: {e}"))?;
    if &header != b"MZ" {
        return Err("Downloaded file is not a valid Windows executable (missing MZ header).".to_string());
    }
    Ok(())
}

/// Atomically replaces the currently running executable on Windows using NTFS live rename
/// (`AllConvert-Rust.exe` -> `AllConvert-Rust.exe.old`, then copies `new_exe` into place)
/// and immediately spawns the updated binary with `--after-update-pid <pid> --updated <tag>`.
///
/// If copying fails for any reason, automatically rolls back the rename so the app is never broken.
pub fn apply_update_and_relaunch(new_exe: &Path, new_tag: &str) -> Result<(), String> {
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Failed to locate current executable: {e}"))?;
    let backup_exe = backup_path_for(&current_exe);

    // Clear any stale backup from a previous update
    if backup_exe.exists() {
        let _ = std::fs::remove_file(&backup_exe);
    }

    // 1. Windows NTFS allows renaming a running .exe; this immediately frees `current_exe`
    std::fs::rename(&current_exe, &backup_exe).map_err(|e| {
        format!(
            "Cannot rename current executable (check folder write permissions): {e}"
        )
    })?;

    // 2. Copy the verified new executable into `current_exe`; roll back on any failure
    if let Err(e) = std::fs::copy(new_exe, &current_exe) {
        let _ = std::fs::rename(&backup_exe, &current_exe);
        return Err(format!("Failed to write updated executable: {e}"));
    }

    // 3. Clean up staged file and IPC token so the new process becomes primary immediately
    let _ = std::fs::remove_file(new_exe);
    let _ = std::fs::remove_file(SettingsStore::app_data_dir().join("ipc.token"));

    // 4. Launch the newly updated executable directly
    let current_pid = std::process::id().to_string();
    Command::new(&current_exe)
        .args(["--after-update-pid", &current_pid, "--updated", new_tag])
        .spawn()
        .map_err(|e| format!("Updated successfully, but failed to restart app: {e}"))?;

    Ok(())
}

/// Waits briefly for the old process PID to exit after an in-place self-update,
/// then deletes the temporary `.old` backup executable.
pub fn finish_post_update_cleanup(old_pid: Option<u32>) {
    if let Some(pid) = old_pid {
        wait_for_pid_exit(pid, std::time::Duration::from_secs(5));
    }
    if let Ok(current_exe) = std::env::current_exe() {
        let backup_exe = backup_path_for(&current_exe);
        if backup_exe.exists() {
            for _ in 0..10 {
                if std::fs::remove_file(&backup_exe).is_ok() || !backup_exe.exists() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(120));
            }
        }
    }
}

fn backup_path_for(exe: &Path) -> PathBuf {
    let mut os = exe.as_os_str().to_os_string();
    os.push(".old");
    PathBuf::from(os)
}

fn wait_for_pid_exit(pid: u32, max_wait: std::time::Duration) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::CloseHandle;
        use windows_sys::Win32::System::Threading::{
            OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE,
        };
        unsafe {
            let handle = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
            if !handle.is_null() {
                let _ = WaitForSingleObject(handle, max_wait.as_millis() as u32);
                CloseHandle(handle);
            }
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (pid, max_wait);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_cleanly() {
        assert!(is_newer_version("1.0.0", "v1.0.1"));
        assert!(is_newer_version("1.0.0", "v1.1.0"));
        assert!(is_newer_version("1.0.4", "v1.0.5R"));
        assert!(is_newer_version("1.0.9", "v2.0.0"));
        assert!(!is_newer_version("1.0.0", "v1.0.0"));
        assert!(!is_newer_version("1.2.0", "v1.1.9"));
    }
}
