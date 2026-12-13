use crate::models::{ConversionPreset, FileCategory, HardwareAccelerationMode, OutputType};
use crate::settings::SettingsStore;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct FfmpegEngine;

impl FfmpegEngine {
    pub fn find_ffmpeg(custom_path: &str) -> Option<PathBuf> {
        if !custom_path.trim().is_empty() {
            let p = PathBuf::from(custom_path.trim());
            if p.is_file() {
                return Some(p);
            }
            if p.is_dir() {
                let direct = p.join("ffmpeg.exe");
                if direct.is_file() {
                    return Some(direct);
                }
                let in_bin = p.join("bin").join("ffmpeg.exe");
                if in_bin.is_file() {
                    return Some(in_bin);
                }
            }
        }

        let mut candidates = Vec::new();
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("ffmpeg.exe"));
                candidates.push(dir.join("tools").join("ffmpeg.exe"));
            }
        }
        candidates.push(SettingsStore::tools_dir().join("ffmpeg.exe"));

        // Also check common C# AllConvert local appdata path so users share installed FFmpeg!
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            candidates.push(PathBuf::from(&local).join("AllConvert").join("tools").join("ffmpeg.exe"));
        }

        if let Some(found) = candidates.into_iter().find(|p| p.is_file()) {
            return Some(found);
        }

        // Check PATH
        if let Ok(path_var) = std::env::var("PATH") {
            for dir in std::env::split_paths(&path_var) {
                let exe = dir.join("ffmpeg.exe");
                if exe.is_file() {
                    return Some(exe);
                }
            }
        }

        None
    }

    pub fn build_args(
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        hw_accel: HardwareAccelerationMode,
    ) -> Vec<String> {
        let mut args = vec![
            "-y".to_string(),
            "-hide_banner".to_string(),
            "-loglevel".to_string(),
            "error".to_string(),
            "-progress".to_string(),
            "pipe:1".to_string(),
            "-i".to_string(),
            input_path.to_string_lossy().to_string(),
        ];

        match preset.output_type.category() {
            FileCategory::Audio => {
                args.push("-vn".to_string());
                // Audio filters (speed / pitch)
                let mut af = Vec::new();
                if (preset.audio_speed - 1.0).abs() > 0.01 {
                    let s = preset.audio_speed.clamp(0.5, 2.0);
                    af.push(format!("atempo={s:.3}"));
                }
                if preset.audio_pitch_semitones.abs() > 0.05 {
                    let factor = 2.0f32.powf(preset.audio_pitch_semitones / 12.0);
                    af.push(format!(
                        "asetrate=44100*{factor:.4},aresample=44100,atempo={:.4}",
                        (1.0 / factor).clamp(0.5, 2.0)
                    ));
                }
                if !af.is_empty() {
                    args.push("-af".to_string());
                    args.push(af.join(","));
                }

                let br = format!("{}k", preset.audio_bitrate_kbps.clamp(64, 320));
                match preset.output_type {
                    OutputType::Mp3 => {
                        args.extend(["-c:a".into(), "libmp3lame".into(), "-b:a".into(), br]);
                    }
                    OutputType::Flac => {
                        args.extend(["-c:a".into(), "flac".into()]);
                    }
                    OutputType::Wav => {
                        args.extend(["-c:a".into(), "pcm_s16le".into()]);
                    }
                    OutputType::Aac | OutputType::M4a => {
                        args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), br]);
                    }
                    OutputType::Ogg => {
                        args.extend(["-c:a".into(), "libvorbis".into(), "-b:a".into(), br]);
                    }
                    OutputType::Opus => {
                        args.extend(["-c:a".into(), "libopus".into(), "-b:a".into(), br]);
                    }
                    _ => {}
                }
            }
            FileCategory::Video | FileCategory::Image => {
                // Video or Animated GIF
                let mut vf = Vec::new();
                if (preset.scale_percent - 100.0).abs() > 0.1 && preset.scale_percent > 5.0 {
                    let f = preset.scale_percent / 100.0;
                    vf.push(format!("scale=trunc(iw*{f:.4}/2)*2:trunc(ih*{f:.4}/2)*2"));
                }
                match preset.rotation_degrees.rem_euclid(360) {
                    90 => vf.push("transpose=1".into()),
                    180 => vf.push("transpose=1,transpose=1".into()),
                    270 => vf.push("transpose=2".into()),
                    _ => {}
                }

                if preset.output_type == OutputType::Gif {
                    let fps = if preset.video_fps > 0 {
                        preset.video_fps.clamp(5, 30)
                    } else {
                        15
                    };
                    vf.push(format!("fps={fps}"));
                    vf.push("split[s0][s1];[s0]palettegen[p];[s1][p]paletteuse".into());
                    args.extend(["-vf".into(), vf.join(",")]);
                } else {
                    if !vf.is_empty() {
                        args.extend(["-vf".into(), vf.join(",")]);
                    }
                    if preset.video_fps > 0 {
                        args.extend(["-r".into(), preset.video_fps.to_string()]);
                    }
                    let vcodec = match preset.output_type {
                        OutputType::Webm => "libvpx-vp9",
                        _ => match hw_accel {
                            HardwareAccelerationMode::Nvenc => "h264_nvenc",
                            HardwareAccelerationMode::Amf => "h264_amf",
                            HardwareAccelerationMode::Qsv => "h264_qsv",
                            _ => "libx264",
                        },
                    };
                    args.extend(["-c:v".into(), vcodec.into()]);
                    if vcodec == "libx264" {
                        args.extend([
                            "-crf".into(),
                            preset.video_crf.clamp(14, 40).to_string(),
                            "-preset".into(),
                            "fast".into(),
                            "-pix_fmt".into(),
                            "yuv420p".into(),
                        ]);
                    }
                    if preset.enable_audio {
                        let acodec = if preset.output_type == OutputType::Webm {
                            "libopus"
                        } else {
                            "aac"
                        };
                        args.extend([
                            "-c:a".into(),
                            acodec.into(),
                            "-b:a".into(),
                            format!("{}k", preset.audio_bitrate_kbps.clamp(64, 320)),
                        ]);
                    } else {
                        args.push("-an".into());
                    }
                }
            }
            FileCategory::Document => {}
        }

        if !preset.custom_ffmpeg_args.trim().is_empty() {
            for tok in preset.custom_ffmpeg_args.split_whitespace() {
                args.push(tok.to_string());
            }
        }

        args.push(output_path.to_string_lossy().to_string());
        args
    }

    pub fn convert(
        ffmpeg_exe: &Path,
        input_path: &Path,
        output_path: &Path,
        preset: &ConversionPreset,
        hw_accel: HardwareAccelerationMode,
        cancel_flag: &AtomicBool,
        on_progress: &dyn Fn(f32),
    ) -> Result<(), String> {
        if let Some(parent) = output_path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }

        let total_secs = Self::probe_duration_secs(ffmpeg_exe, input_path).unwrap_or(0.0);
        let args = Self::build_args(input_path, output_path, preset, hw_accel);

        let mut cmd = Command::new(ffmpeg_exe);
        cmd.args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start FFmpeg: {e}"))?;

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if cancel_flag.load(Ordering::Relaxed) {
                    let _ = child.kill();
                    return Err("Canceled by user".to_string());
                }
                if let Some(us_str) = line.strip_prefix("out_time_us=") {
                    if let Ok(us) = us_str.trim().parse::<f64>() {
                        if total_secs > 0.1 {
                            let pct = ((us / 1_000_000.0) / total_secs).clamp(0.0, 0.99) as f32;
                            on_progress(pct);
                        }
                    }
                }
            }
        }

        let output = child.wait_with_output().map_err(|e| e.to_string())?;
        if output.status.success() {
            on_progress(1.0);
            Ok(())
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            Err(format!("FFmpeg error: {}", stderr.trim()))
        }
    }

    fn probe_duration_secs(ffmpeg_exe: &Path, input_path: &Path) -> Option<f64> {
        let mut cmd = Command::new(ffmpeg_exe);
        cmd.args(["-i", &input_path.to_string_lossy()])
            .stdout(Stdio::null())
            .stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let out = cmd.output().ok()?;
        let stderr = String::from_utf8_lossy(&out.stderr);
        for line in stderr.lines() {
            if let Some(idx) = line.find("Duration:") {
                let rest = &line[idx + 9..];
                let token = rest.split(',').next()?.trim();
                let parts: Vec<&str> = token.split(':').collect();
                if parts.len() == 3 {
                    let h: f64 = parts[0].parse().ok()?;
                    let m: f64 = parts[1].parse().ok()?;
                    let s: f64 = parts[2].parse().ok()?;
                    return Some(h * 3600.0 + m * 60.0 + s);
                }
            }
        }
        None
    }

    /// 1-click FFmpeg installer with live streaming progress callback `(progress_0_to_1, detail_text)`
    /// and instant cancellation via `cancel_flag`.
    pub fn download_ffmpeg_with_progress(
        cancel_flag: std::sync::Arc<AtomicBool>,
        on_progress: impl Fn(f32, String),
    ) -> Result<PathBuf, String> {
        let tools_dir = SettingsStore::tools_dir();
        std::fs::create_dir_all(&tools_dir).map_err(|e| e.to_string())?;
        let dest_exe = tools_dir.join("ffmpeg.exe");
        let run_id = uuid::Uuid::new_v4().simple().to_string();
        let zip_path = tools_dir.join(format!("ffmpeg_{run_id}.zip"));
        let extract_dir = tools_dir.join(format!("extract_{run_id}"));
        let tmp_exe = tools_dir.join(format!("ffmpeg_{run_id}.exe.tmp"));

        on_progress(0.01, "Connecting...".to_string());

        let ps_script = format!(
            "$ErrorActionPreference = 'Stop'; \
             Add-Type -AssemblyName System.Net.Http; \
             [Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12; \
             $mirrors = @( \
                 'https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-gpl.zip', \
                 'https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip', \
                 'https://github.com/BtbN/FFmpeg-Builds/releases/download/latest/ffmpeg-master-latest-win64-lgpl.zip' \
             ); \
             $zip = '{zip}'; \
             $ext = '{ext}'; \
             $tmpExe = '{tmp_exe}'; \
             $dest = '{dest}'; \
             $handler = New-Object System.Net.Http.HttpClientHandler; \
             $handler.AllowAutoRedirect = $true; \
             $client = New-Object System.Net.Http.HttpClient($handler); \
             $client.Timeout = [TimeSpan]::FromMinutes(15); \
             $client.DefaultRequestHeaders.UserAgent.ParseAdd('AllConvert-Rust/1.0'); \
             $round = 0; \
             $installed = $false; \
             try {{ \
                 while (-not $installed) {{ \
                     $round++; \
                     for ($mi = 0; $mi -lt $mirrors.Length; $mi++) {{ \
                         $url = $mirrors[$mi]; \
                         $mLabel = ('Mirror ' + ($mi + 1) + '/' + $mirrors.Length + ' (#' + $round + ')'); \
                         [Console]::WriteLine(('PROGRESS|0.02|' + $mLabel + '...')); \
                         $resp = $null; \
                         try {{ \
                             $resp = $client.GetAsync($url, [System.Net.Http.HttpCompletionOption]::ResponseHeadersRead).GetAwaiter().GetResult(); \
                             if (-not $resp.IsSuccessStatusCode) {{ \
                                 [Console]::WriteLine(('PROGRESS|0.02|' + $mLabel + ' HTTP ' + [int]$resp.StatusCode + ' -> switching...')); \
                                 $resp.Dispose(); \
                                 Start-Sleep -Milliseconds 800; \
                                 continue; \
                             }} \
                             $total = $resp.Content.Headers.ContentLength; \
                             $inStream = $resp.Content.ReadAsStreamAsync().GetAwaiter().GetResult(); \
                             $outStream = [System.IO.File]::Create($zip); \
                             $buf = New-Object byte[] 65536; \
                             $readTotal = [int64]0; \
                             $lastEmit = [DateTime]::UtcNow.AddSeconds(-1); \
                             try {{ \
                                 while (($n = $inStream.Read($buf, 0, $buf.Length)) -gt 0) {{ \
                                     $outStream.Write($buf, 0, $n); \
                                     $readTotal += $n; \
                                     $now = [DateTime]::UtcNow; \
                                     if (($now - $lastEmit).TotalMilliseconds -ge 150) {{ \
                                         $lastEmit = $now; \
                                         $dlMb = [math]::Round($readTotal / 1MB, 1); \
                                         if ($total -and $total -gt 0) {{ \
                                             $totMb = [math]::Round($total / 1MB, 1); \
                                             $pct = [math]::Min(0.85, ($readTotal / [double]$total) * 0.85); \
                                             [Console]::WriteLine(('PROGRESS|' + $pct.ToString('F3', [Globalization.CultureInfo]::InvariantCulture) + '|' + $mLabel + ' - ' + $dlMb + ' / ' + $totMb + ' MB')); \
                                         }} else {{ \
                                             [Console]::WriteLine(('PROGRESS|0.40|' + $mLabel + ' - ' + $dlMb + ' MB')); \
                                         }} \
                                     }} \
                                 }} \
                             }} finally {{ \
                                 $outStream.Dispose(); \
                                 $inStream.Dispose(); \
                                 $resp.Dispose(); \
                             }}; \
                             [Console]::WriteLine('STAGE|0.88|EXTRACTING'); \
                             if (Test-Path $ext) {{ Remove-Item -Recurse -Force $ext }}; \
                             Expand-Archive -Path $zip -DestinationPath $ext -Force; \
                             [Console]::WriteLine('STAGE|0.96|INSTALLING'); \
                             $ff = Get-ChildItem -Path $ext -Filter 'ffmpeg.exe' -Recurse | Select-Object -First 1; \
                             if (-not $ff) {{ throw 'ffmpeg.exe not found in archive' }}; \
                             Copy-Item -Path $ff.FullName -Destination $tmpExe -Force; \
                             Move-Item -Path $tmpExe -Destination $dest -Force; \
                             [Console]::WriteLine('STAGE|1.00|DONE'); \
                             $installed = $true; \
                             break; \
                         }} catch {{ \
                             if ($resp) {{ $resp.Dispose() }}; \
                             Remove-Item -Force $zip -ErrorAction SilentlyContinue; \
                             Remove-Item -Force $tmpExe -ErrorAction SilentlyContinue; \
                             Remove-Item -Recurse -Force $ext -ErrorAction SilentlyContinue; \
                             [Console]::WriteLine(('PROGRESS|0.02|' + $mLabel + ' failed -> next mirror...')); \
                             Start-Sleep -Milliseconds 1200; \
                         }} \
                     }} \
                     if (-not $installed) {{ Start-Sleep -Seconds 2 }} \
                 }} \
             }} finally {{ \
                 $client.Dispose(); \
                 Remove-Item -Force $zip -ErrorAction SilentlyContinue; \
                 Remove-Item -Force $tmpExe -ErrorAction SilentlyContinue; \
                 Remove-Item -Recurse -Force $ext -ErrorAction SilentlyContinue; \
             }}",
            zip = zip_path.display().to_string().replace('\'', "''"),
            ext = extract_dir.display().to_string().replace('\'', "''"),
            tmp_exe = tmp_exe.display().to_string().replace('\'', "''"),
            dest = dest_exe.display().to_string().replace('\'', "''"),
        );

        let mut cmd = Command::new("powershell");
        cmd.args([
            "-NoProfile",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps_script,
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let mut child = cmd
            .spawn()
            .map_err(|e| format!("Failed to start FFmpeg installer: {e}"))?;

        let child_pid = child.id();
        let done_flag = std::sync::Arc::new(AtomicBool::new(false));
        let cancel_watch = cancel_flag.clone();
        let done_watch = done_flag.clone();
        std::thread::spawn(move || {
            while !done_watch.load(Ordering::Relaxed) {
                if cancel_watch.load(Ordering::Relaxed) {
                    let mut kill = Command::new("taskkill");
                    kill.args(["/F", "/T", "/PID", &child_pid.to_string()]);
                    #[cfg(windows)]
                    kill.creation_flags(CREATE_NO_WINDOW);
                    let _ = kill.status();
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        });

        if let Some(stdout) = child.stdout.take() {
            let reader = BufReader::new(stdout);
            for line in reader.lines().map_while(Result::ok) {
                if cancel_flag.load(Ordering::Relaxed) {
                    break;
                }
                if let Some(rest) = line.strip_prefix("PROGRESS|") {
                    let mut parts = rest.splitn(2, '|');
                    if let (Some(p_str), Some(detail)) = (parts.next(), parts.next()) {
                        if let Ok(p) = p_str.parse::<f32>() {
                            on_progress(p.clamp(0.0, 0.99), detail.to_string());
                        }
                    }
                } else if let Some(rest) = line.strip_prefix("STAGE|") {
                    let mut parts = rest.splitn(2, '|');
                    if let (Some(p_str), Some(stage)) = (parts.next(), parts.next()) {
                        if let Ok(p) = p_str.parse::<f32>() {
                            on_progress(p.clamp(0.0, 1.0), stage.to_string());
                        }
                    }
                }
            }
        }

        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        done_flag.store(true, Ordering::Relaxed);

        if cancel_flag.load(Ordering::Relaxed) {
            let _ = std::fs::remove_file(&zip_path);
            let _ = std::fs::remove_file(&tmp_exe);
            let _ = std::fs::remove_dir_all(&extract_dir);
            return Err("CANCELED".to_string());
        }

        if out.status.success() && dest_exe.is_file() {
            on_progress(1.0, "DONE".to_string());
            Ok(dest_exe)
        } else {
            let err = String::from_utf8_lossy(&out.stderr);
            Err(format!("FFmpeg download failed: {}", err.trim()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_mp3_and_mp4_args_cleanly() {
        let mut p = ConversionPreset {
            output_type: OutputType::Mp3,
            audio_bitrate_kbps: 256,
            audio_speed: 1.25,
            ..Default::default()
        };
        let args = FfmpegEngine::build_args(
            Path::new("a.wav"),
            Path::new("a.mp3"),
            &p,
            HardwareAccelerationMode::Auto,
        );
        assert!(args.contains(&"libmp3lame".to_string()));
        assert!(args.contains(&"256k".to_string()));
        assert!(args.iter().any(|a| a.contains("atempo=1.250")));

        p.output_type = OutputType::Mp4;
        p.scale_percent = 50.0;
        let vargs = FfmpegEngine::build_args(
            Path::new("v.mov"),
            Path::new("v.mp4"),
            &p,
            HardwareAccelerationMode::Nvenc,
        );
        assert!(vargs.contains(&"h264_nvenc".to_string()));
        assert!(vargs.iter().any(|a| a.contains("scale=trunc")));
    }
}
