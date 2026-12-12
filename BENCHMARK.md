# Empirical Performance Evaluation: Native Rust Architecture vs. Managed .NET 8 (C# WPF) for a Windows Desktop File Conversion Utility

**Systems Under Test:** AllConvert Rust (`v1.1.0R`, Static CRT + Dual Graphics Backend + Authenticated IPC + NTFS Self-Updater) and AllConvert C# (`v2.3`, `.NET 8 WPF`)  
**Evaluation Date:** December 12, 2026  

---

## Abstract

This report presents an empirical comparative evaluation of two architectural implementations of the same Windows x64 desktop multimedia file conversion utility: a managed-runtime baseline built with **C# / .NET 8 WPF** and a native, garbage-collection-free reimplementation written in **Rust** (`eframe`/`egui` with primary OpenGL `glow` and automatic DirectX 12/WARP `wgpu` fallback, statically linked CRT `+crt-static`, native System Tray, non-blocking file pickers, authenticated single-instance IPC, and GitHub Releases NTFS live self-updater). The evaluation examines four core systems metrics: distribution footprint, startup latency, background resident memory consumption, and end-to-end (E2E) file conversion latency and compression parity across representative image and PDF workloads. Measurements conducted on identical hardware and standardized test fixtures demonstrate that the Rust implementation reduces executable size by **8.2×** (`10.91 MB` vs. `89.05 MB`, zero VC++ Redistributable required), decreases cold startup latency by **10.4×** (`339 ms` vs. `3,528 ms`) and warm startup latency by **18.3×** (`30 ms` vs. `548 ms`; overall mean `133 ms` vs. `1,541 ms`, **11.6× faster**), lowers background physical resident memory (`WorkingSet`) by **29.0×** (`5.1 MB` vs. `148.1 MB`) while keeping the OpenGL context active, and accelerates E2E conversion tasks by **2.8× to 4.5×** with identical or superior compression efficiency.

---

## 1. Introduction and Research Objectives

Desktop utility applications—particularly tools integrated into the Windows Explorer context menu and global drag-and-drop workflows (`Ctrl + Drag`)—exhibit bursty, short-lived invocation patterns alongside extended background residency. Under these usage characteristics, distribution size, startup latency, cross-machine portability (including virtualized Windows 10/11 environments), and idle physical memory footprint directly determine perceived responsiveness and system overhead.

This evaluation addresses four quantitative Research Questions (RQs):

