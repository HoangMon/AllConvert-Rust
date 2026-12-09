# Empirical Performance Evaluation: Native Rust Architecture vs. Managed .NET 8 (C# WPF) for a Windows Desktop File Conversion Utility

**Systems Under Test:** AllConvert Rust (`v1.0.0`) and AllConvert C# (`v1.0.0`, `.NET 8 WPF`)  
**Evaluation Date:** December 9, 2026  

---

## Abstract

This report presents an empirical comparative evaluation of two architectural implementations of the same Windows x64 desktop multimedia file conversion utility: a managed-runtime baseline built with **C# / .NET 8 WPF** and a native, garbage-collection-free reimplementation written in **Rust** (`eframe`/`egui` with OpenGL). The evaluation examines four core systems metrics: distribution footprint, cold-start latency, background resident memory consumption, and end-to-end (E2E) file conversion latency and compression parity across representative image and PDF workloads. Measurements conducted on identical hardware and standardized test fixtures demonstrate that the Rust implementation reduces executable size by **11.8×** (`7.56 MB` vs. `89.05 MB`), decreases cold-start latency by **18.3×** (`30 ms` vs. `549 ms`), lowers background physical resident memory (`WorkingSet`) by **27.8×** (`5.1 MB` vs. `141.7 MB`) while keeping the OpenGL context active, and accelerates E2E conversion tasks by **2.6× to 4.2×** with identical or superior compression efficiency.

---

## 1. Introduction and Research Objectives

Desktop utility applications—particularly tools integrated into the Windows Explorer context menu and global drag-and-drop workflows (`Ctrl + Drag`)—exhibit bursty, short-lived invocation patterns alongside extended background residency. Under these usage characteristics, distribution size, cold-start latency, and idle physical memory footprint directly determine perceived responsiveness and system overhead.

This evaluation addresses four quantitative Research Questions (RQs):

- **RQ1 (Distribution Footprint):** To what extent does replacing a self-contained `.NET 8` single-file deployment with a statically optimized Rust native binary (`fat LTO`, stripped symbols) reduce binary and package size?
- **RQ2 (Cold-Start Latency):** How much faster does the native Rust GUI reach an interactive window state compared to the .NET 8 WPF baseline?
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
| **Evaluated System (Rust)** | `allconvert-rust/release/AllConvert-Rust.exe` — `rustc 1.100.1`, `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`, `eframe/egui 0.31` (`glow`), `image 0.25`, `libwebp` (`webp 0.3`), `lopdf 0.34`, `psd 0.3`, `rawloader 0.37` |

### 2.2. Test Fixture and Measurement Protocol

