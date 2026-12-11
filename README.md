# AllConvert Rust

Ultra-fast, lightweight native Windows file converter written in **Rust** (`eframe` / `egui`), featuring a **PDF Resize & Compress** engine, **Multi-Format Image/Video/Audio** conversion, **Preset Studio**, and a **Global `Ctrl + Drag` Radial Donut Wheel Copyright https://github.com/HoangMon/AllConvert**.

## Highlights

- **Tiny Native Binary (~5.9 MB):** Compiled with `opt-level = 3`, fat LTO, and stripped symbols — zero .NET/Electron runtime overhead.
- **Native Image Engine:** Parallel conversion between `PNG, JPG, WEBP, BMP, TIFF, GIF, ICO` (multi-size 16–256px), Lanczos3 scaling, rotation, and quality control.
- **PDF Resize, Compress & Render:**
  - Image / Text → PDF
  - PDF → PDF page resize (`A4, A5, A3, Letter, Legal, Custom mm, Scale %`) preserving vector sharpness + Flate & embedded JPEG compression
  - PDF → Image via native `pdfium.dll` (no Ghostscript required)
- **Video & Audio (FFmpeg):** MP4 (`H.264 / NVENC / AMF / QSV`), MKV, WEBM, AVI, 2-pass GIF, MP3, FLAC, WAV, AAC, OGG, OPUS, M4A + 1-click FFmpeg installer.
- **Global `Ctrl + Drag` Radial Donut Wheel:** Hold `Ctrl` and drag any file anywhere in Windows Explorer/Desktop to pop up a borderless transparent radial wheel right at the cursor (`Tab` or Mouse Wheel to flip faces, `Esc` to close).
- **Customizable Radial Wheel & Live Sync:** Add/remove/reorder faces and slices in Settings with live preview and continuous two-way sync with Preset Studio.
- **Preset Protection & Queue Control:** Star presets to lock against accidental deletion; multi-select queue deletion (`Delete` key) and single-item removal.
- **Windows Integration:** Zero-admin Explorer right-click context menu (`HKCU`), Start with Windows (`--startup`), bilingual **Tiếng Việt / English**, and WCAG AA Light/Dark themes.
## Compare C# (.NET) versus Rust Native performance result
```text
.exe file size (smaller = better)
C# (.NET 8)  ████████████████████████████████████████  89.05 MB
Rust Native  ███                                        7.56 MB  (11.8x smaller)

Window startup time (lower = better)
C# (.NET 8)  ████████████████████████████████████████  549 ms
Rust Native  ██                                         30 ms    (18.3x faster)

Physical RAM used by background processes (Working Set) (lower is better)
C# (.NET 8)  ████████████████████████████████████████  141.7 MB
Rust Native  █                                           5.1 MB  (27.8x smaller)

E2E conversion: PNG 2400x1600 -> WEBP lossy (lower = better)
C# (.NET 8)  ████████████████████████████████████████  1,297 ms  (178.5 KB)
Rust Native  ███████████████                             498 ms  (178.5 KB, 2.6x faster)

E2E conversion: PNG 2400x1600 -> PDF A4 (lower = better)
C# (.NET 8)  ████████████████████████████████████████  1,325 ms  (503.3 KB)
Rust Native  ██████████                                  318 ms  (427.6 KB, 4.2x faster)
```
Benchmark result:
[BENCHMARK.md](https://github.com/HoangMon/AllConvert-Rust/blob/main/BENCHMARK.md)

[TEST_CASE.md]([https://github.com/HoangMon/AllConvert-Rust/blob/main/BENCHMARK.md](https://github.com/HoangMon/AllConvert-Rust/blob/main/TEST_CASES.md))

## Build from Source
```powershell
cargo test --workspace
cargo build --release
```

The optimized binary will be generated at `target/release/AllConvert-Rust.exe`.

## License

MIT