- **RQ1 (Distribution Footprint & Portability):** To what extent does replacing a self-contained `.NET 8` single-file deployment with a statically linked Rust native binary (`+crt-static`, `fat LTO`, dual `glow` + `wgpu` backends) reduce package size while eliminating external runtime dependencies (`VCRUNTIME140.dll`)?
- **RQ2 (Startup Latency):** How do true cold-start (Run #1) and warm-start (Runs #2–#3) GUI launch latencies compare between the native Rust application and the .NET 8 WPF baseline?
- **RQ3 (Background Memory Footprint):** While retaining an active `egui`/`glow` OpenGL context for instantaneous wakeup, how do physical resident memory (`WorkingSet`) and virtual commit (`PrivateMemory`) compare against WPF?
- **RQ4 (End-to-End Throughput & Compression Parity):** How do E2E conversion latency and output file sizes compare between the native Rust engines (`image`, `libwebp`, `lopdf`) and the C# engines (`Magick.NET`, `PDFsharp`) on identical inputs?

---

## 2. Experimental Setup and Methodology

### 2.1. Hardware and Software Environment

All measurements were executed sequentially on the same workstation under idle background conditions:

| Component | Specification |
|---|---|
| **Processor (CPU)** | 11th Gen Intel(R) Core(TM) i7-11800H @ 2.30 GHz (8 physical cores / 16 threads) |
| **System Memory (RAM)** | 15.6 GB |
| **Operating System** | Microsoft Windows 11 Pro (x64) |
| **Baseline System (C#)** | `publish/AllConvert.exe` — `.NET 8.0`, `win-x64`, `SelfContained=true`, `PublishSingleFile=true`, `WPF`, `Magick.NET`, `PDFsharp`, `PDFtoImage` |
| **Evaluated System (Rust)** | `allconvert-rust/release/AllConvert-Rust.exe` — `rustc 1.100.1`, `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`, `+crt-static`, `eframe/egui 0.31` (`glow` + `wgpu` DX12/WARP fallback), `image 0.25`, `libwebp` (`webp 0.3`), `lopdf 0.34`, `psd 0.3`, `rawloader 0.37` |

### 2.2. Test Fixture and Measurement Protocol

- **Standardized Test Fixture:** A synthetic `2400 × 1600 px` PNG image (`625.3 KB`) combining a smooth linear color gradient with 40 high-contrast vector ellipses to exercise both smooth chroma compression and sharp edge preservation.
- **Startup Latency & Resident Memory Protocol:** Executed over $N = 3$ consecutive runs per binary (capturing both cold-cache Run #1 and warm-cache Runs #2–#3). Startup latency was recorded using `System.Diagnostics.Stopwatch` from `Start-Process` invocation until the GUI window became available (`MainWindowHandle != 0`, polled at `15 ms` intervals). Each process was then held idle for `1,500 ms` to allow initialization and background memory trimming to settle before sampling `WorkingSet64` (physical resident memory) and `PrivateMemorySize64` (private virtual commit), followed by clean termination and a `400 ms` cooldown interval.
- **End-to-End (E2E) Conversion Protocol:** Each application was invoked via its native CLI interface (`--conversion-preset` for C#, `--convert` for Rust) on isolated copies of the fixture across three representative workloads: `PNG → JPG`, `PNG → WEBP (lossy, Q = 85)`, and `PNG → PDF (A4)`. E2E latency measured total wall-clock time from process launch until the output file appeared and stabilized in size on disk.

---

## 3. Experimental Results

### 3.1. Distribution Footprint and Zero-Dependency Portability (RQ1)

| Distribution Artifact | AllConvert C# (.NET 8) | AllConvert Rust | Improvement Factor |
|---|---:|---:|---|
| Primary Executable (`.exe`) | `89.05 MB` | **`10.91 MB`** *(includes `libwebp`, `PSD`, `RAW`, `EXR`, `+crt-static`, `glow` + `wgpu`, System Tray, IPC & Auto-Updater)* | **8.2× smaller (-87.7%)** |
| Full Bundle with PDFium (`PDF → Image`) | `89.05 MB` *(embedded)* | **`17.80 MB`** *(`10.91 MB` + `6.89 MB`)* | **5.0× smaller (-80.0%)** |

Static CRT linking (`+crt-static`) eliminates `VCRUNTIME140.dll` and `api-ms-win-crt-*.dll` imports (verified via `objdump -p`), leaving only built-in Windows OS DLLs. Combined with the dual `glow` + `wgpu` (DX12/WARP) renderer, the single executable launches natively on clean Windows 10/11 machines and GPU-less virtual machines without requiring Visual C++ Redistributable.

### 3.2. Startup Latency and Resident Memory (RQ2 & RQ3)

| Metric ($N = 3$) | AllConvert C# (.NET 8 WPF) | AllConvert Rust (`egui`/`glow` + `wgpu`) | Comparison |
|---|---:|---:|---|
| Window Startup — Individual Runs | `3,528 / 561 / 535 ms` *(warm mean `548 ms`)* | **`339 / 30 / 31 ms`** *(warm mean `30 ms`)* | **10.4× faster cold**; **18.3× faster warm** |
| **Window Startup — Overall Mean ($N = 3$)** | `1,541 ms` | **`133 ms`** | **11.6× faster (-91.4%)** |
| **Physical Resident RAM (`WorkingSet`)** | `148.1 MB` | **`5.1 MB`** | **29.0× lower (-96.6%)** |
| Private Virtual Commit (`PrivateMemory`) | **`72.0 MB`** | `88.7 MB` | Rust `+16.7 MB` *(OpenGL driver commit)* |

### 3.3. End-to-End Conversion Performance and Compression Parity (RQ4)

| Workload (`2400 × 1600 PNG`, `625.3 KB`) | AllConvert C# (Latency / Output Size) | AllConvert Rust (Latency / Output Size) | Speedup & Compression Comparison |
|---|---:|---:|---|
| **PNG → JPG** (`To Jpg`) | `1,422 ms` / `231.2 KB` | **`315 ms`** / **`209.9 KB`** | **4.51× faster**; `9.2%` smaller output |
| **PNG → WEBP** (`To Webp`, lossy `Q = 85`) | `1,331 ms` / `55.6 KB` | **`482 ms`** / **`55.6 KB`** | **2.76× faster**; exact compression parity (`0%` delta) |
| **PNG → PDF** (`To Pdf`, A4) | `1,337 ms` / `212.9 KB` | **`296 ms`** / **`192.4 KB`** | **4.52× faster**; `9.6%` smaller PDF output |

---

## 4. Technical Analysis and Discussion

### 4.1. Root Causes of Startup and E2E Latency Reduction

The **10.4×** cold-start advantage (`339 ms` vs. `3,528 ms`), **18.3×** warm-start advantage (`30 ms` vs. `548 ms`), and **2.8×–4.5×** speedup in E2E conversion stem directly from runtime architecture differences:

1. **Managed Runtime & Visual Tree Overhead (C# / .NET 8):** A self-contained `.NET 8` WPF executable must initialize the CLR, map bundled assemblies, JIT-compile startup code paths, and construct the WPF `VisualTree` and `ResourceDictionary` hierarchy prior to rendering the initial frame. On cold disk cache, this overhead exceeds `3.5 seconds`.
2. **Ahead-of-Time Native Execution (Rust):** Compiled directly to x64 machine code with whole-program `fat LTO`, the Rust binary incurs zero VM startup or JIT overhead. Decoding, transformation, and encoding execute directly through native crates (`image`, `libwebp`, `lopdf`). Consequently, complete Rust E2E conversions (`296–482 ms`) finish faster than the C# baseline takes merely to display an empty window on warm cache (`548 ms`).

### 4.2. Resident Memory Analysis: Working Set vs. Private Commit

Results for RQ3 highlight the distinction between physical resident memory (`WorkingSet`: `5.1 MB` vs. `148.1 MB`) and private virtual commit (`PrivateMemory`: `88.7 MB` vs. `72.0 MB`):

- Retaining a live **OpenGL (`egui`/`glow`)** context ensures zero re-initialization delay when restoring the window or triggering the global `Ctrl + Drag` radial wheel, which requires the GPU driver to maintain a committed virtual address range (`~89 MB`).
- By removing redundant embedded fallback fonts (`default_fonts`), disabling unused framebuffer attachments (`depth_buffer`, `stencil_buffer`, `multisampling`), caching `ThemePalette` to prevent per-frame style allocations, and invoking Win32 `HeapCompact` together with `SetProcessWorkingSetSize(-1, -1)` during idle/background states, transient startup and shader-compilation pages are reclaimed from physical RAM. This reduces physical residency to **`5.1 MB`** (-96.6% vs. C#) without tearing down the OpenGL context.

### 4.3. Portability Trade-Off: Dual Graphics Backend (`glow` + `wgpu`)

Adding `wgpu` (`DirectX 12 / Vulkan / Microsoft WARP` fallback with `ALLOW_UNDERLYING_NONCOMPLIANT_ADAPTER`) alongside primary OpenGL (`glow`), `+crt-static`, and the GitHub Releases self-updater increased the binary from `7.56 MB` to `10.91 MB` (`+3.35 MB`). This modest size trade-off completely resolves launch failures on clean Windows 10/11 installations and virtual machines lacking OpenGL 2.0+ or Visual C++ Redistributable, while preserving `30 ms` warm startup and `5.1 MB` background RAM on hardware-accelerated systems.

---

## 5. Threats to Validity

- **Internal Validity:** Startup and memory measurements used $N = 3$ repetitions (separating cold Run #1 from warm Runs #2–#3) and E2E workloads used single-run timings per format; OS file-system page caching and dynamic CPU Turbo Boost frequencies may introduce minor run-to-run variance. Furthermore, `WorkingSet` following `SetProcessWorkingSetSize(-1, -1)` reflects idle physical residency; upon user interaction, active pages are transparently faulted back into physical memory (soft page faults).
- **External Validity:** Benchmarks were conducted on a single physical hardware profile (Windows 11 Pro, Intel Core i7-11800H, 15.6 GB RAM) using one synthetic `2400 × 1600 px` image fixture. On virtual machines falling back to `wgpu` Microsoft WARP software rendering, GUI frame latency will be higher than native OpenGL, though file conversion throughput remains CPU-bound and unaffected. Similarly, long-running video/audio transcoding workloads delegated to `FFmpeg` will converge in runtime between both implementations.

---

## 6. Conclusion and Future Work

This empirical evaluation confirms that reimplementing **AllConvert** in **Rust** with static CRT linking and dual graphics fallback delivers substantial, measurable improvements across all primary desktop utility metrics:

- **Compact, Zero-Dependency Distribution:** **8.2×** smaller executable (`10.91 MB`, zero `VCRUNTIME140.dll`) and **5.0×** smaller full bundle with PDFium (`17.80 MB`).
- **Near-Instantaneous Launch:** **10.4×** faster cold startup (`339 ms` vs. `3,528 ms`) and **18.3×** faster warm startup (`30 ms` vs. `548 ms`; overall mean `133 ms` vs. `1,541 ms`, **11.6× faster**).
- **Minimal Background Footprint:** **29.0×** lower physical resident RAM (`5.1 MB` `WorkingSet`) while keeping the OpenGL context active.
- **Superior E2E Throughput:** **2.8×–4.5×** faster end-to-end conversion with identical (`55.6 KB` lossy WebP) or smaller (`-9.2%` JPG, `-9.6%` PDF) output file sizes.

**Future Work:** Extend the benchmark suite to large parallel batch workloads (100–500 files), multi-page image-heavy PDF resizing/compression, and sustained CPU/GPU power consumption profiling during extended background residency.

---

## Appendix: Reproducibility Protocol

```powershell
# 1. Build optimized release binaries for both implementations
dotnet publish src/AllConvert.App/AllConvert.App.csproj `
    -c Release -r win-x64 --self-contained true -p:PublishSingleFile=true -o publish

Set-Location allconvert-rust
cargo test --workspace
cargo build --release

# 2. Execute E2E conversion benchmarks on identical input fixtures
.\publish\AllConvert.exe --conversion-preset "To Webp" bench_2400x1600.png
.\allconvert-rust\release\AllConvert-Rust.exe --convert "To Webp" bench_2400x1600.png
```
