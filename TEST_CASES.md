# Functional & Integration Test Report (50 Test Cases) — AllConvert Rust

**System Under Test:** `AllConvert-Rust v1.1.0R` (`allconvert-core` + `release/AllConvert-Rust.exe`, `10.91 MB`)  
**Automated Test Suite:** `allconvert-core/tests/functional_50_suite.rs` (`TC-01..TC-48`) + End-to-End Release `.exe` Verification (`TC-49..TC-50`)  
**Execution Date:** December 12, 2026  

---

## 1. Executive Summary

| Functional Module | Test Case Range | Total | Passed | Failed | Pass Rate |
|---|---|---:|---:|---:|---:|
| **1. Image Engine & Format Conversion** | `TC-01` → `TC-12` | 12 | 12 | 0 | **100%** |
| **2. PDF Engine (Create, Resize, Compress, PDFium)** | `TC-13` → `TC-22` | 10 | 10 | 0 | **100%** |
| **3. FFmpeg Engine (Audio / Video / GIF / HWAccel)** | `TC-23` → `TC-28` | 6 | 6 | 0 | **100%** |
| **4. Output Path Template Engine** | `TC-29` → `TC-34` | 6 | 6 | 0 | **100%** |
| **5. Radial Donut Wheel & Live Sync** | `TC-35` → `TC-40` | 6 | 6 | 0 | **100%** |
| **6. Settings, Star Lock & Queue Management** | `TC-41` → `TC-46` | 6 | 6 | 0 | **100%** |
| **7. Localization (VI/EN) & UI Compliance** | `TC-47` → `TC-48` | 2 | 2 | 0 | **100%** |
| **8. End-to-End Release `.exe` Verification** | `TC-49` → `TC-50` | 2 | 2 | 0 | **100%** |
| **TOTAL** | **`TC-01` → `TC-50`** | **50** | **50** | **0** | **100%** |

- **Automated Integration Suite (`cargo test --workspace`):** `48 passed; 0 failed` in `0.85s` (plus `10/10` core unit tests and `1/1` updater version-compare unit test — **59/59 Cargo tests passed** with `0` Clippy warnings and `0` production `.unwrap()` calls).
- **End-to-End Release `.exe` Verification:** `TC-49` (`Warm Startup = 30 ms`, `Cold Startup = 339 ms`, `WorkingSet = 5.1 MB`, `Alive = True`), `TC-50` (`PNG 2400×1600 → WEBP` completed in `482 ms`, `55.6 KB` valid lossy output on disk).
- **Overall Assessment:** **PASSED (50/50 — 100%)** — Ready for production deployment on Windows x64.

---

## 2. Detailed 50-Test-Case Matrix & Results

### Group 1: Image Engine & Format Conversion (`TC-01` → `TC-12`)

| Test ID | Test Scenario | Input / Precondition | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| `TC-01` | Convert `PNG → JPG` (`Q=85`) | Noisy `160×120` PNG | Valid `.jpg` with exact `160×120` dimensions | Decoded via `image::open` as `160×120` | **PASS** |
| `TC-02` | Lossy `WEBP` (`Q=60`) smaller than lossless (`Q=100`) | Noisy `200×200` PNG | `lossy.webp` byte size `< lossless.webp` | `libwebp` lossy output significantly smaller | **PASS** |
| `TC-03` | Convert `PNG → WEBP` lossless (`Q=100`) | `96×64` PNG | Exact `96×64` dimensions, error-free decode | Verified `96×64` | **PASS** |
| `TC-04` | Export multi-size Windows `.ico` (`16..256px`) | `256×256` PNG | Valid `.ico` containing `>= 5` icon resolutions | `ico::IconDir` verified `>= 5` entries | **PASS** |
| `TC-05` | Convert `PNG → BMP` | `80×60` PNG | Valid `.bmp` with `80×60` dimensions | Verified `80×60` | **PASS** |
| `TC-06` | Convert `PNG → TIFF` | `80×60` PNG | Valid `.tiff` with `80×60` dimensions | Verified `80×60` | **PASS** |
| `TC-07` | Convert `PNG → GIF` | `80×60` PNG | Valid `.gif` with `80×60` dimensions | Verified `80×60` | **PASS** |
| `TC-08` | Scale image down to `50%` (Lanczos3) | `200×100` PNG, `scale=50%` | Output dimensions exactly `100×50` | Verified `100×50` | **PASS** |
| `TC-09` | Scale image up to `200%` (Lanczos3) | `100×80` PNG, `scale=200%` | Output dimensions exactly `200×160` | Verified `200×160` | **PASS** |
| `TC-10` | Rotate image `90°` clockwise | `200×100` PNG, `rot=90°` | Swapped dimensions `100×200` | Verified `100×200` | **PASS** |
| `TC-11` | Rotate image `180°` and `270°` | `160×90` PNG | `180°` stays `160×90`; `270°` swaps to `90×160` | Both rotations verified | **PASS** |
| `TC-12` | Decode rare formats (`TGA`, `QOI` → `PNG`) | `64×48` `.tga` & `.qoi` | Clean decode and PNG export at `64×48` | Both formats verified `64×48` | **PASS** |