- **Standardized Test Fixture:** A synthetic `2400 × 1600 px` PNG image (`629.6 KB`) combining a smooth linear color gradient with 40 high-contrast vector ellipses to exercise both smooth chroma compression and sharp edge preservation.
- **Startup Latency & Resident Memory Protocol:** Executed over $N = 3$ independent runs per binary. Startup latency was recorded using `System.Diagnostics.Stopwatch` from `Start-Process` invocation until the GUI window became available (`MainWindowHandle != 0`, polled at `15 ms` intervals). Each process was then held idle for `1,500 ms` to allow initialization and background memory trimming to settle before sampling `WorkingSet64` (physical resident memory) and `PrivateMemorySize64` (private virtual commit), followed by clean termination and a `400 ms` cooldown interval.
- **End-to-End (E2E) Conversion Protocol:** Each application was invoked via its native CLI interface (`--conversion-preset` for C#, `--convert` for Rust) on isolated copies of the fixture across three representative workloads: `PNG → JPG`, `PNG → WEBP (lossy, Q = 85)`, and `PNG → PDF (A4)`. E2E latency measured total wall-clock time from process launch until the output file appeared and stabilized in size on disk.

---

## 3. Experimental Results

### 3.1. Distribution Footprint (RQ1)

| Distribution Artifact | AllConvert C# (.NET 8) | AllConvert Rust | Improvement Factor |
|---|---:|---:|---|
| Primary Executable (`.exe`) | `89.05 MB` | **`7.56 MB`** | **11.8× smaller (-91.5%)** |
| Full Bundle with PDFium (`PDF → Image`) | `89.05 MB` *(embedded)* | **`14.45 MB`** *(`7.56 MB` + `6.89 MB`)* | **6.2× smaller (-83.8%)** |

Even with Google `libwebp`, a pure-Rust `PSD` decoder, `rawloader` (supporting 400+ camera `RAW` formats), and `EXR` statically compiled into the executable, the Rust binary remains **11.8× smaller** than the `.NET 8` self-contained deployment.

### 3.2. Cold-Start Latency and Resident Memory (RQ2 & RQ3)

| Metric ($N = 3$) | AllConvert C# (.NET 8 WPF) | AllConvert Rust (`egui`/`glow`) | Comparison |
|---|---:|---:|---|
| Window Startup — Individual Runs | `582 / 534 / 532 ms` | **`27 / 32 / 31 ms`** | Tight variance (`±2.5 ms`) |
| **Window Startup — Mean** | `549 ms` | **`30 ms`** | **18.3× faster (-94.5%)** |
| **Physical Resident RAM (`WorkingSet`)** | `141.7 MB` | **`5.1 MB`** | **27.8× lower (-96.4%)** |
| Private Virtual Commit (`PrivateMemory`) | **`67.1 MB`** | `88.3 MB` | Rust `+21.2 MB` *(OpenGL driver commit)* |

### 3.3. End-to-End Conversion Performance and Compression Parity (RQ4)

| Workload (`2400 × 1600 PNG`, `629.6 KB`) | AllConvert C# (Latency / Output Size) | AllConvert Rust (Latency / Output Size) | Speedup & Compression Comparison |
|---|---:|---:|---|
| **PNG → JPG** (`To Jpg`) | `1,169 ms` / `554.7 KB` | **`402 ms`** / **`477.5 KB`** | **2.91× faster**; `13.9%` smaller output |
| **PNG → WEBP** (`To Webp`, lossy `Q = 85`) | `1,297 ms` / `178.5 KB` | **`498 ms`** / **`178.5 KB`** | **2.60× faster**; exact compression parity (`0%` delta) |
| **PNG → PDF** (`To Pdf`, A4) | `1,325 ms` / `503.3 KB` | **`318 ms`** / **`427.6 KB`** | **4.17× faster**; `15.0%` smaller PDF output |

---

## 4. Technical Analysis and Discussion

### 4.1. Root Causes of Startup and E2E Latency Reduction

The **18.3×** reduction in cold-start latency (`30 ms` vs. `549 ms`) and **2.6×–4.2×** speedup in E2E conversion stem directly from runtime architecture differences:

1. **Managed Runtime & Visual Tree Overhead (C# / .NET 8):** A self-contained `.NET 8` WPF executable must initialize the CLR, map bundled assemblies, JIT-compile startup code paths, and construct the WPF `VisualTree` and `ResourceDictionary` hierarchy prior to rendering the initial frame. For short-lived single-file invocations, this fixed initialization cost dominates total execution time.
2. **Ahead-of-Time Native Execution (Rust):** Compiled directly to x64 machine code with whole-program `fat LTO`, the Rust binary incurs zero VM startup or JIT overhead. Decoding, transformation, and encoding execute directly through native crates (`image`, `libwebp`, `lopdf`). Consequently, complete Rust E2E conversions (`318–498 ms`) finish faster than the C# baseline takes merely to display an empty window (`549 ms`).

### 4.2. Resident Memory Analysis: Working Set vs. Private Commit

Results for RQ3 highlight an important distinction between physical resident memory (`WorkingSet`: `5.1 MB` vs. `141.7 MB`) and private virtual commit (`PrivateMemory`: `88.3 MB` vs. `67.1 MB`):

- Retaining a live **OpenGL (`egui`/`glow`)** context ensures zero re-initialization delay when restoring the window or triggering the global `Ctrl + Drag` radial wheel, which requires the GPU driver to maintain a committed virtual address range (`~88 MB`).
- By removing redundant embedded fallback fonts (`default_fonts`), disabling unused framebuffer attachments (`depth_buffer`, `stencil_buffer`, `multisampling`), caching `ThemePalette` to prevent per-frame style allocations, and invoking Win32 `HeapCompact` together with `SetProcessWorkingSetSize(-1, -1)` during idle/background states, transient startup and shader-compilation pages are reclaimed from physical RAM. This reduces physical residency to **`5.1 MB`** (-96.4% vs. C#) without tearing down the OpenGL context.

### 4.3. Compression Parity and Rare Format Coverage

An initial pure-Rust WebP implementation (`image-webp`) supported only lossless encoding, producing larger outputs (`581.2 KB`). Integrating static Google `libwebp` (`webp 0.3`) achieved exact lossy compression parity (**`178.5 KB`** vs. `Magick.NET`'s `178.5 KB`) while preserving a **2.60×** E2E latency advantage. Adding `psd 0.3`, `rawloader 0.37` (400+ camera RAW formats with white balance and Bayer demosaicing), `EXR/HDR/QOI/TGA`, and native Windows WIC/FFmpeg decoding for `HEIC/HEIF/AVIF` closes the format-support gap previously favored by the C# `Magick.NET` stack.

---

## 5. Threats to Validity

- **Internal Validity:** Startup and memory measurements used $N = 3$ repetitions and E2E workloads used single-run timings per format; OS file-system page caching and dynamic CPU Turbo Boost frequencies may introduce minor run-to-run variance. Furthermore, `WorkingSet` following `SetProcessWorkingSetSize(-1, -1)` reflects idle physical residency; upon user interaction, active pages are transparently faulted back into physical memory (soft page faults).
- **External Validity:** Benchmarks were conducted on a single hardware profile (Windows 11 Pro, Intel Core i7-11800H, 15.6 GB RAM) using one synthetic `2400 × 1600 px` image fixture. For long-running video or audio transcoding workloads that delegate execution to external `FFmpeg` subprocesses, total runtime between the Rust and C# versions will converge, as performance is bounded by `FFmpeg` rather than the host application.

---

## 6. Conclusion and Future Work

This empirical evaluation confirms that reimplementing **AllConvert** in **Rust** yields substantial, measurable improvements across all primary desktop utility metrics:

- **Compact Distribution:** **11.8×** smaller executable (`7.56 MB`) and **6.2×** smaller full bundle with PDFium (`14.45 MB`).
- **Near-Instantaneous Launch:** **18.3×** lower cold-start latency (`30 ms`), ideal for Explorer context-menu and `Ctrl + Drag` workflows.
- **Minimal Background Footprint:** **27.8×** lower physical resident RAM (`5.1 MB` `WorkingSet`) while keeping the OpenGL context active.
- **Superior E2E Throughput:** **2.6×–4.2×** faster end-to-end conversion with identical or smaller output file sizes.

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
