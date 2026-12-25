# AllConvert Rust (`v1.1.1R`)

Ultra-fast, lightweight native Windows file converter written in **Rust**, featuring a **PDF Resize & Compress** engine, **Multi-Format Image/RAW/PSD/Video/Audio** conversion, **Preset Studio**, **Global `Ctrl + Drag` Radial Donut Wheel**, and **GitHub Releases Auto-Updater**.  
Copyright: https://github.com/HoangMon/AllConvert  
Website: https://hoangmon.github.io/AllConvert-Rust/

## Highlights

- **Portable Native Binary (`11.42 MB`, Zero Dependencies):** Compiled with `opt-level = 3`, `fat LTO`, stripped symbols, and `+crt-static` — zero `.NET`, zero `Electron`, and zero `VCRUNTIME140.dll` required.
- **Triple-Tier Graphics Compatibility:** Launches on native OpenGL (`glow`) for `31 ms` warm startup & `5.2 MB` idle RAM, with automatic fallback to compiled **DirectX 12 (`wgpu/dx12` FXC)** and **Microsoft WARP** so it runs cleanly on Qualcomm Adreno (Windows on ARM64) and Windows 10/11 VMs.
- **Native Image & Rare Format Engine:** Parallel conversion across `PNG, JPG, WEBP` (static Google `libwebp` lossy `1..99` & lossless `100`), `BMP, TIFF, GIF, ICO` (multi-size `16–256px`), plus pure-Rust `PSD`, 400+ Camera `RAW` (`CR2/NEF/ARW/DNG`), `HEIC/AVIF`, `EXR/HDR`, `QOI/TGA`, Lanczos3 scaling, and rotation.
- **PDF Resize, Compress & Render:**
  - Image / TXT / Markdown → PDF
  - PDF → PDF page resize (`A4, A5, A3, Letter, Legal, Custom mm, Scale %`) preserving vector sharpness + Flate & embedded JPEG compression
  - PDF → Image via native `pdfium.dll` (zero Ghostscript required), with an optional cancellable 3-mirror installer or external file/folder picker
- **Video & Audio (FFmpeg):** `MP4` (`H.264 / NVENC / AMF / QSV`), `MKV, WEBM, AVI, MOV`, 2-pass `GIF`, `MP3, FLAC, WAV, AAC, OGG, OPUS, M4A` + cancellable 3-mirror FFmpeg installer, startup auto-download toggle, and external `ffmpeg.exe` picker.
- **Global `Ctrl + Drag` Radial Donut Wheel:** Hold `Ctrl` and drag any file from Windows Explorer or Desktop (ignores browsers, text selection, and file dialogs) to summon a borderless circular radial wheel right at the cursor — live center progress ring, drag into center hub to cancel, `Tab` or Mouse Wheel to flip faces, `Esc` to close. Works identically on the embedded Convert wheel.
- **Customizable Radial Wheel & Live Sync:** Add/remove/rename faces and slices in Settings with live preview and continuous two-way sync with Preset Studio.
- **Zero-Admin Explorer Integration & Single-Instance IPC:** Per-extension Explorer right-click context menu under `HKCU` (no Admin needed), token-authenticated localhost IPC (`127.0.0.1:47921`) that batches multi-file Explorer selections into a single queue window, and System Tray background residency (`--startup`).
- **Auto-Updater & Crash Telemetry:** Automatically checks GitHub Releases (`.exe` / `.zip` / `.rar`), verifies HTTPS origin & PE `MZ` header, self-replaces atomically via NTFS live rename, and restarts with a completion notice. Includes `FreezeWatchdog` and 1-click pre-filled GitHub Issue reporting (`crash.log`).
- **Preset Protection & Bilingual UI:** Star presets to lock against accidental deletion; multi-select queue deletion; complete **Tiếng Việt / English** parity and WCAG AA Light/Dark themes.

## Performance Comparison: C# (.NET 8 WPF) vs. AllConvert Rust (`v1.1.1R`)

```text
.exe file size (smaller = better)
C# (.NET 8)  ████████████████████████████████████████  89.05 MB
Rust Native  █████                                     11.42 MB  (7.8x smaller)

Warm window startup time (lower = better)
C# (.NET 8)  ████████████████████████████████████████  556 ms
Rust Native  ██                                         31 ms    (17.9x faster)

Cold window startup time (lower = better)
C# (.NET 8)  ████████████████████████████████████████  2,442 ms
Rust Native  █████                                       331 ms  (7.4x faster)

Background physical RAM (WorkingSet, lower = better)
C# (.NET 8)  ████████████████████████████████████████  146.1 MB
Rust Native  █                                           5.2 MB  (28.1x lower)

E2E conversion: PNG 2400x1600 -> JPG (lower = better)
C# (.NET 8)  ████████████████████████████████████████  1,419 ms  (231.2 KB)
Rust Native  █████████                                   312 ms  (209.9 KB, 4.55x faster)

E2E conversion: PNG 2400x1600 -> PDF A4 (lower = better)
C# (.NET 8)  ████████████████████████████████████████  1,344 ms  (212.9 KB)
Rust Native  █████████                                   314 ms  (192.4 KB, 4.28x faster)

E2E conversion: PNG 2400x1600 -> WEBP lossy Q=85 (lower = better)
C# (.NET 8)  ████████████████████████████████████████  1,270 ms  (55.6 KB)
Rust Native  ███████████████                             468 ms  (55.6 KB, 2.71x faster)
```

## Documentation & Reports

- **Project Website:** https://hoangmon.github.io/AllConvert-Rust/
- **System Analysis & Design (SAD):** [SAD_DOCUMENTATION.md](https://github.com/HoangMon/AllConvert-Rust/blob/main/SAD_DOCUMENTATION.md)
- **Empirical Benchmark Report:** [BENCHMARK.md](https://github.com/HoangMon/AllConvert-Rust/blob/main/BENCHMARK.md)
- **50 Functional & E2E Test Cases (`59/59` Cargo tests PASS):** [TEST_CASES.md](https://github.com/HoangMon/AllConvert-Rust/blob/main/TEST_CASES.md)

## Build from Source

```powershell
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release
```

The optimized binary will be generated at `target/release/AllConvert-Rust.exe`.

## License

MIT