### Group 2: PDF Engine — Create, Resize, Compress & PDFium Render (`TC-13` → `TC-22`)

| Test ID | Test Scenario | Input / Precondition | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| `TC-13` | Convert `Image → PDF` (`A4` Portrait) | `300×400` PNG | `MediaBox` equals `595.28 × 841.89 pt` (`±2 pt`) | Exact A4 Portrait box | **PASS** |
| `TC-14` | Convert long `.txt → PDF` (multi-page) | 120-line `.txt` file | Automatic pagination producing `>= 2` pages | `lopdf` confirmed `>= 2` pages | **PASS** |
| `TC-15` | Convert Markdown `.md → PDF` | `.md` with heading & body | Valid `.pdf` file (`> 100 bytes`) | Generated cleanly | **PASS** |
| `TC-16` | `PDF → PDF` Resize to `A4` | `Letter` PDF | New `MediaBox` `595.28 × 841.89 pt` | Exact A4 dimensions | **PASS** |
| `TC-17` | `PDF → PDF` Resize to `A5` Portrait | `A4` PDF | New `MediaBox` `419.53 × 595.28 pt` | Exact A5 Portrait | **PASS** |
| `TC-18` | `PDF → PDF` Resize to `A3` Landscape | `A4` PDF | New `MediaBox` `1190.55 × 841.89 pt` | Exact A3 Landscape | **PASS** |
| `TC-19` | `PDF → PDF` Resize to `Letter` & `Legal` | Image PDF | `Legal` box `612.0 × 1008.0 pt` | Exact Legal dimensions | **PASS** |
| `TC-20` | `PDF → PDF` Resize to Custom `mm` | `100 × 150 mm` | `MediaBox` `283.46 × 425.20 pt` | Exact mm-to-pt conversion | **PASS** |
| `TC-21` | `PDF → PDF` Scale `50%` + Compress embedded JPEGs | PDF with `600×600` (`Q=95`) image | Page dimensions halved & file size reduced | 50% scale & smaller file size verified | **PASS** |
| `TC-22` | `PDF → PNG` via native `pdfium.dll` (no Ghostscript) | `A4` PDF, `96 DPI` | Renders 1 crisp `.png` (`> 200×200`) without Ghostscript | Native PDFium render succeeded | **PASS** |

### Group 3: FFmpeg Engine (`TC-23` → `TC-28`)

| Test ID | Test Scenario | Input / Precondition | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| `TC-23` | Build `MP3` audio conversion arguments | `bitrate = 256 kbps` | Contains `-vn`, `libmp3lame`, `256k` | All flags verified | **PASS** |
| `TC-24` | Build audio speed & pitch filters | `speed = 1.5x`, `pitch = +2` | Contains `atempo=1.500` and `asetrate=44100` | Filter chain verified | **PASS** |
| `TC-25` | Build lossless audio args (`FLAC` & `WAV`) | Target `FLAC`, `WAV` | Uses `flac` and `pcm_s16le` codecs | Both codecs verified | **PASS** |
| `TC-26` | Build GPU & CPU acceleration args for `MP4` | `NVENC`, `AMF`, `QSV`, `CPU` | Uses `h264_nvenc`, `h264_amf`, `h264_qsv`, `libx264` + `CRF 21` | All 4 modes verified | **PASS** |
| `TC-27` | Build 2-pass palette `Video → GIF` args | `fps = 12`, `scale = 50%` | Contains `fps=12`, `palettegen`, `paletteuse` | Palette filter verified | **PASS** |
| `TC-28` | Custom FFmpeg args passthrough & `90°` rotation | `rot = 90°`, `-movflags +faststart` | Contains `transpose=1` and custom CLI flags | Exact passthrough verified | **PASS** |

### Group 4: Output Path Template Engine (`TC-29` → `TC-34`)

| Test ID | Test Scenario | Input / Precondition | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| `TC-29` | Default template `(p)(f).(o)` | `C:\Data\img.png` → `jpg` | `C:\Data\img.jpg` | Exact match | **PASS** |
| `TC-30` | Uppercase tokens `(F)`, `(I)`, `(O)` | `photo.png` → `webp` | `PHOTO_PNG_WEBP.webp` | Exact match | **PASS** |
| `TC-31` | Parent `(d0)` & grandparent `(d1)` folder tokens | `C:\Root\2026\Trips\pic.jpg` | `2026_Trips_pic.png` | Exact match | **PASS** |
| `TC-32` | Batch index `(n:i)` & count `(n:c)` tokens | Index `3 / 10` | `a_3_of_10.pdf` | Exact match | **PASS** |
| `TC-33` | Date format token `(d:yyyyMMdd)` | Current system date | 8-digit numeric date prefix | Verified 8 digits | **PASS** |
| `TC-34` | Collision-safe unique naming (`ensure_unique`) | Existing `dup.png`, `dup (1).png` | Auto-increments to `dup (2).png` | Returned `dup (2).png` | **PASS** |

### Group 5: Radial Donut Wheel & Live Sync (`TC-35` → `TC-40`)

| Test ID | Test Scenario | Input / Precondition | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| `TC-35` | Hit-test 4 cardinal directions on 8-slice wheel | 12h, 3h, 6h, 9h | Returns slices `0`, `2`, `4`, `6` | All 4 angles exact | **PASS** |
| `TC-36` | Hit-test center hub & outside outer radius | `(0,0)` and `(200,0)` | Returns `None` (no false triggers) | Returned `None` | **PASS** |
| `TC-37` | Dominant category detection (incl. rare formats) | `psd, cr2, heic, exr, pdf, mp4, flac` | Correctly classifies `Image / Document / Video / Audio` | 100% accurate | **PASS** |
| `TC-38` | Default `RadialWheelConfig` structure | Default initialization | 2 faces × 8 slices across all 4 categories | Verified 4 × 2 × 8 | **PASS** |
| `TC-39` | Add / delete Face & reset category defaults | Add Face 3 → Remove → Rename → Reset | Face count updates & Reset restores defaults | Verified cleanly | **PASS** |
| `TC-40` | Live two-way sync Preset ↔ Radial Wheel & unlink | Edit Preset → Slice updates; edit Slice → Preset updates; delete Preset → unlinks | Instant bi-directional sync & safe unlink | All 3 phases passed | **PASS** |

### Group 6: Settings, Preset Star Lock & Queue Management (`TC-41` → `TC-46`)

| Test ID | Test Scenario | Input / Precondition | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| `TC-41` | Preset JSON Export & Import round-trip | 17 default presets | Preserves exact preset count and names | 100% fidelity | **PASS** |
| `TC-42` | Starred preset protection (`is_starred`) | Default `false`, set `true`, serialize JSON | Round-trips `is_starred = true` cleanly | Exact match | **PASS** |
| `TC-43` | Parallel multi-threaded batch conversion (`4 workers`) | 4 PNG files queued simultaneously → JPG | All 4 reach `Completed` with output files on disk | 4/4 completed | **PASS** |
| `TC-44` | Multi-select queue deletion (`remove_jobs`) | 3 queued jobs, remove indices 0 and 2 | Only job 1 remains | Exactly job 1 remains | **PASS** |
| `TC-45` | Single-item removal (`remove_job`) & `clear_finished` | 2 completed jobs | Single remove leaves 1; clear leaves 0 | Verified | **PASS** |
| `TC-46` | Post-conversion action `MoveInArchiveFolder` | Source file post-convert | Moves source into `Conversion Archives` subfolder | Verified at destination | **PASS** |

### Group 7: Localization (VI/EN) & UI Compliance (`TC-47` → `TC-48`)

| Test ID | Test Scenario | Input / Precondition | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| `TC-47` | Complete `vi-VN` & `en-US` key parity | 49 core UI/Settings/Wheel/Help keys | Zero `"???"` missing keys in either language | 49/49 keys complete | **PASS** |
| `TC-48` | UI Pro Max zero-emoji compliance | All localized `vi-VN` & `en-US` strings | Zero emoji codepoints (`>= U+1F300`) | 0 emojis detected | **PASS** |

### Group 8: End-to-End Compiled Release `.exe` Verification (`TC-49` → `TC-50`)

| Test ID | Test Scenario | Input / Precondition | Expected Result | Actual Result | Status |
|---|---|---|---|---|---|
| `TC-49` | Release `AllConvert-Rust.exe` launch & RAM trim | Direct launch of `release/AllConvert-Rust.exe` (`v1.1.0R`) | Window opens `< 200 ms` (warm), stays alive, `WorkingSet < 20 MB` | `Alive=True`, `Warm Startup=30 ms`, `WorkingSet=5.1 MB` | **PASS** |
| `TC-50` | Real CLI conversion `--convert "To Webp"` | `2400×1600` PNG (`625.3 KB`) via `.exe` CLI | Generates valid `.webp` on disk `< 2s` | Completed in `482 ms`, output `55.6 KB` | **PASS** |

---

## 3. Overall Quality Assessment & Reproducibility

1. **Functional Coverage & Stability:** All **50/50 test cases passed (100%)**, verifying core image/PDF/FFmpeg engines, template resolution, radial wheel geometry, two-way live Preset synchronization, preset star-lock protection, multi-threaded queue operations, bilingual localization, and live release binary execution.
2. **Execution Efficiency:** All 48 automated integration tests completed in `0.85s` (total `59/59` Cargo tests passed, `0` Clippy warnings, `0` production `.unwrap()` calls); the compiled `v1.1.0R` release executable verified near-instant warm startup (`30 ms`), ultra-low trimmed physical memory (`5.1 MB`), and fast E2E CLI conversion (`482 ms` WEBP, `315 ms` JPG, `296 ms` PDF).
3. **Re-running the Automated Suite:**
   ```powershell
   Set-Location d:\Projects\AllConvert\allconvert-rust
   cargo test --test functional_50_suite
   ```
